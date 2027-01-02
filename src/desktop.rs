//! GPUI desktop with one Rustium navigation and rendering path.
use crate::{
    icons::icon,
    input::{self, TextInput},
    profile::{Link, Profile},
    start::{self, Picture},
};
use browser_shell::{
    Result as WebResult,
    nav::{HOME, TAB_LIMIT, allowed},
    rustium::{Engine, Event, WebView},
};
use gpui::{prelude::*, *};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};
use url::Url;
const BAR: f32 = 96.;
const SITE_BAR: f32 = 46.;
const INK: u32 = 0xf7f9ff;
const SUB: u32 = 0xc0cbe1;
const ACCENTS: [u32; 4] = [0x8ae9dd, 0xc7abff, 0xffb892, 0x9ecbff];
const MAX_PINS: usize = 10;
const MAX_SHORTCUTS: usize = 12;
const PANEL: f32 = 358.;
type Cx<'a> = Context<'a, Browser>;
type Button = Stateful<Div>;
#[derive(PartialEq, Clone, Copy, Debug)]
enum Panel {
    Settings,
    Home,
    Shield,
    Bookmarks,
    History,
    Downloads,
    Shortcut,
    Gallery,
    Menu,
}
#[derive(Clone, Debug)]
enum Do {
    Media(player::Control),
    SiteMedia(bool),
    Duplicate,
    ClearCache,
    Minimize,
    Maximize,
    Exit,
    New,
    Close(usize),
    Activate(usize),
    Pin(usize),
    Reopen,
    Visit(String),
    Submit,
    Search,
    Focus,
    Back,
    Next,
    Reload,
    Zoom(i32),
    Bookmark,
    Private,
    Panel(Panel),
    Dismiss,
    Save,
    Reveal(PathBuf),
    ClearDownloads,
    ClearHistory,
    Forget(usize),
    ClearCookies,
    Toggle(&'static str),
    Provider(usize),
    Accent(usize),
    Scene(usize),
    Pick,
    ForgetPhotos,
    Add,
    Edit(usize),
    Remove(usize),
    PinSite,
    SaveShortcut,
    Move(usize),
    Topic(usize),
    News(i32),
    Refresh,
}
struct Tab {
    id: usize,
    view: WebView,
    icon_key: String,
    favicon: Option<Picture>,
    pinned: bool,
    requested: String,
    error: Option<String>,
    dirty: bool,
    zoom: u16,
    size: [u32; 2],
    page_image: Option<Picture>,
}
impl Tab {
    fn loading(&self) -> bool {
        self.view.loading()
    }
    fn url(&self) -> String {
        if let Some(u) = self.view.pending_url() {
            return u.to_string();
        }
        if self.error.is_some() {
            return self.requested.clone();
        }
        self.view
            .url()
            .map(|u| u.as_str().to_owned())
            .unwrap_or_else(|| self.requested.clone())
    }
    fn title(&self) -> String {
        if self.home() {
            return "New tab".into();
        }
        if self.error.is_some() {
            return "Page unavailable".into();
        }
        if self.view.loading() {
            return "Loading…".into();
        }
        self.view
            .title()
            .filter(|t| !t.trim().is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| self.url())
    }
    fn site(&self) -> Option<browser_shell::reader::Site> {
        if self.view.loading()
            || self.error.is_some()
            || !(200..300).contains(&self.view.page()?.status)
        {
            return None;
        }
        browser_shell::reader::Site::at(self.view.url()?).filter(|site| site.endpoint().is_some())
    }
    fn home(&self) -> bool {
        self.url() == HOME && self.error.is_none()
    }
    fn blocked(&self) -> usize {
        self.view
            .page()
            .map(|p| {
                p.stats
                    .reports()
                    .iter()
                    .filter(|r| r.error.as_deref() == Some("Blocked by Waypoint"))
                    .count()
            })
            .unwrap_or(0)
    }
}
enum Message {
    Wall(u64, WebResult<((Picture, Picture), String)>),
    Icon(usize, String, Option<Picture>),
    Feed(u64, bool, WebResult<Vec<crate::news::Story>>),
    Download(usize, WebResult<usize>),
}
struct Browser {
    player: Option<player::Player>,
    selection: usize,
    profile: Profile,
    engine: Engine,
    tabs: Vec<Tab>,
    active: usize,
    next: usize,
    closed: Vec<String>,
    focus: FocusHandle,
    address: Entity<TextInput>,
    search: Entity<TextInput>,
    site_input: Entity<TextInput>,
    label: Entity<TextInput>,
    href: Entity<TextInput>,
    edit: Option<usize>,
    panel: Option<Panel>,
    toast: Option<(String, Instant)>,
    tx: Sender<Message>,
    rx: Receiver<Message>,
    wall: Option<(Picture, Picture)>,
    wall_id: u64,
    wall_credit: String,
    stories: Vec<crate::news::Story>,
    feed_id: u64,
    feed_busy: bool,
    feed_offline: bool,
    feed_at: Option<Instant>,
    news_start: usize,
    downloads: Vec<(PathBuf, String)>,
    pending: usize,
    minute: i64,
    day: i32,
    hover: String,
    area: [u32; 2],
}
fn row() -> Div {
    div().flex().flex_row().items_center()
}
fn column() -> Div {
    div().flex().flex_col()
}
fn short(s: &str, len: usize) -> String {
    let mut it = s.chars();
    let mut a = it.by_ref().take(len).collect::<String>();
    if it.next().is_some() {
        a.push('…')
    }
    a
}
fn field(input: &Entity<TextInput>, t: &str, cx: &mut App) {
    input.update(cx, |a, c| a.set(t, c))
}
fn focus(e: &Entity<TextInput>, w: &mut Window, cx: &mut App) {
    e.update(cx, |a, c| a.activate(w, c))
}
fn content(e: &Entity<TextInput>, cx: &App) -> String {
    e.read(cx).content.to_string()
}
fn area(w: &Window) -> [u32; 2] {
    let s = w.viewport_size();
    let width = f32::from(s.width).clamp(1., 4096.) as u32;
    let h = (f32::from(s.height) - BAR).max(1.) as u32;
    [width, h.min(8192).min(10_000_000 / width)]
}
fn pack_pins(tabs: &mut [Tab], active: usize) -> usize {
    let keep = tabs[active].id;
    tabs.sort_by_key(|t| !t.pinned);
    tabs.iter().position(|t| t.id == keep).unwrap()
}
impl Browser {
    fn new(url: Url, private: bool, w: &mut Window, cx: &mut Cx) -> Self {
        let profile = Profile::new(private);
        let engine = Engine::new(profile.state.scripts);
        let (tx, rx) = mpsc::channel();
        let now = start::clock();
        let mut b = Self {
            player: None,
            selection: 0,
            profile,
            engine,
            tabs: vec![],
            active: 0,
            next: 0,
            closed: vec![],
            focus: cx.focus_handle(),
            address: TextInput::new("Search or enter address", cx),
            search: TextInput::new("Search the web or enter an address", cx),
            site_input: TextInput::new("Search this site", cx),
            label: TextInput::new("Name", cx),
            href: TextInput::new("https://example.org", cx),
            edit: None,
            panel: None,
            toast: None,
            tx,
            rx,
            wall: None,
            wall_id: 0,
            wall_credit: String::new(),
            stories: vec![],
            feed_id: 0,
            feed_busy: false,
            feed_offline: false,
            feed_at: None,
            news_start: 0,
            downloads: vec![],
            pending: 0,
            minute: now.unix_timestamp() / 60,
            day: now.date().to_julian_day(),
            hover: String::new(),
            area: area(w),
        };
        if b.profile.private {
            b.profile.state.news = false;
            b.profile.state.daily = false;
        }
        b.load_wall();
        for u in b.profile.state.pins.clone() {
            if Url::parse(&u).is_ok_and(|url| allowed(&url).is_ok()) {
                b.open(&u, true)
            }
        }
        b.open(url.as_str(), false);
        b.sync(cx);
        if b.current().home() {
            b.feed(false)
        }
        b.focus.focus(w, cx);
        cx.spawn(async move |this, cx| {
            let mut ms = 16;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(ms))
                    .await;
                let Ok(delay) = this.update(cx, |b, cx| b.tick(cx)) else {
                    break;
                };
                ms = delay;
            }
        })
        .detach();
        b
    }
    fn current(&self) -> &Tab {
        &self.tabs[self.active]
    }
    fn current_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }
    fn accent(&self) -> u32 {
        ACCENTS[self.profile.state.accent]
    }
    fn notify(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()))
    }
    fn sync(&mut self, cx: &mut Cx) {
        let url = self.current().url();
        field(
            &self.address,
            if self.current().home() { "" } else { &url },
            cx,
        );
        field(&self.search, "", cx);
        field(&self.site_input, "", cx);
        self.hover.clear();
    }
    fn pins(&mut self) {
        let urls: Vec<_> = self
            .tabs
            .iter()
            .filter(|t| t.pinned)
            .map(Tab::url)
            .collect();
        if self.profile.state.pins != urls {
            self.profile.state.pins = urls;
            self.profile.save()
        }
    }
    fn open(&mut self, url: &str, pinned: bool) {
        if self.tabs.len() >= TAB_LIMIT {
            self.notify("Close a tab to open another");
            return;
        }
        let Ok(mut view) = self.engine.view(self.area) else {
            return;
        };
        let p = &self.profile.state;
        view.set_policy(p.scripts, p.block_ads);
        view.set_content_policy(p.show_images, p.secure_links);
        let zoom = p.zoom;
        let _ = view.resize(self.area, zoom as f32 / 100.);
        let error = view.navigate(url).err();
        self.next += 1;
        self.tabs.push(Tab {
            id: self.next,
            view,
            pinned,
            requested: url.into(),
            dirty: true,
            error,
            zoom,
            size: self.area,
            page_image: None,
            icon_key: String::new(),
            favicon: None,
        });
        self.active = self.tabs.len() - 1;
    }
    fn drop_page(t: &mut Tab, w: &mut Window) {
        if let Some(p) = t.page_image.take() {
            let _ = w.drop_image(p);
        }
    }
    fn load_wall(&mut self) {
        self.refresh_wall(false)
    }
    fn refresh_wall(&mut self, force: bool) {
        self.wall_id += 1;
        let (id, tx) = (self.wall_id, self.tx.clone());
        let p = &self.profile.state;
        let (daily, private) = (p.daily, self.profile.private);
        let i = start::scene(p, self.day);
        let path = i.checked_sub(3).and_then(|k| p.pictures.get(k)).cloned();
        std::thread::spawn(move || {
            let result = if daily {
                crate::online::daily(private, force)
            } else {
                start::wallpaper(i, path).map(|wall| (wall, String::new()))
            };
            let _ = tx.send(Message::Wall(id, result));
        });
    }
    fn feed(&mut self, force: bool) {
        if !self.profile.state.news
            || self.feed_busy
            || (!force
                && self.feed_at.is_some_and(|t| {
                    t.elapsed() < Duration::from_secs(if self.feed_offline { 60 } else { 300 })
                }))
        {
            return;
        }
        self.feed_busy = true;
        self.feed_at = Some(Instant::now());
        self.feed_id += 1;
        let (id, tx, topic) = (self.feed_id, self.tx.clone(), self.profile.state.topic);
        std::thread::spawn(move || {
            let _ = tx.send(Message::Feed(id, force, crate::news::headlines(topic)));
        });
    }
    fn tick(&mut self, cx: &mut Cx) -> u64 {
        let now = start::clock();
        let minute = now.unix_timestamp() / 60;
        let mut changed = false;
        if minute != self.minute {
            self.minute = minute;
            changed = true;
            let d = now.date().to_julian_day();
            if self.day != d || (self.current().home() && minute.rem_euclid(60) == 0) {
                self.day = d;
                if self.profile.state.daily {
                    self.load_wall()
                }
            }
            if self.current().home() {
                self.feed(false)
            }
        }
        while let Ok(m) = self.rx.try_recv() {
            changed = true;
            match m {
                Message::Wall(id, r) if id == self.wall_id => match r {
                    Ok((pair, credit)) => {
                        self.wall_credit = credit;
                        if let Some((a, b)) = self.wall.replace(pair) {
                            cx.drop_image(a, None);
                            cx.drop_image(b, None)
                        }
                    }
                    Err(err) => {
                        self.notify(err);
                        if start::scene(&self.profile.state, self.day) != 0 {
                            self.profile.state.daily = false;
                            self.profile.state.wallpaper = 0;
                            self.profile.save();
                            self.load_wall()
                        }
                    }
                },
                Message::Icon(id, key, picture) => {
                    if let Some(t) = self
                        .tabs
                        .iter_mut()
                        .find(|t| t.id == id && t.icon_key == key && t.pinned)
                    {
                        t.favicon = picture
                    }
                }
                Message::Feed(id, force, r) if id == self.feed_id => {
                    self.feed_busy = false;
                    self.feed_offline = r.is_err();
                    if let Ok(v) = r {
                        let (pos, new) =
                            crate::news::refresh(&self.stories, &v, self.news_start, force);
                        let had = !self.stories.is_empty();
                        self.stories = v;
                        self.news_start = pos;
                        if force && had {
                            self.notify(if new {
                                "Updated headlines"
                            } else {
                                "No new headlines"
                            })
                        }
                    } else if !self.stories.is_empty() {
                        self.notify("Refresh failed · showing saved headlines")
                    }
                }
                Message::Download(i, r) => {
                    self.pending = self.pending.saturating_sub(1);
                    if let Some(item) = self.downloads.get_mut(i) {
                        item.1 = match r {
                            Ok(n) => format!("Saved · {} KB", n.div_ceil(1024)),
                            Err(e) => format!("Failed · {e}"),
                        }
                    }
                }
                _ => {}
            }
        }
        let mut active_changed = false;
        let mut busy = false;
        let mut pinned_loaded = false;
        for (i, t) in self.tabs.iter_mut().enumerate() {
            if t.pinned {
                let key = crate::online::icon_url(&t.url());
                let addr = key.as_ref().map(Url::as_str).unwrap_or_default();
                if t.icon_key != addr {
                    if let Some(old) = t.favicon.take() {
                        cx.drop_image(old, None)
                    }
                    t.icon_key = addr.into();
                    changed = true;
                    if let Some(url) = key {
                        let (tx, id) = (self.tx.clone(), t.id);
                        std::thread::spawn(move || {
                            let icon = crate::online::favicon(&url).ok();
                            let _ = tx.send(Message::Icon(id, url.into(), icon));
                        });
                    }
                }
            }
            if t.error.is_some()
                || (!t.view.loading() && (i != self.active || t.home() || !t.view.needs_poll()))
            {
                continue;
            }
            busy = true;
            match t.view.poll() {
                Ok(Event::Loaded) => {
                    t.requested = t.url();
                    t.dirty = true;
                    pinned_loaded |= t.pinned;
                    if let Some(url) = t.view.url() {
                        self.profile.record(url, &t.title(), false)
                    }
                    if i == self.active {
                        active_changed = true
                    }
                    changed = true;
                }
                Ok(Event::DocumentChanged) => {
                    t.dirty = true;
                    changed = true;
                }
                Ok(Event::Idle) => {
                    if i == self.active && t.view.needs_frame() {
                        t.dirty = true;
                        changed = true;
                    }
                }
                Err(e) => {
                    t.error = Some(e);
                    changed = true
                }
            }
        }
        if pinned_loaded {
            self.pins()
        }
        if active_changed {
            self.selection = 0;
            if self.current().home() {
                self.feed(false)
            }
            self.hover.clear();
        }
        if let Some(n) = self.profile.notice.take() {
            self.notify(n);
            changed = true
        }
        if self
            .toast
            .as_ref()
            .is_some_and(|x| x.1.elapsed().as_secs() >= 4)
        {
            self.toast = None;
            changed = true
        }
        if self.player_tick(cx) {
            busy = true;
            changed = true
        }
        if changed {
            cx.notify()
        }
        if busy {
            16
        } else if self.pending != 0 || self.feed_busy || self.wall.is_none() {
            75
        } else {
            160
        }
    }
    fn visit(&mut self, s: &str, cx: &mut Cx) {
        match start::destination(s, self.profile.state.search) {
            Ok(url) => {
                let t = self.current_mut();
                t.error = t.view.navigate(&url).err();
                t.requested = url;
                t.dirty = true;
                self.sync(cx);
                self.panel = None;
                if self.current().home() {
                    self.feed(false)
                }
            }
            Err(e) => self.notify(e),
        }
    }
    fn save_download(&mut self, link: Option<String>, cx: &mut Cx) {
        let filename = if link.is_some() {
            "download.bin"
        } else {
            "page.html"
        };
        let Ok(url) = Url::parse(&link.unwrap_or_else(|| self.current().url())) else {
            return;
        };
        if !matches!(url.scheme(), "http" | "https") {
            self.notify("Open a website before saving");
            return;
        }
        let path = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_default();
        let chooser = cx.prompt_for_new_path(&path, Some(filename));
        let engine = self.engine.clone();
        cx.spawn(async move |this, cx| {
            let result = chooser.await;
            let _ = this.update(cx, |b, cx| {
                match result {
                    Ok(Ok(Some(p))) if !p.exists() => {
                        let id = b.downloads.len();
                        b.pending += 1;
                        b.downloads.push((p.clone(), "Saving…".into()));
                        b.panel = Some(Panel::Downloads);
                        let tx = b.tx.clone();
                        std::thread::spawn(move || {
                            let _ = tx.send(Message::Download(id, engine.download(&url, &p)));
                        });
                    }
                    Ok(Ok(Some(_))) => {
                        b.notify("Choose a new file name to avoid overwriting a file")
                    }
                    Ok(Ok(None)) => {}
                    _ => b.notify("Could not open the system file picker"),
                }
                cx.notify()
            });
        })
        .detach();
    }
    fn pick(&mut self, cx: &mut Cx) {
        let chooser = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Choose wallpapers".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = chooser.await;
            let _ = this.update(cx, |b, cx| {
                match result {
                    Ok(Ok(Some(paths))) => {
                        let p = &mut b.profile.state;
                        let mut first = None;
                        for path in paths {
                            let i = if let Some(i) = p.pictures.iter().position(|f| *f == path) {
                                i
                            } else if p.pictures.len() < 24 {
                                p.pictures.push(path);
                                p.pictures.len() - 1
                            } else {
                                break;
                            };
                            first.get_or_insert(i + 3);
                        }
                        if let Some(i) = first {
                            p.wallpaper = i;
                            p.daily = false;
                            b.profile.save();
                            b.load_wall()
                        } else {
                            b.notify("The wallpaper gallery holds 24 pictures")
                        }
                    }
                    Ok(Ok(None)) => {}
                    _ => b.notify("The system file picker is unavailable"),
                }
                cx.notify()
            });
        })
        .detach();
    }
}
impl Browser {
    fn shortcuts(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Cx) {
        use Do::*;
        let key = &e.keystroke;
        let m = key.modifiers;
        let k = key.key.as_str();
        if k == "f11" {
            self.perform(Media(player::Control::Full), w, cx);
            return;
        }
        if self.player.is_some()
            && self.panel.is_none()
            && !m.control
            && !m.platform
            && !m.alt
            && !self.address.read(cx).focus_handle.is_focused(w)
        {
            use player::Control as C;
            let code = match k {
                "escape" => C::Close,
                "space" | "k" => C::Toggle,
                "right" => C::Jump(10),
                "left" => C::Jump(-10),
                "up" => C::Volume(10),
                "down" => C::Volume(-10),
                "m" => C::Mute,
                "f" => C::Full,
                _ => return,
            };
            self.perform(Media(code), w, cx);
            cx.stop_propagation();
            return;
        }
        let action = if m.control || m.platform {
            match k {
                "t" if m.shift => Reopen,
                "t" => New,
                "w" => Close(self.active),
                "l" => Focus,
                "j" => Panel(self::Panel::Downloads),
                "h" => Panel(self::Panel::History),
                "d" => Bookmark,
                "s" => Save,
                "r" => Reload,
                "n" if m.shift => Private,
                "p" if m.shift => Pin(self.active),
                "," => Panel(self::Panel::Settings),
                "=" | "+" => Zoom(10),
                "-" => Zoom(-10),
                "0" => Zoom(0),
                "tab" => Activate(
                    (self.active + if m.shift { self.tabs.len() - 1 } else { 1 }) % self.tabs.len(),
                ),
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => Activate(if k == "9" {
                    self.tabs.len() - 1
                } else {
                    k.parse::<usize>().unwrap() - 1
                }),
                _ => return,
            }
        } else if m.alt {
            match k {
                "left" => Back,
                "right" => Next,
                "home" => Visit(HOME.into()),
                _ => return,
            }
        } else {
            match k {
                "enter" if self.panel == Some(self::Panel::Shortcut) => SaveShortcut,
                "enter"
                    if self.search.read(cx).focus_handle.is_focused(w)
                        || self.site_input.read(cx).focus_handle.is_focused(w)
                        || self.address.read(cx).focus_handle.is_focused(w) =>
                {
                    Submit
                }
                "escape" if self.panel.is_none() && self.current().loading() => Reload,
                "escape" => Dismiss,
                "f5" => Reload,
                _ if self.panel.is_none() && !self.current().home() && self.focus.is_focused(w) => {
                    let dy = match k {
                        "pageup" => -0.88,
                        "space" if m.shift => -0.88,
                        "pagedown" | "space" => 0.88,
                        "home" => -1e7,
                        "end" => 1e7,
                        "down" => 0.07,
                        "up" => -0.07,
                        _ => return,
                    };
                    let delta = self.area[1] as f64 * dy;
                    let t = self.current_mut();
                    t.view.scroll(0., delta);
                    t.dirty = true;
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                _ => return,
            }
        };
        cx.stop_propagation();
        self.perform(action, w, cx)
    }
    fn perform(&mut self, a: Do, w: &mut Window, cx: &mut Cx) {
        use self::Panel as P;
        use Do::*;
        let t = self.active;
        let url = self.current().url();
        let title = self.current().title();
        if matches!(
            &a,
            New | Reopen
                | Activate(_)
                | Visit(_)
                | Back
                | Next
                | Reload
                | Submit
                | Search
                | Duplicate
        ) || matches!(&a,Close(i) if *i==self.active)
        {
            self.close_player(cx)
        }
        match a {
            Media(cmd) => self.player_action(cmd, w, cx),
            ClearCache => {
                self.engine.clear_cache();
                self.notify("Cleared the in-memory HTTP cache")
            }
            Duplicate => {
                if self.tabs.len() < TAB_LIMIT {
                    self.open(&url, false);
                    self.sync(cx);
                    self.panel = None
                } else {
                    self.notify("Tab limit reached")
                }
            }
            SiteMedia(block) => {
                let origin = player::origin(self.current());
                if origin.is_empty() {
                    return;
                }
                let p = &mut self.profile.state;
                let list = if block {
                    &mut p.blocked_media
                } else {
                    &mut p.quiet_sites
                };
                if list.contains(&origin) {
                    list.retain(|s| s != &origin)
                } else if list.len() < 128 {
                    list.push(origin)
                } else {
                    self.notify("Site preference limit reached");
                    return;
                }
                self.close_player(cx);
                self.profile.save()
            }
            Minimize => w.minimize_window(),
            Maximize => w.zoom_window(),
            Exit => {
                w.remove_window();
                return;
            }
            New | Reopen => {
                if self.tabs.len() >= TAB_LIMIT {
                    self.notify("Close a tab to open another");
                    cx.notify();
                    return;
                }
                let u = if matches!(a, Reopen) {
                    self.closed.pop().unwrap_or_else(|| HOME.into())
                } else {
                    HOME.into()
                };
                self.open(&u, false);
                self.panel = None;
                self.sync(cx);
                focus(&self.address, w, cx);
            }
            Close(i) if i < self.tabs.len() => {
                let mut tab = self.tabs.remove(i);
                self.closed.push(tab.url());
                if self.closed.len() > 20 {
                    self.closed.remove(0);
                }
                Self::drop_page(&mut tab, w);
                self.pins();
                if self.tabs.is_empty() {
                    w.remove_window();
                    return;
                }
                self.active = if i < t {
                    t - 1
                } else {
                    t.min(self.tabs.len() - 1)
                };
                self.panel = None;
                self.sync(cx);
                self.focus.focus(w, cx)
            }
            Activate(i) if i < self.tabs.len() => {
                self.active = i;
                self.panel = None;
                self.sync(cx);
                self.focus.focus(w, cx)
            }
            Pin(i) if i < self.tabs.len() => {
                if !self.tabs[i].pinned && self.tabs.iter().filter(|t| t.pinned).count() >= MAX_PINS
                {
                    self.notify("Up to ten pinned tabs")
                } else {
                    self.tabs[i].pinned = !self.tabs[i].pinned;
                    let pin = self.tabs[i].pinned;
                    if !pin {
                        self.tabs[i].icon_key.clear();
                        if let Some(p) = self.tabs[i].favicon.take() {
                            let _ = w.drop_image(p);
                        }
                    }
                    self.active = pack_pins(&mut self.tabs, t);
                    self.pins();
                    self.panel = None;
                    self.notify(if pin { "Tab pinned" } else { "Tab unpinned" })
                }
            }
            Visit(u) => {
                self.visit(&u, cx);
                self.focus.focus(w, cx)
            }
            Focus => {
                self.panel = None;
                focus(&self.address, w, cx)
            }
            Submit | Search => {
                let site = self.current().site().filter(|_| {
                    matches!(a, Search) || self.site_input.read(cx).focus_handle.is_focused(w)
                });
                let input = if site.is_some() {
                    &self.site_input
                } else if matches!(a, Search) || self.search.read(cx).focus_handle.is_focused(w) {
                    &self.search
                } else {
                    &self.address
                };
                let s = content(input, cx);
                if !s.trim().is_empty() {
                    if let Some(site) = site {
                        let Some(target) = site.search(&s) else {
                            self.notify("Enter valid search terms");
                            return;
                        };
                        self.visit(target.as_str(), cx);
                    } else {
                        self.visit(&s, cx);
                    }
                    self.focus.focus(w, cx)
                }
            }
            Back | Next | Reload => {
                let tab = self.current_mut();
                if matches!(a, Reload) && tab.view.loading() {
                    tab.view.stop();
                    tab.requested = tab
                        .view
                        .url()
                        .map(|u| u.to_string())
                        .unwrap_or_else(|| HOME.into());
                } else if matches!(a, Reload) && tab.error.is_some() {
                    self.visit(&url, cx)
                } else if matches!(a, Reload) && tab.home() {
                    if self.profile.state.daily {
                        self.refresh_wall(true)
                    }
                    self.feed(true)
                } else {
                    tab.error = None;
                    tab.dirty = true;
                    let r = match a {
                        Back => tab.view.back(),
                        Next => tab.view.forward(),
                        _ => tab.view.reload(),
                    };
                    if let Some(u) = tab.view.pending_url() {
                        tab.requested = u.to_string()
                    }
                    if let Err(e) = r {
                        self.notify(e)
                    }
                }
                self.focus.focus(w, cx);
                self.panel = None;
                self.sync(cx)
            }
            Zoom(by) => {
                let z = if by == 0 {
                    100
                } else {
                    (self.current().zoom as i32 + by).clamp(50, 200) as u16
                };
                self.profile.state.zoom = z;
                self.profile.save();
                self.current_mut().zoom = z;
                self.current_mut().dirty = true;
                self.current_mut().size = [0, 0];
            }
            Bookmark => {
                if let Ok(u) = Url::parse(&url) {
                    let exists = self.profile.state.bookmarks.iter().any(|v| v.url == url);
                    self.profile.record(&u, &title, true);
                    self.notify(if exists {
                        "Bookmark removed"
                    } else {
                        "Page bookmarked"
                    })
                }
            }
            Private => {
                if let Err(e) = std::env::current_exe()
                    .and_then(|exe| std::process::Command::new(exe).arg("--private").spawn())
                {
                    self.notify(e.to_string())
                }
                self.panel = None
            }
            Panel(p) => {
                self.panel = if self.panel == Some(p) { None } else { Some(p) };
                self.focus.focus(w, cx)
            }
            Dismiss => {
                self.panel = None;
                self.toast = None;
                self.focus.focus(w, cx);
                self.sync(cx)
            }
            ClearHistory => {
                self.profile.state.history.clear();
                self.profile.save();
                self.closed.clear();
                self.notify("History cleared")
            }
            ClearCookies => {
                self.engine.clear_session();
                self.notify("Session cleared")
            }
            Forget(i) if i < self.profile.state.bookmarks.len() => {
                self.profile.state.bookmarks.remove(i);
                self.profile.save()
            }
            Save => self.save_download(None, cx),
            Reveal(p) => cx.reveal_path(&p),
            ClearDownloads => {
                if self.pending == 0 {
                    self.downloads.clear()
                } else {
                    self.notify("Wait for active downloads")
                }
            }
            Toggle(key) => {
                let p = &mut self.profile.state;
                let v = match key {
                    "media" => &mut p.media_enabled,
                    "muted" => &mut p.media_muted,
                    "images" => &mut p.show_images,
                    "secure" => &mut p.secure_links,
                    "block" => &mut p.block_ads,
                    "scripts" => &mut p.scripts,
                    "history" => &mut p.keep_history,
                    "daily" => &mut p.daily,
                    "clock" => &mut p.show_clock,
                    "24" => &mut p.clock_24,
                    "news" => &mut p.news,
                    "shortcuts" => &mut p.show_shortcuts,
                    "glass" => &mut p.glass,
                    _ => return,
                };
                *v = !*v;
                if matches!(key, "scripts" | "block" | "images" | "secure") {
                    for tab in &mut self.tabs {
                        tab.view.set_policy(p.scripts, p.block_ads);
                        tab.view.set_content_policy(p.show_images, p.secure_links);
                    }
                    self.notify(
                        "Settings applied to new page loads. Reload open pages to update them.",
                    )
                }
                if key == "daily" {
                    self.load_wall()
                }
                if key == "news" {
                    self.feed_id += 1;
                    self.feed_busy = false;
                    self.stories.clear();
                    self.feed_at = None;
                    self.news_start = 0;
                    if self.current().home() {
                        self.feed(true)
                    }
                }
                self.profile.save()
            }
            Provider(i) => {
                self.profile.state.search = i;
                self.profile.save()
            }
            Accent(i) => {
                self.profile.state.accent = i;
                self.profile.save()
            }
            Scene(i) => {
                self.profile.state.wallpaper = i;
                self.profile.state.daily = false;
                self.profile.save();
                self.load_wall()
            }
            Pick => self.pick(cx),
            ForgetPhotos => {
                self.profile.state.pictures.clear();
                self.profile.state.wallpaper = 0;
                self.profile.state.daily = false;
                self.profile.save();
                self.load_wall()
            }
            Add | Edit(_) | PinSite => {
                let mut target = None;
                let mut link = Link {
                    title: String::new(),
                    url: String::new(),
                };
                if let Edit(i) = a {
                    if i >= self.profile.state.shortcuts.len() {
                        return;
                    }
                    target = Some(i);
                    link = self.profile.state.shortcuts[i].clone()
                }
                if matches!(a, PinSite) {
                    link = Link { url, title }
                }
                if target.is_none() && self.profile.state.shortcuts.len() >= MAX_SHORTCUTS {
                    self.notify("Remove a shortcut before adding another")
                } else {
                    self.edit = target;
                    self.panel = Some(P::Shortcut);
                    field(&self.label, &link.title, cx);
                    field(&self.href, &link.url, cx);
                    focus(&self.label, w, cx)
                }
            }
            SaveShortcut => {
                match start::shortcut(&content(&self.label, cx), &content(&self.href, cx)) {
                    Ok(link) => {
                        let v = &mut self.profile.state.shortcuts;
                        if v.iter()
                            .enumerate()
                            .any(|(i, l)| l.url == link.url && Some(i) != self.edit)
                        {
                            self.notify("This shortcut is already pinned")
                        } else {
                            if let Some(i) = self.edit.take() {
                                v[i] = link
                            } else {
                                v.push(link)
                            }
                            self.profile.state.show_shortcuts = true;
                            self.profile.save();
                            self.panel = None;
                            self.focus.focus(w, cx);
                            self.notify("Saved to your homepage")
                        }
                    }
                    Err(e) => self.notify(e),
                }
            }
            Remove(i) if i < self.profile.state.shortcuts.len() => {
                self.profile.state.shortcuts.remove(i);
                self.profile.save();
                self.panel = Some(P::Home)
            }
            Move(i) if i > 0 && i < self.profile.state.shortcuts.len() => {
                self.profile.state.shortcuts.swap(i, i - 1);
                self.profile.save()
            }
            Topic(i) => {
                if self.profile.state.topic == i {
                    self.feed(true);
                    return;
                }
                self.profile.state.topic = i;
                self.profile.save();
                self.news_start = 0;
                self.feed_busy = false;
                self.stories.clear();
                self.feed(true)
            }
            News(offset) if !self.stories.is_empty() => {
                self.news_start =
                    (self.news_start as i32 + offset).rem_euclid(self.stories.len() as i32) as usize
            }
            Refresh => self.feed(true),
            _ => {}
        }
        if self.current().home() {
            self.feed(false)
        }
        cx.notify()
    }
}
pub fn launch(url: Url, private: bool) -> WebResult<()> {
    let err = std::rc::Rc::new(std::cell::RefCell::new(None));
    let out = err.clone();
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            input::bind(cx);
            let bounds = Bounds::centered(None, size(px(1180.), px(780.)), cx);
            let opening = cx.open_window(
                WindowOptions {
                    titlebar: None,
                    window_decorations: Some(WindowDecorations::Client),
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(600.), px(450.))),
                    app_id: Some("waypoint-browser".into()),
                    ..Default::default()
                },
                move |w, cx| {
                    w.set_window_title("Waypoint");
                    cx.new(|cx| Browser::new(url, private, w, cx))
                },
            );
            cx.spawn(async move |cx| match opening.await {
                Ok(_) => cx.update(|cx| cx.activate(true)),
                Err(e) => {
                    *out.borrow_mut() = Some(format!("Cannot open Waypoint: {e}"));
                    cx.update(|cx| cx.quit())
                }
            })
            .detach();
        });
    let result = err.borrow_mut().take();
    result.map_or(Ok(()), Err)
}
struct Hint(String);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(0x162039))
            .text_color(rgb(INK))
            .text_size(px(12.))
            .px_3()
            .py_1()
            .rounded_md()
            .shadow_md()
            .child(self.0.clone())
    }
}
fn action(id: impl Into<ElementId>, a: Do, cx: &Cx) -> Button {
    row()
        .id(id)
        .cursor_pointer()
        .hover(|s| s.opacity(0.79))
        .on_click(cx.listener(move |this, _, w, cx| {
            cx.stop_propagation();
            this.perform(a.clone(), w, cx)
        }))
}
fn tip(b: Button, t: &str) -> Button {
    let t = t.to_owned();
    b.tooltip(move |_, cx| cx.new(|_| Hint(t.clone())).into())
}
fn tool(id: &'static str, name: &str, label: &str, a: Do, c: u32, cx: &Cx) -> Button {
    tip(
        action(id, a, cx)
            .size(px(32.))
            .rounded(px(9.))
            .justify_center()
            .flex_none()
            .child(icon(name, 18., c)),
        label,
    )
}
fn label(s: impl Into<SharedString>, size: f32, c: u32) -> Div {
    div().text_size(px(size)).text_color(rgb(c)).child(s.into())
}
fn glass(bg: u32) -> Div {
    div()
        .bg(rgba(bg))
        .border_1()
        .border_color(rgba(0xffffff39))
        .rounded(px(18.))
        .overflow_hidden()
}
fn title(s: impl Into<SharedString>) -> Div {
    label(s, 16., INK).font_weight(FontWeight::SEMIBOLD)
}
fn pill(id: impl Into<ElementId>, text: &str, a: Do, selected: bool, col: u32, cx: &Cx) -> Button {
    action(id, a, cx)
        .px_3()
        .h(px(31.))
        .flex_none()
        .rounded_full()
        .justify_center()
        .bg(if selected {
            rgba((col << 8) | 0xff)
        } else {
            rgba(0xffffff12)
        })
        .text_color(rgb(if selected { 0x091627 } else { INK }))
        .text_size(px(12.))
        .font_weight(FontWeight::MEDIUM)
        .child(text.to_owned())
}
impl Browser {
    fn wallpaper(&self, blur: bool, x: f32, y: f32) -> Div {
        let (width, height) = (self.area[0] as f32, self.area[1] as f32 + BAR);
        let layer = div()
            .absolute()
            .left(px(-x))
            .top(px(-y))
            .w(px(width))
            .h(px(height))
            .overflow_hidden();
        if let Some((sharp, frosted)) = &self.wall {
            let p = if blur { frosted } else { sharp };
            layer.child(img(p.clone()).size_full().object_fit(ObjectFit::Cover))
        } else {
            layer.bg(rgb(0x253258))
        }
    }
    fn chrome(&self, cx: &Cx) -> Div {
        let width = self.area[0] as f32;
        let accent = self.accent();
        let p = &self.profile.state;
        let t = self.current();
        let compact = width < 800.;
        let mut bar = row()
            .h(px(43.))
            .px_3()
            .gap(px(6.))
            .w_full()
            .flex_none()
            .child(icon("waypoint", 23., accent))
            .when(!compact, |d| {
                d.child(
                    label("Waypoint", 14., INK)
                        .font_weight(FontWeight::SEMIBOLD)
                        .mr_3(),
                )
            });
        let n = self.tabs.iter().filter(|t| t.pinned).count();
        let free = (width - if compact { 290. } else { 410. }) - n as f32 * 52.;
        let tab_width = (free / (self.tabs.len() - n).max(1) as f32).clamp(92., 221.);
        let mut tabs = row().id("tabs").overflow_x_scroll().min_w_0().gap(px(4.));
        for (i, tab) in self.tabs.iter().enumerate() {
            let selected = self.active == i;
            let c = if selected { INK } else { SUB };
            let b = action(("tab", tab.id), Do::Activate(i), cx)
                .gap(px(8.))
                .px(px(10.))
                .flex_none()
                .w(px(if tab.pinned { 48. } else { tab_width }))
                .h(px(32.))
                .rounded(px(10.))
                .border_1()
                .border_color(if selected { rgba(0xffffff38) } else { rgba(0) })
                .bg(if selected {
                    rgba(0xffffff22)
                } else {
                    rgba(0xffffff08)
                })
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |b, _, w, c| b.perform(Do::Pin(i), w, c)),
                )
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |b, _, w, c| b.perform(Do::Close(i), w, c)),
                )
                .child(if tab.pinned && !tab.home() {
                    if let Some(img_data) = &tab.favicon {
                        img(img_data.clone())
                            .size(px(19.))
                            .object_fit(ObjectFit::Contain)
                            .into_any_element()
                    } else {
                        let letter = Url::parse(&tab.url())
                            .ok()
                            .and_then(|u| u.host_str()?.trim_start_matches("www.").chars().next())
                            .unwrap_or('•');
                        label(letter.to_uppercase().to_string(), 15., accent)
                            .font_weight(FontWeight::SEMIBOLD)
                            .into_any_element()
                    }
                } else {
                    icon(
                        if tab.home() { "waypoint" } else { "globe" },
                        16.,
                        if tab.home() { accent } else { c },
                    )
                    .into_any_element()
                })
                .when(tab.pinned, |d| d.justify_center())
                .when(!tab.pinned, |d| {
                    d.child(label(tab.title(), 13., c).truncate().flex_1())
                        .child(
                            action(("close", tab.id), Do::Close(i), cx)
                                .justify_center()
                                .rounded_full()
                                .size(px(18.))
                                .child(icon("close", 14., c)),
                        )
                });
            tabs = tabs.child(tip(
                b,
                &format!(
                    "{} · Right-click to {}pin",
                    short(&tab.title(), 48),
                    if tab.pinned { "un" } else { "" }
                ),
            ))
        }
        bar = bar
            .child(tabs)
            .child(tool("new", "plus", "New tab  Ctrl+T", Do::New, INK, cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(24.))
                    .h_full()
                    .window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, |e, w, _| {
                        if e.click_count == 2 {
                            w.zoom_window()
                        } else if !cfg!(windows) {
                            w.start_window_move()
                        }
                    }),
            )
            .when(self.profile.private, |d| {
                d.child(icon("private", 17., accent))
                    .child(label("Private", 12., accent))
            })
            .child(tool(
                "tab-pin",
                "pin",
                if t.pinned { "Unpin tab" } else { "Pin tab" },
                Do::Pin(self.active),
                if t.pinned { accent } else { SUB },
                cx,
            ));
        bar = bar
            .child(tool(
                "min-window",
                "minus",
                "Minimize",
                Do::Minimize,
                SUB,
                cx,
            ))
            .child(tool(
                "max-window",
                "max",
                "Maximize or restore",
                Do::Maximize,
                SUB,
                cx,
            ))
            .child(tool(
                "exit-window",
                "close",
                "Close Waypoint",
                Do::Exit,
                INK,
                cx,
            ));
        let saved = p.bookmarks.iter().any(|l| l.url == t.url());
        let addr = row()
            .flex_1()
            .min_w_0()
            .h(px(37.))
            .px_3()
            .gap_2()
            .rounded_full()
            .bg(rgba(0x080e2469))
            .border_1()
            .border_color(rgba(0xffffff26))
            .child(icon(
                if t.home() {
                    "search"
                } else if t.url().starts_with("https:") {
                    "lock"
                } else {
                    "globe"
                },
                15.,
                SUB,
            ))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .text_size(px(14.))
                    .child(self.address.clone()),
            )
            .child(tool(
                "mark",
                "star",
                if saved {
                    "Remove bookmark"
                } else {
                    "Bookmark  Ctrl+D"
                },
                Do::Bookmark,
                if saved { accent } else { INK },
                cx,
            ));
        let controls = row()
            .flex_none()
            .w_full()
            .px_3()
            .gap(px(5.))
            .h(px(BAR - 43.))
            .pb(px(4.))
            .child(tool(
                "back",
                "back",
                "Back",
                Do::Back,
                if t.view.can_back() { INK } else { 0x7785a5 },
                cx,
            ))
            .child(tool(
                "next",
                "forward",
                "Forward",
                Do::Next,
                if t.view.can_forward() { INK } else { 0x7785a5 },
                cx,
            ))
            .child(tool(
                "reload",
                if t.loading() { "close" } else { "reload" },
                "Reload or stop",
                Do::Reload,
                INK,
                cx,
            ))
            .child(tool(
                "home",
                "home",
                "Homepage",
                Do::Visit(HOME.into()),
                INK,
                cx,
            ))
            .child(addr)
            .child(tool(
                "protect",
                if p.block_ads { "shield" } else { "shield-off" },
                "Ad blocker",
                Do::Panel(Panel::Shield),
                if p.block_ads { accent } else { SUB },
                cx,
            ))
            .when(!compact, |d| {
                d.child(tool(
                    "bookmarks",
                    "star",
                    "Bookmarks",
                    Do::Panel(Panel::Bookmarks),
                    INK,
                    cx,
                ))
                .child(tool(
                    "downloads",
                    "download",
                    "Downloads  Ctrl+J",
                    Do::Panel(Panel::Downloads),
                    INK,
                    cx,
                ))
            })
            .child(tool(
                "settings",
                "settings",
                "Settings  Ctrl+,",
                Do::Panel(Panel::Settings),
                INK,
                cx,
            ))
            .child(tool(
                "more",
                "menu",
                "Browser menu",
                Do::Panel(Panel::Menu),
                INK,
                cx,
            ));
        column()
            .relative()
            .h(px(BAR))
            .w_full()
            .flex_none()
            .overflow_hidden()
            .when(p.glass, |d| d.child(self.wallpaper(true, 0., 0.)))
            .child(
                column()
                    .size_full()
                    .bg(rgba(if p.glass { 0x0c112ba8 } else { 0x10192eff }))
                    .border_b_1()
                    .border_color(rgba(0xffffff22))
                    .child(bar)
                    .child(controls),
            )
    }
    fn document(&mut self, w: &mut Window, cx: &Cx) -> AnyElement {
        let has_media = self.can_play();
        let area = self.area;
        let t = self.current_mut();
        if t.size != area {
            if let Err(e) = t.view.resize(area, t.zoom as f32 / 100.) {
                t.error = Some(e)
            }
            t.size = area;
            t.dirty = true
        }
        if t.error.is_none()
            && t.view.page().is_some()
            && !t.view.loading()
            && (t.dirty || t.page_image.is_none())
        {
            match t.view.frame() {
                Ok(f) => {
                    if let Some(img) = image::RgbaImage::from_raw(f.size[0], f.size[1], f.rgba) {
                        Self::drop_page(t, w);
                        t.page_image = Some(start::picture(img));
                        t.dirty = false
                    }
                }
                Err(e) => t.error = Some(e),
            }
        }
        let base = column()
            .relative()
            .size_full()
            .justify_center()
            .items_center()
            .gap_3()
            .bg(rgb(0x131c31));
        if let Some(e) = &t.error {
            return base
                .child(title("Unable to open this page"))
                .child(label(short(e, 180), 14., SUB))
                .child(pill(
                    "retry",
                    "Try again",
                    Do::Reload,
                    true,
                    self.accent(),
                    cx,
                ))
                .into_any_element();
        }
        if t.view.loading() {
            return base
                .child(label("Opening page…", 15., SUB))
                .child(pill("stop", "Stop", Do::Reload, false, INK, cx))
                .into_any_element();
        }
        if let Some(pic) = &t.page_image {
            let top = BAR
                + if t.site().is_some() { SITE_BAR } else { 0. }
                + if has_media { SITE_BAR } else { 0. };
            let pt = move |p: Point<Pixels>| [f32::from(p.x), f32::from(p.y) - top];
            return base
                .id("document")
                .child(img(pic.clone()).size_full().object_fit(ObjectFit::Fill))
                .when(!self.hover.is_empty(), |d| d.cursor_pointer())
                .on_scroll(cx.listener(|b, e: &ScrollEvent, _, cx| {
                    let d = e.delta.pixel_delta(px(46.));
                    let t = b.current_mut();
                    t.view
                        .scroll(-f32::from(d.x) as f64, -f32::from(d.y) as f64);
                    t.dirty = true;
                    cx.notify()
                }))
                .on_mouse_move(cx.listener(move |b, e: &MouseMoveEvent, _, cx| {
                    let pos = pt(e.position);
                    let t = b.current_mut();
                    t.view.hover(Some(pos));
                    let href = t.view.link_at(pos).map(|l| l.href).unwrap_or_default();
                    if href != b.hover {
                        b.hover = href;
                        cx.notify()
                    }
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |b, e: &MouseDownEvent, _, cx| {
                        if let Some(link) = b.current().view.link_at(pt(e.position)) {
                            b.save_download(Some(link.href), cx)
                        }
                    }),
                )
                .on_mouse_down(
                    MouseButton::Middle,
                    cx.listener(move |b, e: &MouseDownEvent, _, cx| {
                        if let Some(link) = b.current().view.link_at(pt(e.position)) {
                            b.open(&link.href, false);
                            b.sync(cx);
                            cx.notify()
                        }
                    }),
                )
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |b, e: &MouseDownEvent, w, cx| {
                        b.focus.focus(w, cx);
                        match b.current_mut().view.click(pt(e.position)) {
                            Ok(Some(link)) => {
                                if e.modifiers.control || link.new_tab {
                                    b.open(&link.href, false);
                                    b.sync(cx)
                                } else {
                                    b.visit(&link.href, cx)
                                }
                            }
                            Ok(None) => {}
                            Err(e) => b.notify(e),
                        }
                        cx.notify()
                    }),
                )
                .into_any_element();
        }
        base.into_any_element()
    }
}
impl Render for Browser {
    fn render(&mut self, w: &mut Window, cx: &mut Cx) -> impl IntoElement {
        self.area = area(w);
        let player = self.player_view(cx);
        let full = player.is_some() && w.is_fullscreen();
        let show_media = player.is_none() && self.can_play();
        let site = if player.is_some() {
            None
        } else {
            self.current().site()
        };
        if show_media {
            self.area[1] = self.area[1].saturating_sub(SITE_BAR as u32).max(1);
        }
        if site.is_some() {
            self.area[1] = self.area[1].saturating_sub(SITE_BAR as u32).max(1);
        }
        let t = self.current();
        let url = t.url();

        if !self.address.read(cx).focus_handle.is_focused(w) {
            let current = if t.home() { "" } else { url.as_str() };
            if content(&self.address, cx) != current {
                field(&self.address, current, cx)
            }
        }
        let content = if let Some(view) = player {
            view.into_any_element()
        } else if self.current().home() {
            self.homepage(cx).into_any_element()
        } else {
            self.document(w, cx)
        };
        let mut root = column()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(0x0e1734))
            .text_color(rgb(INK))
            .text_size(px(14.))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::shortcuts))
            .when(!full, |d| d.child(self.chrome(cx)))
            .when_some(site, |d, site| {
                d.child(
                    row()
                        .w_full()
                        .h(px(SITE_BAR))
                        .flex_none()
                        .bg(rgb(0x16233b))
                        .px_4()
                        .gap_3()
                        .child(label(format!("Search {}", site.name()), 14., 0x8ae9dd))
                        .child(
                            div()
                                .bg(rgb(0x23334e))
                                .rounded_lg()
                                .px_3()
                                .py_1()
                                .flex_1()
                                .min_w_0()
                                .child(self.site_input.clone()),
                        )
                        .child(
                            action("site-search", Do::Search, cx)
                                .rounded_lg()
                                .px_3()
                                .h(px(30.))
                                .bg(rgb(0x8ae9dd))
                                .child(label("Search", 14., 0x13203d)),
                        ),
                )
            })
            .when(show_media, |d| d.child(self.media_bar(cx)))
            .child(div().flex_1().min_h_0().w_full().child(content));
        if !self.hover.is_empty() && !self.current().home() {
            root = root.child(
                label(short(&self.hover, 96), 12., INK)
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .bg(rgb(0x202a45))
                    .px_3()
                    .py_1(),
            );
        }
        if let Some(p) = self.panel {
            root = root
                .child(
                    div()
                        .absolute()
                        .top(px(BAR))
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .bg(rgba(0x05091c38))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|b, _, w, cx| {
                                cx.stop_propagation();
                                b.perform(Do::Dismiss, w, cx)
                            }),
                        ),
                )
                .child(self.drawer(p, cx));
        }
        if let Some((msg, _)) = &self.toast {
            root = root.child(
                label(short(msg, 108), 13., INK)
                    .absolute()
                    .bottom_5()
                    .left_5()
                    .max_w(px(370.))
                    .bg(rgb(0x1c2842))
                    .border_1()
                    .border_color(rgba(0xffffff30))
                    .rounded_lg()
                    .shadow_lg()
                    .px_4()
                    .py_2(),
            );
        }
        root
    }
}
#[path = "player.rs"]
mod player;
#[path = "surfaces.rs"]
mod surfaces;

