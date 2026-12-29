//! The shell owns tabs and requests. Navigation never depends on a window or a network.
use crate::Result;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use url::Url;
pub const HOME: &str = "waypoint://start/";
pub const HISTORY_LIMIT: usize = 128;
pub const TAB_LIMIT: usize = 12;
pub type TabId = u64;
pub fn allowed(u: &Url) -> Result<()> {
    if u.as_str().len() > 8192 || !u.username().is_empty() || u.password().is_some() {
        return Err("Address is too long or contains credentials".into());
    }
    match u.scheme() {
        "http" | "https" if u.has_host() => Ok(()),
        "waypoint"
            if u.host_str() == Some("start")
                && u.port().is_none()
                && matches!(u.path(), "/" | "/harbor" | "/summit" | "/guide") =>
        {
            Ok(())
        }
        _ => Err("Only HTTP, HTTPS and the built-in pages can open here".into()),
    }
}
pub fn address(input: &str) -> Result<Url> {
    let s = input.trim();
    if s.is_empty() || s.len() > 8192 || s.chars().any(|c| c.is_control()) {
        return Err("Enter an address or search terms".into());
    }
    let host = s.split(['/', '?', '#']).next().unwrap_or_default();
    let bare = host.split(':').next().unwrap_or_default();
    let port = host
        .rsplit_once(':')
        .is_some_and(|(_, p)| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let explicit = s.contains("://") || (!port && host.contains(':') && !host.starts_with('['));
    let local =
        bare.eq_ignore_ascii_case("localhost") || bare == "127.0.0.1" || host.starts_with("[::1]");
    let url = if explicit {
        Url::parse(s)
    } else if !host.contains(char::is_whitespace)
        && (local || bare.contains('.') || port || host.starts_with('['))
    {
        Url::parse(&format!("{}://{s}", if local { "http" } else { "https" }))
    } else {
        let mut u = Url::parse("https://html.duckduckgo.com/html/").unwrap();
        u.query_pairs_mut().append_pair("q", s);
        Ok(u)
    }
    .map_err(|e| format!("Invalid address • {e}"))?;
    allowed(&url)?;
    Ok(url)
}
pub fn resolve_link(base: &Url, href: &str) -> Result<Url> {
    // Special HTTP(S) URLs treat surplus leading slashes as part of the authority prefix.
    let raw = href.trim_matches(|c: char| c <= ' ');
    let slashes = raw.chars().take_while(|c| matches!(c, '/' | '\\')).count();
    let u = if matches!(base.scheme(), "http" | "https") && slashes >= 2 {
        Url::parse(&format!("{}://{}", base.scheme(), &raw[slashes..]))
    } else {
        base.join(raw)
    }
    .map_err(|e| e.to_string())?;
    allowed(&u)?;
    if u.scheme() == "waypoint" && base.scheme() != "waypoint" {
        return Err("A web page cannot open internal pages".into());
    }
    Ok(u)
}
pub fn same_resource(a: &Url, b: &Url) -> bool {
    a[..url::Position::AfterQuery] == b[..url::Position::AfterQuery]
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub url: Url,
    pub title: String,
    pub scroll: [f64; 2],
}
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Mode {
    Visit,
    Replace,
    Traverse(usize),
}
#[derive(Clone, Debug)]
pub struct Ticket {
    pub tab: TabId,
    pub url: Url,
    pub serial: u64,
    abort: Arc<AtomicBool>,
    mode: Mode,
}
impl Ticket {
    pub fn cancelled(&self) -> bool {
        self.abort.load(Ordering::Acquire)
    }
    pub fn is_visit(&self) -> bool {
        self.mode == Mode::Visit
    }
}
#[derive(Debug)]
pub struct Tab {
    id: TabId,
    serial: u64,
    entries: Vec<Entry>,
    cursor: usize,
    pending: Option<Ticket>,
    pub zoom: f32,
}
impl Tab {
    pub fn new(id: TabId) -> Self {
        Self {
            id,
            serial: 0,
            entries: vec![],
            cursor: 0,
            pending: None,
            zoom: 1.,
        }
    }
    pub fn id(&self) -> TabId {
        self.id
    }
    pub fn history(&self) -> &[Entry] {
        &self.entries
    }
    pub fn index(&self) -> Option<usize> {
        self.current().map(|_| self.cursor)
    }
    pub fn current(&self) -> Option<&Entry> {
        self.entries.get(self.cursor)
    }
    pub fn update_title(&mut self, title: String) {
        if let Some(e) = self.entries.get_mut(self.cursor) {
            e.title = title
        }
    }
    pub fn pending(&self) -> Option<&Ticket> {
        self.pending.as_ref()
    }
    pub fn can_back(&self) -> bool {
        self.cursor > 0
    }
    pub fn can_forward(&self) -> bool {
        self.cursor + 1 < self.entries.len()
    }
    pub fn save_scroll(&mut self, xy: [f64; 2]) {
        if let Some(e) = self.entries.get_mut(self.cursor)
            && xy.iter().all(|x| x.is_finite())
        {
            e.scroll = xy
        }
    }
    pub fn stop(&mut self) {
        if let Some(t) = self.pending.take() {
            t.abort.store(true, Ordering::Release)
        }
    }
    fn begin(&mut self, url: Url, mode: Mode) -> Ticket {
        self.stop();
        self.serial += 1;
        let t = Ticket {
            url,
            tab: self.id,
            serial: self.serial,
            mode,
            abort: Default::default(),
        };
        self.pending = Some(t.clone());
        t
    }
    pub fn visit(&mut self, url: Url) -> Result<Ticket> {
        allowed(&url)?;
        let mode = if self.current().is_some_and(|e| e.url == url) {
            Mode::Replace
        } else {
            Mode::Visit
        };
        Ok(self.begin(url, mode))
    }
    pub fn reload(&mut self) -> Option<Ticket> {
        let u = self.current()?.url.clone();
        Some(self.begin(u, Mode::Replace))
    }
    pub fn go(&mut self, step: isize) -> Option<Ticket> {
        let idx = self.cursor.checked_add_signed(step)?;
        let url = self.entries.get(idx)?.url.clone();
        Some(self.begin(url, Mode::Traverse(idx)))
    }
    pub fn accepts(&self, t: &Ticket) -> bool {
        self.pending.as_ref().is_some_and(|p| {
            Arc::ptr_eq(&p.abort, &t.abort)
                && p.serial == t.serial
                && p.tab == t.tab
                && p.url == t.url
        }) && !t.cancelled()
    }
    pub fn fragment_only(&self, t: &Ticket) -> bool {
        self.accepts(t)
            && t.mode != Mode::Replace
            && self.current().is_some_and(|e| {
                same_resource(&t.url, &e.url) && t.url.fragment() != e.url.fragment()
            })
    }
    /// Commits only the newest matching request. A failed request cannot discard forward history.
    pub fn commit(&mut self, t: &Ticket, final_url: Url, title: String) -> Result<()> {
        if !self.accepts(t) {
            return Err("Stale navigation".into());
        }
        allowed(&final_url)?;
        if t.url.scheme() != "waypoint" && final_url.scheme() == "waypoint" {
            return Err("Disallowed redirect".into());
        }
        let title = title
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
            .take(200)
            .collect();
        let entry = Entry {
            url: final_url,
            title,
            scroll: [0., 0.],
        };
        match t.mode {
            Mode::Visit => {
                self.entries.truncate(self.cursor + 1);
                self.entries.push(entry);
                if self.entries.len() > HISTORY_LIMIT {
                    self.entries.remove(0);
                }
                self.cursor = self.entries.len() - 1;
            }
            Mode::Replace | Mode::Traverse(_) => {
                if let Mode::Traverse(i) = t.mode {
                    self.cursor = i;
                }
                let old = &mut self.entries[self.cursor];
                let scroll = if old.url == entry.url {
                    old.scroll
                } else {
                    [0., 0.]
                };
                *old = Entry { scroll, ..entry };
            }
        }
        self.pending = None;
        Ok(())
    }
}
impl Drop for Tab {
    fn drop(&mut self) {
        self.stop()
    }
}
/// A short, in-memory closed-tab stack. Never writes browsing data to disk.
#[derive(Default)]
pub struct Session {
    tabs: Vec<Tab>,
    closed: Vec<Tab>,
    active: usize,
    next: TabId,
}
impl Session {
    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }
    pub fn active(&self) -> Option<TabId> {
        self.tabs.get(self.active).map(Tab::id)
    }
    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }
    pub fn tab_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }
    pub fn select(&mut self, id: TabId) -> bool {
        if let Some(i) = self.tabs.iter().position(|t| t.id == id) {
            self.active = i;
            true
        } else {
            false
        }
    }
    pub fn new_tab(&mut self, focus: bool) -> Result<TabId> {
        if self.tabs.len() >= TAB_LIMIT {
            return Err("Close a tab first (12 tabs maximum)".into());
        }
        self.next += 1;
        self.tabs.push(Tab::new(self.next));
        if focus {
            self.active = self.tabs.len() - 1;
        }
        Ok(self.next)
    }
    pub fn close(&mut self, id: TabId) {
        if let Some(i) = self.tabs.iter().position(|t| t.id == id) {
            let mut removed = self.tabs.remove(i);
            removed.stop();
            if i < self.active || self.active == self.tabs.len() {
                self.active = self.active.saturating_sub(1);
            }
            if removed.current().is_some() {
                self.closed.push(removed);
                if self.closed.len() > 8 {
                    self.closed.remove(0);
                }
            }
        }
    }
    pub fn reopen(&mut self) -> Option<TabId> {
        if self.tabs.len() >= TAB_LIMIT {
            return None;
        }
        let mut t = self.closed.pop()?;
        self.next += 1;
        t.id = self.next;
        self.active = self.tabs.len();
        self.tabs.push(t);
        Some(self.next)
    }
}
