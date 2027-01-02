use super::*;
use crate::audio::Audio;
use browser_shell::playback::{Packet, Pipe};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) enum Control {
    Open(usize),
    Close,
    Toggle,
    Jump(i32),
    Volume(i16),
    Mute,
    Rate,
    Loop,
    Full,
    Select,
}
struct Clock {
    base: f64,
    stamp: Instant,
    run: bool,
    speed: f64,
}
impl Clock {
    fn now(&self) -> f64 {
        self.base
            + if self.run {
                self.stamp.elapsed().as_secs_f64() * 1000. * self.speed
            } else {
                0.
            }
    }
    fn set(&mut self, ts: f64, run: bool) {
        self.base = ts;
        self.stamp = Instant::now();
        self.run = run;
    }
}
pub(super) struct Player {
    tab: usize,
    url: String,
    index: usize,
    host: String,
    data: Option<Arc<Vec<u8>>>,
    waiting: Option<Receiver<WebResult<Vec<u8>>>>,
    pipe: Option<Pipe>,
    next: Option<Packet>,
    audio: Option<Audio>,
    frame: Option<Picture>,
    clock: Clock,
    duration: u32,
    video: bool,
    ready: bool,
    finished: bool,
    ended: bool,
    muted: bool,
    volume: u8,
    looping: bool,
    error: Option<String>,
}
fn time(ms: f64) -> String {
    let n = ms as u32 / 1000;
    format!("{}:{:02}", n / 60, n % 60)
}
impl Player {
    fn open(t: &Tab, index: usize, p: &crate::profile::Settings) -> WebResult<Self> {
        let request = t.view.media_request(index)?;
        let host = t
            .view
            .page()
            .and_then(|p| p.media.get(index))
            .and_then(|m| m.url.host_str())
            .unwrap_or("Media")
            .to_owned();
        let (tx, rx) = mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let _ = tx.send(request());
        });
        Ok(Self {
            tab: t.id,
            url: t.url(),
            host,
            index,
            waiting: Some(rx),
            data: None,
            pipe: None,
            next: None,
            audio: None,
            frame: None,
            clock: Clock {
                base: 0.,
                stamp: Instant::now(),
                run: false,
                speed: 1.,
            },
            duration: 0,
            video: false,
            ready: false,
            finished: false,
            ended: false,
            muted: p.media_muted || p.quiet_sites.iter().any(|s| s == &origin(t)),
            volume: p.volume,
            looping: false,
            error: None,
        })
    }
    fn clear_frame(&mut self, cx: &mut Cx) {
        if let Some(old) = self.frame.take() {
            cx.drop_image(old, None)
        }
    }
    fn restart(&mut self, ms: u32, cx: &mut Cx) {
        if let Some(data) = &self.data {
            self.pipe = Some(Pipe::open(data.clone(), ms));
            self.clock.set(ms as f64, false);
            self.ready = false;
            self.ended = false;
            self.finished = false;
            self.next = None;
            self.audio = None;
            self.error = None;
            self.clear_frame(cx);
        }
    }
    fn sync(&self) {
        if let Some(a) = &self.audio {
            a.update(
                self.clock.now(),
                self.clock.run,
                self.clock.speed,
                if self.muted { 0 } else { self.volume },
            )
        }
    }
    fn tick(&mut self, cx: &mut Cx) -> WebResult<()> {
        if let Some(r) = &self.waiting {
            match r.try_recv() {
                Ok(b) => {
                    self.data = Some(Arc::new(b?));
                    self.waiting = None;
                    self.restart(0, cx)
                }
                Err(mpsc::TryRecvError::Empty) => return Ok(()),
                Err(_) => return Err("Media request stopped".into()),
            }
        }
        if self.error.is_some() {
            return Ok(());
        }
        let mut latest = None;
        for _ in 0..6 {
            let Some(pipe) = self.pipe.as_ref() else {
                break;
            };
            let item = if let Some(v) = self.next.take() {
                v
            } else {
                match pipe.rx.try_recv() {
                    Ok(x) => x,
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(_) => return Err("Media process stopped".into()),
                }
            };
            match item {
                Packet::Ready {
                    duration,
                    rate,
                    pcm,
                    video,
                } => {
                    self.duration = duration;
                    self.video = video;
                    self.audio = if rate == 0 {
                        None
                    } else {
                        Some(Audio::start(rate, pcm))
                    };
                    if !video {
                        self.ready = true;
                        self.clock.set(self.clock.base, true)
                    }
                }
                Packet::Frame {
                    ms,
                    width,
                    height,
                    bgra,
                } => {
                    if !self.ready {
                        self.ready = true;
                        self.clock.set(f64::from(ms), true)
                    }
                    if f64::from(ms) > self.clock.now() + 4. {
                        self.next = Some(Packet::Frame {
                            ms,
                            width,
                            height,
                            bgra,
                        });
                        break;
                    }
                    latest = Some((width, height, bgra));
                }
                Packet::End => {
                    if self.video && !self.ready {
                        return Err("No frames at this position".into());
                    }
                    self.pipe = None;
                    self.finished = true;
                    break;
                }
                Packet::Error(e) => return Err(e),
            }
        }
        if let Some((w, h, pixels)) = latest {
            let img = image::RgbaImage::from_raw(w, h, pixels).ok_or("Unexpected frame")?;
            self.clear_frame(cx);
            self.frame = Some(Arc::new(RenderImage::new(vec![image::Frame::new(img)])));
        }
        if self.clock.run && self.clock.now() >= f64::from(self.duration) {
            if self.looping {
                self.restart(0, cx)
            } else {
                self.clock.set(self.duration as f64, false);
                self.ended = true;
                self.pipe = None;
                self.audio = None
            }
        }
        self.sync();
        Ok(())
    }
    fn view(&self, cx: &Cx, c: u32, wide: bool) -> Div {
        let btn = |id: &'static str, text: &str, a: Control, selected: bool| {
            pill(id, text, Do::Media(a), selected, c, cx)
        };
        let pos = self.clock.now().min(f64::from(self.duration));
        let mut viewport = column()
            .flex_1()
            .min_h_0()
            .w_full()
            .items_center()
            .justify_center()
            .gap_3()
            .bg(rgb(0x070b14));
        if let Some(e) = &self.error {
            viewport = viewport
                .child(title("Media unavailable"))
                .child(label(short(e, 100), 14., SUB))
                .child(label(
                    "Use a direct, unprotected file up to 48 MiB and ten minutes.",
                    13.,
                    SUB,
                ))
                .child(btn("again", "Retry", Control::Open(self.index), true));
        } else if let Some(f) = &self.frame {
            viewport = viewport.child(img(f.clone()).size_full().object_fit(ObjectFit::Contain))
        } else if !self.ready {
            viewport = viewport.child(title(if self.waiting.is_some() {
                "Loading media…"
            } else {
                "Decoding media…"
            }))
        } else {
            viewport = viewport
                .child(label("AUDIO", 12., c))
                .child(label(time(pos), 54., INK))
                .child(label(short(&self.host, 55), 15., SUB))
        }
        let mut panel = column()
            .size_full()
            .bg(rgb(0x101828))
            .child(
                row()
                    .h(px(42.))
                    .w_full()
                    .flex_none()
                    .gap_3()
                    .px_4()
                    .child(label("RUSTIUM", 12., c).font_weight(FontWeight::BOLD))
                    .child(label(short(&self.host, 58), 14., INK).flex_1())
                    .when(self.ready, |d| {
                        d.child(label(
                            if self.audio.as_ref().is_some_and(Audio::failed) {
                                "Audio device unavailable"
                            } else if self.audio.is_none() && !self.ended {
                                "No supported audio track"
                            } else {
                                ""
                            },
                            13.,
                            SUB,
                        ))
                    })
                    .child(btn("player-close", "Close", Control::Close, false)),
            )
            .child(viewport);
        if self.ready && self.error.is_none() {
            let mut controls = row()
                .flex_none()
                .w_full()
                .justify_center()
                .gap_2()
                .h(px(64.))
                .child(btn(
                    "player-play",
                    if self.ended {
                        "Replay"
                    } else if self.clock.run {
                        "Pause"
                    } else {
                        "Play"
                    },
                    Control::Toggle,
                    true,
                ))
                .child(btn("player-back", "−10 s", Control::Jump(-10), false))
                .child(btn("player-next", "+10 s", Control::Jump(10), false))
                .child(label(
                    format!("{}  /  {}", time(pos), time(self.duration as f64)),
                    13.,
                    INK,
                ))
                .child(btn(
                    "player-mute",
                    if self.muted { "Unmute" } else { "Mute" },
                    Control::Mute,
                    self.muted,
                ));
            if wide {
                controls = controls
                    .child(btn("vol-down", "−", Control::Volume(-10), false))
                    .child(label(format!("{}%", self.volume), 13., SUB))
                    .child(btn("vol-up", "+", Control::Volume(10), false))
            }
            controls = controls
                .child(btn(
                    "rate",
                    &format!("{}×", self.clock.speed),
                    Control::Rate,
                    false,
                ))
                .child(btn("loop", "Loop", Control::Loop, self.looping))
                .child(btn("full", "Fullscreen", Control::Full, false));
            panel = panel
                .child(
                    div()
                        .w_full()
                        .id("player-timeline")
                        .cursor_pointer()
                        .on_click(cx.listener(|browser, event: &ClickEvent, window, cx| {
                            let width = f32::from(window.viewport_size().width).max(1.);
                            let fraction = (f32::from(event.position().x) / width).clamp(0., 1.);
                            if let Some(p) = browser.player.as_mut() {
                                let ms = (fraction * p.duration as f32) as u32;
                                p.restart(ms.min(p.duration.saturating_sub(250)), cx);
                                cx.stop_propagation();
                                cx.notify()
                            }
                        }))
                        .h(px(9.))
                        .flex_none()
                        .bg(rgb(0x364054))
                        .child(
                            div()
                                .h_full()
                                .w(relative((pos / self.duration as f64) as f32))
                                .bg(rgb(c)),
                        ),
                )
                .child(controls)
        }
        panel
    }
}
pub(super) fn origin(t: &Tab) -> String {
    t.view
        .url()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
        .map(|u| u.origin().ascii_serialization())
        .unwrap_or_default()
}
impl Browser {
    pub(super) fn can_play(&self) -> bool {
        let t = self.current();
        !t.loading()
            && t.error.is_none()
            && self.profile.state.media_enabled
            && t.view.page().is_some_and(|p| !p.media.is_empty())
            && !self
                .profile
                .state
                .blocked_media
                .iter()
                .any(|s| s == &origin(t))
    }
    pub(super) fn close_player(&mut self, cx: &mut Cx) {
        if let Some(mut p) = self.player.take() {
            p.clear_frame(cx)
        }
    }
    pub(super) fn player_tick(&mut self, cx: &mut Cx) -> bool {
        let Some(p) = &self.player else { return false };
        if p.tab != self.current().id || p.url != self.current().url() || !self.can_play() {
            self.close_player(cx);
            return true;
        }
        let p = self.player.as_mut().unwrap();
        if p.error.is_some() || p.ended {
            return false;
        }
        if let Err(e) = p.tick(cx) {
            p.audio = None;
            p.pipe = None;
            p.error = Some(e);
            p.clock.run = false
        }
        true
    }
    pub(super) fn player_action(&mut self, cmd: Control, w: &mut Window, cx: &mut Cx) {
        use Control::*;
        if let Open(i) = cmd {
            if !self.can_play() {
                return;
            }
            self.close_player(cx);
            self.panel = None;
            self.focus.focus(w, cx);
            match Player::open(self.current(), i, &self.profile.state) {
                Ok(p) => self.player = Some(p),
                Err(e) => self.notify(e),
            }
            return;
        }
        if matches!(cmd, Select) {
            if let Some(page) = self.current().view.page() {
                self.selection = (self.selection + 1) % page.media.len().max(1)
            }
            return;
        }
        if matches!(cmd, Close) {
            self.close_player(cx);
            return;
        }
        if matches!(cmd, Full) {
            w.toggle_fullscreen();
            return;
        }
        let Some(p) = &mut self.player else { return };
        if !p.ready {
            return;
        }
        match cmd {
            Toggle if p.ended => p.restart(0, cx),
            Toggle => p.clock.set(p.clock.now(), !p.clock.run),
            Jump(s) => {
                let ms = (p.clock.now() + f64::from(s) * 1000.)
                    .clamp(0., p.duration.saturating_sub(250) as f64);
                p.restart(ms as u32, cx)
            }
            Mute => p.muted = !p.muted,
            Volume(v) => {
                p.volume = (i16::from(p.volume) + v).clamp(0, 100) as u8;
                p.muted = false;
                self.profile.state.volume = p.volume;
                self.profile.save()
            }
            Rate => {
                p.clock.set(p.clock.now(), p.clock.run);
                p.clock.speed = match (p.clock.speed * 4.) as u32 {
                    4 => 1.25,
                    5 => 1.5,
                    6 => 2.,
                    8 => 0.5,
                    2 => 0.75,
                    _ => 1.,
                };
            }
            Loop => p.looping = !p.looping,
            _ => (),
        }
        p.sync()
    }
    pub(super) fn player_view(&self, cx: &Cx) -> Option<Div> {
        self.player
            .as_ref()
            .map(|p| p.view(cx, self.accent(), self.area[0] > 810))
    }
    pub(super) fn media_bar(&self, cx: &Cx) -> Div {
        let list = &self.current().view.page().unwrap().media;
        let i = self.selection % list.len();
        let url = &list[i].url;
        let host = url.host_str().unwrap_or_default();
        let text = format!(
            "{}  ·  {}",
            short(host, 48),
            short(
                url.path_segments()
                    .and_then(|mut p| p.next_back())
                    .unwrap_or_default(),
                44
            )
        );
        row()
            .bg(rgb(0x141f31))
            .flex_none()
            .w_full()
            .h(px(SITE_BAR))
            .px_4()
            .gap_3()
            .child(pill(
                "open-media",
                "▶  Play",
                Do::Media(Control::Open(i)),
                true,
                self.accent(),
                cx,
            ))
            .child(label(text, 13., INK).flex_1().overflow_hidden())
            .when(list.len() > 1, |d| {
                d.child(pill(
                    "next-media",
                    &format!("{} of {}   ›", i + 1, list.len()),
                    Do::Media(Control::Select),
                    false,
                    self.accent(),
                    cx,
                ))
            })
            .child(label("Rustium media", 12., SUB))
    }
}
#[cfg(test)]
mod tests {
    use super::{Clock, Instant, time};
    #[test]
    fn clock_pauses() {
        let mut c = Clock {
            base: 1250.,
            stamp: Instant::now(),
            run: false,
            speed: 1.5,
        };
        assert_eq!(c.now(), 1250.);
        c.set(120000., false);
        assert_eq!(time(c.now()), "2:00")
    }
}
