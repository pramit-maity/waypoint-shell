//! Rustium embedding API. Workers send documents, while views and render trees stay on the host thread.
// Copyright 2026 Pramit Maity. Rustium Permission License 1.0.
// See https://github.com/pramit-maity/Rustium/blob/main/LICENSE
use crate::{
    Result,
    nav::{Tab, Ticket, address},
    net::{Client, Source, Workers},
    page::{Link, Page, guarded},
};
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};
use url::Url;

/// An engine gives its views a shared session. Use a separate instance for each profile.
#[derive(Clone)]
pub struct Engine {
    client: Client,
    workers: Workers,
}
impl Default for Engine {
    fn default() -> Self {
        Self::new(false)
    }
}
impl Engine {
    /// Scripts require the matching runtime worker beside the host executable.
    pub fn new(javascript: bool) -> Self {
        let mut client = Client::default();
        client.javascript = javascript;
        Self {
            client,
            workers: Workers::new(3),
        }
    }
    pub fn download(&self, url: &Url, path: &std::path::Path) -> Result<usize> {
        self.client.download(url, path)
    }
    pub fn clear_cache(&self) {
        self.client.clear_cache()
    }
    pub fn clear_session(&self) {
        self.client.clear_session()
    }
    /// Views own independent navigation histories, pages and scroll positions.
    pub fn view(&self, size: [u32; 2]) -> Result<WebView> {
        validate(size, 1.)?;
        Ok(WebView {
            engine: self.clone(),
            tab: Tab::new(1),
            page: None,
            flight: None,
            click_pending: false,
            size,
            scale: 1.,
        })
    }
}

fn validate([w, h]: [u32; 2], scale: f32) -> Result<()> {
    if w == 0
        || h == 0
        || w.max(h) > 8192
        || u64::from(w) * u64::from(h) > 10_000_000
        || !(0.25..=6.).contains(&scale)
    {
        return Err("Invalid surface size or zoom".into());
    }
    Ok(())
}

/// Render a source using an existing host's HTTP session and viewport.
pub fn render_source(source: Source, client: Client, size: [u32; 2], scale: f32) -> Result<Page> {
    validate(size, scale)?;
    Page::new(source, client, size, scale)
}

/// Shared by Waypoint, WebView and the reference browser. Check identity and
/// destination before rendering, then update history only if rendering succeeded.
/// Stop the pending ticket on failure if it is still current.
pub fn commit_navigation(
    tab: &mut Tab,
    ticket: &Ticket,
    source: Source,
    client: Client,
    previous: Option<&Page>,
    size: [u32; 2],
    scale: f32,
) -> Result<Page> {
    if !tab.accepts(ticket) {
        return Err("Stale navigation".into());
    }
    crate::nav::allowed(&source.url)?;
    if ticket.url.scheme() != "waypoint" && source.url.scheme() == "waypoint" {
        return Err("An external navigation cannot become a local page".into());
    }
    let mut next = render_source(source, client, size, scale)?;
    if let Some(old) = previous {
        tab.save_scroll(old.offset())
    }
    tab.commit(ticket, next.url.clone(), next.title.clone())?;
    if !ticket.is_visit() {
        next.position(next.url.clone(), tab.current().map(|e| e.scroll))
    }
    Ok(next)
}

struct Flight {
    ticket: Ticket,
    result: Receiver<Result<Source>>,
}
/// A single browsing surface. Keep the view on the UI thread.
pub struct WebView {
    engine: Engine,
    tab: Tab,
    page: Option<Page>,
    flight: Option<Flight>,
    click_pending: bool,
    size: [u32; 2],
    scale: f32,
}
/// RGBA8, premultiplied alpha, row-major order.
pub struct Frame {
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
}
#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Idle,
    Loaded,
    DocumentChanged,
}

