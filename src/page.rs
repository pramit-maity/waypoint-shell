//! The only module that knows how the preview renders HTML.
use crate::{
    Result,
    nav::resolve_link,
    net::{Client, Resources, Source, Stats},
};
use blitz_dom::{BaseDocument, DocumentConfig, local_name};
use blitz_html::HtmlDocument;
use blitz_traits::{
    shell::{ColorScheme, Viewport},
    time::Timestamp,
};
use browser_paint::desktop::Painter;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use url::Url;

#[derive(Clone, Debug, serde::Serialize)]
pub struct Link {
    pub label: String,
    pub href: String,
    pub new_tab: bool,
}
pub struct Page {
    pub media: Vec<crate::media::Candidate>,
    doc: BaseDocument,
    layout: browser_layout::DesktopLayout,
    canvas: [u8; 4],
    pub live: Option<crate::live::Live>,
    pub script_note: Option<String>,
    pub rules: usize,
    pub nodes: usize,
    pub url: Url,
    base: Option<Url>,
    pub title: String,
    pub status: u16,
    pub stats: Arc<Stats>,
    last: usize,
    dirty: bool,
    started: Instant,
    raster: Painter,
    size: [u32; 2],
    scale: f32,
    restore: Option<[f64; 2]>,
    fragment: Option<String>,
}
fn dimensions([w, h]: [u32; 2], scale: f32) -> Result<Viewport> {
    if w == 0
        || h == 0
        || w.max(h) > 8192
        || u64::from(w) * u64::from(h) > 10_000_000
        || !(0.25..=6.).contains(&scale)
    {
        return Err("Invalid surface size or zoom".into());
    }
    Ok(Viewport::new(w, h, scale, ColorScheme::Light))
}
pub fn guarded<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .unwrap_or_else(|_| Err("Could not render this page".into()))
}
impl Page {
    pub fn new(source: Source, client: Client, size: [u32; 2], scale: f32) -> Result<Self> {
        guarded(|| {
            let stats = Arc::new(Stats::default());
            let config = DocumentConfig {
                base_url: Some(source.url.to_string()),
                viewport: Some(dimensions(size, scale)?),
                net_provider: if source.live.as_ref().is_some_and(|w| w.restricted) {
                    None
                } else {
                    Some(Arc::new(Resources {
                        client,
                        page: source.url.clone(),
                        stats: stats.clone(),
                    }))
                },
                ..Default::default()
            };
            let parsed = crate::bridge::parse(
                &source.html,
                f64::from(size[0]) / f64::from(scale),
                source.live.is_some(),
            )?;
            let doc = HtmlDocument::from_html(&parsed.markup, config).into_inner();
            if doc.tree().len() > 60_000 {
                return Err("Document exceeds the 60,000 node preview limit".into());
            }
            let mut todo = vec![(doc.root_node().id, 0)];
            while let Some((id, depth)) = todo.pop() {
                if depth > 256 {
                    return Err("Document nesting exceeds the preview limit".into());
                }
                if let Some(n) = doc.get_node(id) {
                    todo.extend(n.children.iter().map(|&k| (k, depth + 1)))
                }
            }
            let title = parsed
                .title
                .split_whitespace()
                .take(48)
                .collect::<Vec<_>>()
                .join(" ");
            let title = if title.is_empty() {
                source.url.host_str().unwrap_or("Untitled").into()
            } else {
                title.chars().take(200).collect()
            };
            let base = doc
                .tree()
                .iter()
                .filter_map(|(_, n)| n.element_data())
                .find(|e| {
                    e.name.local == local_name!("base") && e.attr(local_name!("href")).is_some()
                })
                .and_then(|e| resolve_link(&source.url, e.attr(local_name!("href"))?).ok());
            let fragment = source.url.fragment().map(str::to_owned);
            let mut page = Self {
                media: source.media,
                doc,
                layout: Default::default(),
                canvas: browser_paint::desktop::canvas(parsed.canvas)?,
                rules: parsed.rules,
                nodes: parsed.nodes,
                live: source.live,
                script_note: source.script_note,
                url: source.url,
                status: source.status,
                base,
                title,
                stats,
                last: 0,
                dirty: true,
                started: Instant::now(),
                raster: Painter::new(size[0], size[1]),
                size,
                scale,
                restore: None,
                fragment,
            };
            page.update();
            Ok(page)
        })
    }
    pub fn size(&self) -> [u32; 2] {
        self.size
    }
    pub fn scale(&self) -> f32 {
        self.scale
    }
    pub fn resize(&mut self, size: [u32; 2], scale: f32) -> Result<()> {
        if self.size != size || self.scale != scale {
            self.doc.set_viewport(dimensions(size, scale)?);
            self.raster.resize(size[0], size[1]);
            self.size = size;
            self.scale = scale;
            self.dirty = true;
        }
        Ok(())
    }
    pub fn needs_update(&self) -> bool {
        self.dirty || self.last != self.stats.done() || self.doc.is_animating()
    }
    fn update(&mut self) {
        let done = self.stats.done();
        self.doc.handle_messages();
        self.layout.resolve(
            &mut self.doc,
            Timestamp::from_duration(self.started.elapsed()),
        );
        if let Some(xy) = self.restore {
            self.move_to(xy);
        } else if let Some(hash) = &self.fragment {
            self.doc.scroll_to_fragment(hash);
        }
        if self.stats.pending() == 0 && self.stats.done() == done {
            self.restore = None;
            self.fragment = None;
        }
        self.last = done;
        self.dirty = true;
    }
    pub fn settle(&mut self, limit: Duration) -> Result<()> {
        let begin = Instant::now();
        loop {
            self.update();
            if self.stats.pending() == 0 && self.last == self.stats.done() {
                return Ok(());
            }
            if begin.elapsed() > limit {
                return Err("Timed out waiting for assets".into());
            }
            std::thread::sleep(Duration::from_millis(12));
        }
    }
    pub fn pixels(&mut self) -> Result<Vec<u8>> {
        guarded(|| {
            self.update();
            let mut image = self.raster.paint(&mut self.doc, self.size);
            browser_compositor::present_sdr(self.size, &mut image, self.canvas)?;
            self.dirty = false;
            Ok(image)
        })
    }
    pub fn offset(&self) -> [f64; 2] {
        let p = self.doc.viewport_scroll();
        [p.x, p.y]
    }
    pub fn extent(&self) -> [f32; 2] {
        let root = self.doc.root_element();
        [root.scroll_width(), root.scroll_height()]
    }
    fn move_to(&mut self, p: [f64; 2]) {
        let old = self.offset();
        self.doc.scroll_viewport_by(old[0] - p[0], old[1] - p[1]);
    }
    pub fn scroll(&mut self, dx: f64, dy: f64) {
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        self.restore = None;
        self.fragment = None;
        self.dirty |= self.doc.scroll_viewport_by_has_changed(-dx, -dy);
    }
    pub fn position(&mut self, url: Url, restore: Option<[f64; 2]>) {
        self.fragment = url.fragment().map(str::to_owned);
        self.url = url;
        self.restore = restore;
        self.dirty = true;
        if self.fragment.is_none() && restore.is_none() {
            self.move_to([0., 0.]);
        }
    }
    fn link(&self, n: &blitz_dom::Node) -> Option<Link> {
        let e = n.element_data()?;
        if !matches!(e.name.local.as_ref(), "a" | "area") {
            return None;
        }
        let href = e.attr(local_name!("href"))?;
        let url = resolve_link(self.base.as_ref().unwrap_or(&self.url), href).ok()?;
        Some(Link {
            href: url.to_string(),
            label: n
                .text_content()
                .split_whitespace()
                .take(22)
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(150)
                .collect(),
            new_tab: e
                .attr(local_name!("target"))
                .is_some_and(|s| s.eq_ignore_ascii_case("_blank")),
        })
    }
    pub fn links(&self) -> Vec<Link> {
        self.doc
            .tree()
            .iter()
            .filter_map(|(_, n)| self.link(n))
            .take(2048)
            .collect()
    }
    /// Coordinates are in physical texture pixels, even at page zoom.
    pub fn link_at(&self, point: [f32; 2]) -> Option<Link> {
        let id = self
            .doc
            .element_from_point(point[0] / self.scale, point[1] / self.scale)?;
        let mut node = self.doc.get_node(id)?;
        loop {
            if let Some(l) = self.link(node) {
                return Some(l);
            }
            node = node.parent_node()?;
        }
    }
    pub fn action_at(&self, point: [f32; 2]) -> Option<String> {
        self.live.as_ref()?;
        let id = self
            .doc
            .element_from_point(point[0] / self.scale, point[1] / self.scale)?;
        let mut node = self.doc.get_node(id)?;
        loop {
            if let Some(el) = node.element_data() {
                let name: &str = el.name.local.as_ref();
                if let Some(id) = el.attr(local_name!("id"))
                    && id.len() <= 192
                    && !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                {
                    return Some(format!("[id=\"{id}\"]"));
                }
                if name == "button"
                    && self
                        .doc
                        .tree()
                        .iter()
                        .filter(|(_, n)| {
                            n.element_data()
                                .is_some_and(|e| e.name.local == local_name!("button"))
                        })
                        .take(2)
                        .count()
                        == 1
                {
                    return Some("button".into());
                }
            }
            node = node.parent_node()?;
        }
    }
    pub fn pump(&mut self, client: Client) -> Result<bool> {
        if let Some(live) = self.live.as_mut() {
            match live.poll() {
                Ok(Some(html)) => {
                    let refreshed = crate::media::discover(&self.url, &html, &live.media_policy);
                    let xy = self.offset();
                    let source = Source {
                        media: refreshed,
                        live: self.live.take(),
                        script_note: None,
                        url: self.url.clone(),
                        status: self.status,
                        html,
                    };
                    let mut replacement = Self::new(source, client, self.size, self.scale)?;
                    replacement.position(self.url.clone(), Some(xy));
                    *self = replacement;
                    return Ok(true);
                }
                Ok(None) => (),
                Err(e) => {
                    self.live = None;
                    self.script_note = Some(e)
                }
            }
        }
        Ok(false)
    }
    pub fn hover(&mut self, point: Option<[f32; 2]>) {
        self.dirty |= if let Some([x, y]) = point {
            self.doc.set_hover_to(x / self.scale, y / self.scale)
        } else {
            self.doc.clear_hover()
        };
    }
}
impl Drop for Page {
    fn drop(&mut self) {
        self.stats.stop()
    }
}