#[cfg(test)]
mod tests {
    use super::{Duration, Engine, HOME, Tab, WebResult, pack_pins};
    fn tab(engine: &Engine, id: usize, pinned: bool) -> Tab {
        Tab {
            id,
            view: engine.view([640, 480]).unwrap(),
            requested: HOME.into(),
            error: None,
            pinned,
            dirty: true,
            zoom: 100,
            size: [640, 480],
            page_image: None,
            icon_key: String::new(),
            favicon: None,
        }
    }
    #[test]
    fn pin_and_unpin_keep_active_identity() {
        let engine = Engine::new(false);
        let mut tabs = [
            tab(&engine, 1, false),
            tab(&engine, 2, true),
            tab(&engine, 3, true),
        ];
        let active = pack_pins(&mut tabs, 0);
        assert_eq!(tabs.each_ref().map(|t| t.id), [2, 3, 1]);
        assert_eq!(tabs[active].id, 1);
        tabs[0].pinned = false;
        let active = pack_pins(&mut tabs, 0);
        assert_eq!(tabs[active].id, 2);
        assert_eq!(tabs[0].id, 3);
    }
    #[test]
    fn desktop_uses_rustium_for_navigation_and_history() -> WebResult<()> {
        let mut t = tab(&Engine::new(false), 1, false);
        t.view.navigate(HOME)?;
        t.view.settle(Duration::from_secs(15))?;
        assert!(t.home());
        t.view.navigate("waypoint://start/guide")?;
        assert!(!t.home());
        t.view.settle(Duration::from_secs(15))?;
        assert_eq!(t.url(), "waypoint://start/guide");
        t.view.back()?;
        assert!(t.home());
        t.view.settle(Duration::from_secs(15))?;
        assert!(t.view.can_forward());
        t.view.forward()?;
        assert!(!t.home());
        Ok(())
    }
}