impl WebView {
    /// Policies belong to the host and apply to subsequent navigations.
    pub fn set_content_policy(&mut self, images: bool, secure: bool) {
        self.engine.client.images = images;
        self.engine.client.secure = secure;
    }
    pub fn set_policy(&mut self, scripts: bool, block_ads: bool) {
        self.engine.client.javascript = scripts;
        self.engine.client.block_ads = block_ads;
    }
    /// A host can run this request on a background thread after the user presses Play.
    pub fn media_request(
        &self,
        index: usize,
    ) -> Result<impl FnOnce() -> Result<Vec<u8>> + Send + 'static + use<>> {
        let page = self.page().ok_or("Page not ready")?;
        let item = page.media.get(index).ok_or("No media available")?.clone();
        let client = self.engine.client.clone();
        let url = page.url.clone();
        Ok(move || client.media_bytes(&url, &item))
    }
    pub fn page(&self) -> Option<&Page> {
        self.page.as_ref()
    }
    pub fn url(&self) -> Option<&Url> {
        self.page.as_ref().map(|p| &p.url)
    }
    pub fn title(&self) -> Option<&str> {
        self.page.as_ref().map(|p| p.title.as_str())
    }
    /// The provisional address is distinct from the last committed document.
    pub fn pending_url(&self) -> Option<&Url> {
        self.flight.as_ref().map(|flight| &flight.ticket.url)
    }
    pub fn loading(&self) -> bool {
        self.flight.is_some()
    }
    pub fn can_back(&self) -> bool {
        self.tab.can_back()
    }
    pub fn can_forward(&self) -> bool {
        self.tab.can_forward()
    }
    pub fn history_len(&self) -> usize {
        self.tab.history().len()
    }
    pub fn needs_frame(&self) -> bool {
        self.page.as_ref().is_some_and(|p| p.needs_update())
    }
    pub fn needs_poll(&self) -> bool {
        self.loading()
            || self.page.as_ref().is_some_and(|p| {
                p.needs_update()
                    || p.stats.pending() > 0
                    || p.live.as_ref().is_some_and(|l| l.waiting())
            })
    }
    /// Schedule an address, search or built-in page. Drive completion using poll.
    pub fn navigate(&mut self, input: &str) -> Result<()> {
        let t = self.tab.visit(address(input)?)?;
        self.issue(t)
    }
    pub fn back(&mut self) -> Result<()> {
        self.travel(-1)
    }
    pub fn forward(&mut self) -> Result<()> {
        self.travel(1)
    }
    fn travel(&mut self, delta: isize) -> Result<()> {
        let t = self.tab.go(delta).ok_or("No history in that direction")?;
        self.issue(t)
    }
    pub fn reload(&mut self) -> Result<()> {
        let t = self.tab.reload().ok_or("No page to reload")?;
        self.issue(t)
    }
    pub fn stop(&mut self) {
        self.tab.stop();
        self.flight = None;
        if let Some(p) = &self.page {
            p.stats.stop()
        }
    }
    fn issue(&mut self, t: Ticket) -> Result<()> {
        self.click_pending = false;
        // One receiver per navigation. Superseded responses cannot enter the new queue.
        self.flight = None;
        if let Some(p) = &mut self.page {
            self.tab.save_scroll(p.offset());
            if self.tab.fragment_only(&t) {
                self.tab.commit(&t, t.url.clone(), p.title.clone())?;
                let restore = if t.is_visit() {
                    None
                } else {
                    self.tab.current().map(|e| e.scroll)
                };
                p.position(t.url, restore);
                return Ok(());
            }
        }
        let (tx, rx) = mpsc::sync_channel(1);
        let client = self.engine.client.clone();
        let task = t.clone();
        let result = self.engine.workers.submit(move || {
            if task.cancelled() {
                return;
            }
            let res = guarded(|| client.load(&task));
            if !task.cancelled() {
                let _ = tx.send(res);
            }
        });
        if let Err(err) = result {
            self.tab.stop();
            return Err(err);
        }
        self.flight = Some(Flight {
            ticket: t,
            result: rx,
        });
        Ok(())
    }
    pub fn poll(&mut self) -> Result<Event> {
        if let Some(flight) = self.flight.take() {
            let outcome = match flight.result.try_recv() {
                Err(TryRecvError::Empty) => {
                    self.flight = Some(flight);
                    return Ok(Event::Idle);
                }
                Err(TryRecvError::Disconnected) => {
                    Err("Navigation worker disconnected".to_string())
                }
                Ok(result) => result,
            };
            let page = outcome.and_then(|source| {
                commit_navigation(
                    &mut self.tab,
                    &flight.ticket,
                    source,
                    self.engine.client.clone(),
                    self.page.as_ref(),
                    self.size,
                    self.scale,
                )
            });
            match page {
                Ok(page) => {
                    self.page = Some(page);
                    return Ok(Event::Loaded);
                }
                Err(e) => {
                    self.tab.stop();
                    return Err(e);
                }
            }
        }
        if let Some(page) = &mut self.page {
            let changed = guarded(|| page.pump(self.engine.client.clone()))?;
            if let Some(worker) = page.live.as_mut() {
                let target = self.engine.client.take_effects(&page.url, worker);
                if self.click_pending && !worker.in_flight() {
                    self.click_pending = false;
                    if let Some(url) = target {
                        self.navigate(url.as_str())?;
                        return Ok(Event::DocumentChanged);
                    }
                }
            }
            if changed {
                self.tab.update_title(page.title.clone());
                return Ok(Event::DocumentChanged);
            }
        }
        Ok(Event::Idle)
    }
    /// Block for the initial response and assets, not future timers.
    pub fn settle(&mut self, limit: Duration) -> Result<()> {
        let start = Instant::now();
        while self.loading() {
            if start.elapsed() >= limit {
                self.stop();
                return Err("Navigation timed out".into());
            }
            self.poll()?;
            if self.loading() {
                std::thread::sleep(Duration::from_millis(5))
            }
        }
        let p = self.page.as_mut().ok_or("No document")?;
        guarded(|| p.settle(limit.saturating_sub(start.elapsed())))
    }
    pub fn resize(&mut self, size: [u32; 2], scale: f32) -> Result<()> {
        validate(size, scale)?;
        if let Some(p) = &mut self.page {
            p.resize(size, scale)?
        }
        self.size = size;
        self.scale = scale;
        Ok(())
    }
    pub fn scroll(&mut self, dx: f64, dy: f64) {
        if let Some(p) = &mut self.page {
            p.scroll(dx, dy)
        }
    }
    pub fn hover(&mut self, point: Option<[f32; 2]>) {
        if let Some(p) = &mut self.page {
            p.hover(point)
        }
    }
    pub fn link_at(&self, point: [f32; 2]) -> Option<Link> {
        self.page.as_ref()?.link_at(point)
    }
    /// Return links to the host so it can decide whether to open a new tab.
    pub fn click(&mut self, point: [f32; 2]) -> Result<Option<Link>> {
        if self.loading() {
            return Ok(None);
        }
        let Some(p) = self.page.as_mut() else {
            return Ok(None);
        };
        if let Some(link) = p.link_at(point) {
            return Ok(Some(link));
        }
        if let Some(selector) = p.action_at(point)
            && let Some(live) = p.live.as_mut()
        {
            if !live.in_flight() {
                live.trigger(Some(selector))?;
                self.click_pending = true
            }
        }
        Ok(None)
    }
    pub fn frame(&mut self) -> Result<Frame> {
        let p = self.page.as_mut().ok_or("No document")?;
        let rgba = p.pixels()?;
        if rgba.len() != self.size[0] as usize * self.size[1] as usize * 4 {
            return Err("Invalid frame length".into());
        }
        Ok(Frame {
            size: self.size,
            rgba,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nav::HOME;
    const WAIT: Duration = Duration::from_secs(15);
    #[test]
    fn size_and_url_policy() {
        let e = Engine::default();
        assert!(e.view([0, 42]).is_err());
        let mut v = e.view([120, 120]).unwrap();
        assert!(v.resize([8192, 8192], 1.).is_err());
        assert!(v.resize([1, 1], f32::NAN).is_err());
        for url in [
            "file:///a",
            "javascript:alert(1)",
            "https://user:secret@example.com",
        ] {
            assert!(v.navigate(url).is_err());
        }
        assert!(!v.loading());
        assert!(v.frame().is_err());
    }
    #[test]
    fn cancellation_and_stale_delivery() {
        let mut tab = Tab::new(9);
        let old = tab.visit(address(HOME).unwrap()).unwrap();
        let current = tab
            .visit(address("waypoint://start/guide").unwrap())
            .unwrap();
        let s = Source {
            media: vec![],
            live: None,
            script_note: None,
            url: old.url.clone(),
            status: 200,
            html: String::new(),
        };
        assert!(
            commit_navigation(&mut tab, &old, s, Client::default(), None, [200, 120], 1.).is_err()
        );
        assert!(tab.accepts(&current));
        let mut v = Engine::default().view([640, 360]).unwrap();
        v.navigate(HOME).unwrap();
        v.stop();
        assert_eq!(v.poll().unwrap(), Event::Idle);
        assert!(v.page().is_none());
    }
    #[test]
    fn independent_views_and_history() -> Result<()> {
        let e = Engine::default();
        let mut a = e.view([800, 500])?;
        let mut b = e.view([440, 320])?;
        a.navigate(HOME)?;
        a.navigate("waypoint://start/guide")?;
        a.settle(WAIT)?;
        assert_eq!(a.history_len(), 1);
        assert_eq!(a.url().unwrap().path(), "/guide");
        let frame = a.frame()?;
        assert_eq!(frame.rgba.len(), 800 * 500 * 4);
        assert!(frame.rgba.chunks_exact(4).any(|p| p[0] != p[1]));
        a.navigate("waypoint://start/summit")?;
        a.settle(WAIT)?;
        a.back()?;
        a.settle(WAIT)?;
        assert!(a.can_forward());
        assert_eq!(a.url().unwrap().path(), "/guide");
        a.forward()?;
        a.settle(WAIT)?;
        a.reload()?;
        a.settle(WAIT)?;
        assert_eq!(a.history_len(), 2);
        b.navigate("waypoint://start/harbor")?;
        b.settle(WAIT)?;
        assert_eq!(a.url().unwrap().path(), "/summit");
        assert_eq!(b.url().unwrap().path(), "/harbor");
        a.resize([390, 450], 1.25)?;
        assert_eq!(a.frame()?.size, [390, 450]);
        Ok(())
    }
}
