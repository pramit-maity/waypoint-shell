//! Bounded HTTP transport shared by the CLI, the shell and the standalone preview renderer.
#[path = "../../browser-runtime/src/policy.rs"]
mod policy;
use crate::{
    Result, demo,
    nav::{Ticket, allowed},
};
use blitz_traits::net::{Method, NetHandler, NetProvider, Request};
use std::{
    io::Cursor,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use url::Url;

const MAX_HTML: u64 = 5 * 1024 * 1024;
const MAX_ASSET: u64 = 6 * 1024 * 1024;
const TOTAL_BYTES: usize = 36 * 1024 * 1024;
const ASSETS: usize = 96;
type Job = Box<dyn FnOnce() + Send>;
#[derive(Clone)]
pub struct Workers(mpsc::SyncSender<Job>);
impl Workers {
    pub fn new(count: usize) -> Self {
        let (tx, rx) = mpsc::sync_channel::<Job>(192);
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..count.clamp(1, 8) {
            let rx = rx.clone();
            thread::Builder::new()
                .name("fetch".into())
                .stack_size(6 * 1024 * 1024)
                .spawn(move || {
                    loop {
                        let job = rx.lock().unwrap().recv();
                        match job {
                            Ok(job) => {
                                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                            }
                            Err(_) => break,
                        }
                    }
                })
                .expect("fetch thread");
        }
        Self(tx)
    }
    pub fn submit(&self, job: impl FnOnce() + Send + 'static) -> Result<()> {
        self.0
            .try_send(Box::new(job))
            .map_err(|_| "Request queue full".into())
    }
}
#[derive(Clone)]
pub struct Client {
    loader: Arc<Result<browser_loader::Loader>>,
    pub javascript: bool,
    pub images: bool,
    pub secure: bool,
    pub block_ads: bool,
    pub assets: Workers,
}
#[derive(Debug)]
pub struct Source {
    pub media: Vec<crate::media::Candidate>,
    pub live: Option<crate::live::Live>,
    pub script_note: Option<String>,
    pub url: Url,
    pub status: u16,
    pub html: String,
}
struct Body {
    url: Url,
    status: u16,
    media: String,
    bytes: Vec<u8>,
}
impl Default for Client {
    fn default() -> Self {
        Self {
            javascript: true,
            images: true,
            secure: false,
            block_ads: false,
            loader: Arc::new(
                browser_loader::Loader::with_limits(browser_loader::Limits {
                    max_bytes: MAX_HTML as usize,
                    ..Default::default()
                })
                .map(|l| l.with_web_urls(true))
                .map_err(|e| e.to_string()),
            ),
            assets: Workers::new(5),
        }
    }
}
fn network(u: &Url) -> Result<()> {
    allowed(u)?;
    if !matches!(u.scheme(), "http" | "https") {
        return Err("Unsupported network destination".into());
    }
    Ok(())
}
fn local(u: &Url) -> bool {
    match u.host() {
        Some(url::Host::Ipv4(ip)) => {
            ip.is_loopback() || ip.is_link_local() || ip.is_private() || ip.is_unspecified()
        }
        Some(url::Host::Ipv6(ip)) => {
            ip.is_loopback()
                || ip.is_unicast_link_local()
                || ip.is_unique_local()
                || ip.is_unspecified()
        }
        Some(url::Host::Domain(h)) => {
            let h = h.trim_end_matches('.');
            h == "localhost" || h.ends_with(".localhost") || h.ends_with(".local")
        }
        None => true,
    }
}
pub fn asset_allowed(page: &Url, u: &Url) -> Result<()> {
    if u.scheme() == "data" {
        return Ok(());
    }
    network(u)?;
    if page.scheme() == "waypoint"
        || (page.scheme() == "https" && u.scheme() != "https")
        || (!local(page) && local(u))
    {
        return Err("Blocked subresource".into());
    }
    Ok(())
}
// Most assets keep the original 6 MiB cap. Large SFNT fonts (notably CJK)
// get a separate post-decompression limit. A filename alone never opts in.
const MAX_FONT: u64 = 12 * 1024 * 1024;
const MAX_RETRIES: usize = 2;

fn mime(header: &str) -> String {
    header
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}
fn is_font_type(media: &str) -> bool {
    matches!(
        media,
        "font/ttf"
            | "font/otf"
            | "font/collection"
            | "application/x-font-ttf"
            | "application/x-font-opentype"
            | "application/font-sfnt"
    )
}

fn validate_large_font(bytes: &[u8], media: &str) -> Result<()> {
    if bytes.len() as u64 <= MAX_ASSET {
        return Ok(());
    }
    let tag = bytes.get(..4);
    if bytes.len() as u64 > MAX_FONT
        || !is_font_type(media)
        || !matches!(tag, Some(b"\0\x01\0\0" | b"true" | b"OTTO" | b"ttcf"))
    {
        return Err("Oversized resource without a supported font type and signature".into());
    }
    Ok(())
}

fn diagnostic_url(url: &Url) -> String {
    if !matches!(url.scheme(), "https" | "http")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return format!("{}:", url.scheme());
    }
    // Never retain inline data, credentials, queries or fragments in the ledger.
    url[..url::Position::AfterPath].chars().take(1024).collect()
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct ResourceReport {
    pub url: String,
    pub final_url: String,
    pub status: Option<u16>,
    pub media: String,
    pub bytes: usize,
    pub retries: Vec<String>,
    pub error: Option<String>,
}
impl ResourceReport {
    fn new(url: &Url) -> Self {
        let url = diagnostic_url(url);
        Self {
            final_url: url.clone(),
            url,
            status: None,
            media: String::new(),
            bytes: 0,
            retries: Vec::new(),
            error: None,
        }
    }
    fn retry(&mut self, reason: String, cancelled: &impl Fn() -> bool) -> bool {
        if self.retries.len() >= MAX_RETRIES || cancelled() {
            return false;
        }
        // One shared retry budget across the entire redirect chain.
        let delay = if self.retries.is_empty() { 150 } else { 450 };
        for _ in 0..delay / 25 {
            thread::sleep(Duration::from_millis(25));
            if cancelled() {
                return false;
            }
        }
        self.retries.push(reason);
        true
    }
}
impl Client {
    fn get(
        &self,
        url: Url,
        page: &Url,
        cancel: impl Fn() -> bool,
        report: &mut ResourceReport,
        accept: &str,
    ) -> Result<Body> {
        let loader = self.loader.as_ref().as_ref().map_err(Clone::clone)?;
        loop {
            if cancel() {
                return Err("Stopped".into());
            }
            report.status = None;
            report.media.clear();
            let reply = match block(loader.asset(
                page,
                url.clone(),
                accept,
                MAX_FONT as usize,
                if self.block_ads {
                    filtered_asset
                } else {
                    |p, u| asset_allowed(p, u).is_ok()
                },
            )) {
                Ok(r) => r,
                Err(e) => {
                    let interrupted = matches!(
                        &e,
                        browser_loader::LoadError::Timeout
                            | browser_loader::LoadError::InvalidLength
                    ) || matches!(&e,browser_loader::LoadError::Network(err) if err.is_timeout()||err.is_body());
                    if interrupted && report.retry("Transfer interrupted".into(), &cancel) {
                        continue;
                    }
                    return Err(e.to_string());
                }
            };
            let status = reply.status.as_u16();
            report.status = Some(status);
            report.final_url = diagnostic_url(&reply.final_url);
            if matches!(status, 408 | 502 | 503 | 504)
                && !reply.headers.contains_key("retry-after")
                && report.retry(format!("HTTP {status}"), &cancel)
            {
                continue;
            }
            if !(200..300).contains(&status) || matches!(status, 204 | 205) {
                return Err(format!("HTTP {status}"));
            }
            let media = reply
                .headers
                .get("content-type")
                .and_then(|h| h.to_str().ok())
                .unwrap_or("")
                .to_string();
            report.media = mime(&media);
            if cancel() {
                return Err("Stopped".into());
            }
            return Ok(Body {
                url: reply.final_url,
                status,
                media,
                bytes: reply.body,
            });
        }
    }
    fn media_page(url: Url) -> Source {
        Source{media:vec![crate::media::Candidate::direct(&url)],live:None,script_note:Some("Media ready for user request".into()),status:0,url,
        html:r#"<!doctype html><title>Media • Rustium</title><body style="margin:0;background:#10182b;color:#eefaff;font-family:sans-serif;padding:8%"><h1>Open media</h1><p>Choose Play above to load this address in the Rustium player.</p><p>Supports short MP4, M4A, MP3, WAV, FLAC and Vorbis files up to 48 MiB.</p>"#.into()}
    }
    pub fn media_bytes(&self, page: &Url, item: &crate::media::Candidate) -> Result<Vec<u8>> {
        let loader = self.loader.as_ref().as_ref().map_err(Clone::clone)?;
        let allow: fn(&Url, &Url) -> bool = match (item.same_origin, self.block_ads) {
            (true, true) => filtered_script,
            (true, false) => |p, u| p.origin() == u.origin() && asset_allowed(p, u).is_ok(),
            (false, true) => filtered_asset,
            (false, false) => |p, u| asset_allowed(p, u).is_ok(),
        };
        if !allow(page, &item.url) {
            return Err("Media blocked by page or browser policy".into());
        }
        let r = block(loader.asset(
            page,
            item.url.clone(),
            "video/mp4,audio/*;q=0.9,*/*;q=0.1",
            rustium_media::BYTES,
            allow,
        ))
        .map_err(|e| e.to_string())?;
        if r.status.as_u16() != 200 {
            return Err(format!("Media returned HTTP {}", r.status));
        }
        let ty = r
            .content_type()
            .map(|m| m.essence_str().to_owned())
            .unwrap_or_default();
        if !ty.is_empty() && !crate::media::playable(&ty) && ty != "application/octet-stream" {
            return Err("The server did not supply supported media".into());
        }
        Ok(r.body)
    }
    pub fn clear_cache(&self) {
        if let Ok(l) = self.loader.as_ref() {
            l.clear_cache()
        }
    }
    pub fn clear_session(&self) {
        if let Ok(l) = self.loader.as_ref() {
            l.clear_session()
        }
    }
    pub fn download(&self, url: &Url, path: &std::path::Path) -> Result<usize> {
        network(url)?;
        let loader = self.loader.as_ref().as_ref().map_err(Clone::clone)?;
        let r = block(loader.download(url.as_str(), path, 256 << 20)).map_err(|e| e.to_string())?;
        Ok(r.bytes_received)
    }
    pub fn load(&self, t: &Ticket) -> Result<Source> {
        self.source(&t.url, || t.cancelled())
    }
    pub fn source(&self, u: &Url, cancel: impl Fn() -> bool) -> Result<Source> {
        let mut current = u.clone();
        let mut seen = std::collections::HashSet::new();
        loop {
            if cancel() {
                return Err("Stopped".into());
            }
            if self.secure && current.scheme() == "http" && !local(&current) {
                current.set_scheme("https").map_err(|_| "HTTPS required")?;
            }
            let (mut source, readable) = self.document(&current, &cancel)?;
            if cancel() {
                return Err("Stopped".into());
            }
            if let Some(live) = source.live.as_mut()
                && let Some(target) = self.take_effects(&source.url, live)
                && (200..300).contains(&source.status)
                && seen.len() < 3
                && seen.insert(target.clone())
            {
                if target[..url::Position::AfterQuery] == source.url[..url::Position::AfterQuery]
                    && target.fragment() != source.url.fragment()
                {
                    source.url = target;
                } else {
                    current = target;
                    continue;
                }
            }
            if readable
                && (200..300).contains(&source.status)
                && let Some(view) = crate::reader::view(&source.url, &source.html)
            {
                source.live = None;
                source.html = view.markup;
                source.script_note = Some(view.note.into());
            }
            return Ok(source);
        }
    }
    pub(crate) fn take_effects(&self, page: &Url, live: &mut crate::live::Live) -> Option<Url> {
        let (intent, writes) = std::mem::take(&mut live.changes);
        if let Ok(loader) = self.loader.as_ref() {
            loader.store_document_cookies(page, &writes)
        }
        let target = Url::parse(&intent?).ok()?;
        (target.origin() == page.origin() && network(&target).is_ok()).then_some(target)
    }
    fn document(&self, u: &Url, cancel: &impl Fn() -> bool) -> Result<(Source, bool)> {
        allowed(u)?;
        if cancel() {
            return Err("Stopped".into());
        }
        if u.scheme() == "waypoint" {
            return Ok((
                Source {
                    media: vec![],
                    url: u.clone(),
                    live: None,
                    script_note: None,
                    html: demo::document(u.path()),
                    status: 200,
                },
                false,
            ));
        }
        let loader = self.loader.as_ref().as_ref().map_err(Clone::clone)?;
        if crate::media::extension(u) {
            return Ok((Self::media_page(u.clone()), false));
        }
        let result = block(loader.load(u.clone())).map_err(|e| match e {
            browser_loader::LoadError::Address(browser_loader::AddressError::Scheme) => {
                "Only HTTP and HTTPS can be loaded".to_string()
            }
            e => e.to_string(),
        })?;
        if cancel() {
            return Err("Stopped".into());
        }
        allowed(&result.final_url)?;
        let disposition = result.headers.contains_key("content-disposition");
        let mut policies: Vec<String> = result
            .headers
            .get_all("content-security-policy")
            .iter()
            .map(|v| v.to_str().unwrap_or("script-src 'none'").to_owned())
            .collect();
        let status = result.status.as_u16();
        if matches!(status, 204 | 205 | 304) {
            return Err(format!("No new document (HTTP {status})"));
        }
        let body = Body {
            media: result
                .headers
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .into(),
            status,
            url: result.final_url,
            bytes: result.body,
        };
        let media = body
            .media
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if (200..300).contains(&status) && crate::media::playable(&media) && !disposition {
            return Ok((Self::media_page(body.url), false));
        }
        let html = match media.as_str() {
            "text/html" | "application/xhtml+xml" | "" => decode(&body.bytes, &body.media),
            "text/plain" | "text/css" | "application/json" | "application/xml" | "text/xml" => {
                format!(
                    "<!doctype html><meta charset=utf-8><title>Source</title><pre style='white-space:pre-wrap;overflow-wrap:anywhere'>{}</pre>",
                    escape(&decode(&body.bytes, &body.media))
                )
            }
            "image/png" | "image/jpeg" | "image/webp" | "image/gif" | "image/bmp"
            | "image/svg+xml" | "image/avif" | "image/heic" | "image/jxl" | "image/tiff"
            | "image/x-icon" => {
                check_dimensions(&body.bytes)?;
                use base64::Engine as _;
                let b64 = base64::engine::general_purpose::STANDARD.encode(body.bytes);
                format!(
                    "<!doctype html><title>Image</title><body style='background:#162438;margin:0;text-align:center'><img style='max-width:100%;height:auto' src='data:{media};base64,{b64}'>"
                )
            }
            _ => return Err(format!("Unsupported page type • {media}")),
        };
        let (mut live, mut script_note) = (None, None);
        let mut html = html;
        let is_html = matches!(media.as_str(), "text/html" | "application/xhtml+xml" | "");
        let valid_policy =
            !disposition && is_html && meta_policies(&html, &mut policies) && policies.len() <= 32;
        let mut candidates = if valid_policy && (200..300).contains(&status) {
            crate::media::discover(&body.url, &html, &policies)
        } else {
            vec![]
        };
        let media_policy = policies.clone();
        if matches!(media.as_str(), "text/html" | "application/xhtml+xml" | "")
            && self.javascript
            && html
                .as_bytes()
                .windows(7)
                .any(|w| w.eq_ignore_ascii_case(b"<script"))
        {
            if disposition || !valid_policy || policy::Rules::new(&policies).blocked() {
                script_note = Some("Scripts skipped by document policy".into());
            } else {
                if !policies.is_empty() {
                    script_note = Some("Document policy · isolated scripts".into())
                }
                let scripts = self.scripts(&body.url, &html, &policies, cancel);
                if cancel() {
                    return Err("Stopped".into());
                }
                match crate::live::Live::with_policy(
                    &body.url,
                    &html,
                    scripts,
                    policies,
                    loader.document_cookies(&body.url),
                    cancel,
                ) {
                    Ok((worker, snapshot)) => {
                        live = Some(worker);
                        if (200..300).contains(&status) {
                            for candidate in
                                crate::media::discover(&body.url, &snapshot, &media_policy)
                            {
                                if candidates.len() < 12 && !candidates.contains(&candidate) {
                                    candidates.push(candidate)
                                }
                            }
                        }
                        html = snapshot
                    }
                    Err(e) => script_note = Some(e),
                }
            }
        }
        if cancel() {
            return Err("Stopped".into());
        }
        Ok((
            Source {
                media: candidates,
                live,
                script_note,
                url: body.url,
                status: body.status,
                html,
            },
            !disposition && matches!(media.as_str(), "text/html" | "application/xhtml+xml" | ""),
        ))
    }
}
fn meta_policies(html: &str, policies: &mut Vec<String>) -> bool {
    if !html
        .as_bytes()
        .windows(5)
        .any(|s| s.eq_ignore_ascii_case(b"<meta"))
    {
        return true;
    }
    let Ok(doc) = (browser_dom::ParseOptions {
        scripting: true,
        ..Default::default()
    })
    .parse(html) else {
        return false;
    };
    for id in doc.by_tag("meta") {
        let n = doc.node(id);
        if n.attribute("http-equiv")
            .is_some_and(|s| s.trim().eq_ignore_ascii_case("content-security-policy"))
        {
            policies.push(n.attribute("content").unwrap_or("script-src 'none'").into());
            if policies.len() > 32 {
                return false;
            }
        }
    }
    true
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn decode(b: &[u8], media: &str) -> String {
    let mut charset = media.split(';').skip(1).find_map(|v| {
        let (k, v) = v.split_once('=')?;
        if !k.trim().eq_ignore_ascii_case("charset") {
            return None;
        }
        encoding_rs::Encoding::for_label(v.trim().trim_matches(['"', 39 as char]).as_bytes())
    });
    if charset.is_none() {
        let head = String::from_utf8_lossy(&b[..b.len().min(1024)]).to_ascii_lowercase();
        if let Some((_, s)) = head.split_once("charset=") {
            let f = s
                .trim_start_matches(['"', 39 as char, ' '])
                .split(['"', 39 as char, '>', ' ', '/', ';'])
                .next()
                .unwrap_or_default();
            charset = encoding_rs::Encoding::for_label(f.as_bytes());
        }
    }
    charset
        .unwrap_or(encoding_rs::UTF_8)
        .decode(b)
        .0
        .into_owned()
}
fn check_dimensions(b: &[u8]) -> Result<usize> {
    if let Ok(format) = image::guess_format(b) {
        let (w, h) = image::ImageReader::with_format(Cursor::new(b), format)
            .into_dimensions()
            .map_err(|e| e.to_string())?;
        if u64::from(w) * u64::from(h) > 12_000_000 || w.max(h) > 12_000 {
            return Err("Oversized image".into());
        }
        return Ok(w as usize * h as usize);
    }
    Ok(0)
}
#[derive(Default)]
pub struct Stats {
    pub pending: AtomicUsize,
    pub done: AtomicUsize,
    pub failed: AtomicUsize,
    started: AtomicUsize,
    budget: Mutex<Budget>,
    cancelled: AtomicBool,
    reports: Mutex<Vec<ResourceReport>>,
}

#[derive(Default)]
struct Budget {
    bytes: usize,
    pixels: usize,
}
impl Budget {
    fn charge(&mut self, bytes: usize, pixels: usize) -> Result<()> {
        if bytes > TOTAL_BYTES - self.bytes {
            return Err("Asset budget exceeded".into());
        }
        if pixels > 24_000_000 - self.pixels {
            return Err("Image budget exceeded".into());
        }
        // Failed reservations cannot starve smaller resources arriving later.
        self.bytes += bytes;
        self.pixels += pixels;
        Ok(())
    }
}
impl Stats {
    pub fn pending(&self) -> usize {
        self.pending.load(Ordering::Acquire)
    }
    pub fn done(&self) -> usize {
        self.done.load(Ordering::Acquire)
    }
    pub fn failed(&self) -> usize {
        self.failed.load(Ordering::Acquire)
    }
    pub fn stop(&self) {
        self.cancelled.store(true, Ordering::Release)
    }
    pub fn reports(&self) -> Vec<ResourceReport> {
        let mut reports = self.reports.lock().unwrap().clone();
        reports.sort_by(|a, b| a.url.cmp(&b.url));
        reports
    }
}
pub struct Resources {
    pub page: Url,
    pub client: Client,
    pub stats: Arc<Stats>,
}

// Account once even on early rejection, a full worker queue, or a panic in the parser.
struct Finish {
    stats: Arc<Stats>,
    report: ResourceReport,
}
impl Finish {
    fn new(stats: Arc<Stats>, url: &Url) -> Self {
        stats.pending.fetch_add(1, Ordering::AcqRel);
        let mut report = ResourceReport::new(url);
        report.error = Some("Asset queue full".into());
        Self { stats, report }
    }
    fn fail(&mut self, handler: Box<dyn NetHandler>, url: Url, reason: String) {
        self.report.error = Some(reason.clone());
        handler.error(url.into(), reason);
    }
}
impl Drop for Finish {
    fn drop(&mut self) {
        if self.report.error.is_some() {
            self.stats.failed.fetch_add(1, Ordering::Relaxed);
        }
        {
            let mut reports = self.stats.reports.lock().unwrap();
            if reports.len() < ASSETS {
                reports.push(self.report.clone());
            }
        }
        self.stats.done.fetch_add(1, Ordering::AcqRel);
        self.stats.pending.fetch_sub(1, Ordering::AcqRel);
    }
}

fn inline_data(url: &Url, report: &mut ResourceReport) -> Result<Vec<u8>> {
    if url.as_str().len() > 9 * 1024 * 1024 {
        return Err("Data URI too large".into());
    }
    let d = data_url::DataUrl::process(url.as_str()).map_err(|_| "Bad data URL")?;
    report.media = mime(&d.mime_type().to_string());
    let (b, _) = d.decode_to_vec().map_err(|_| "Invalid data")?;
    if b.len() as u64 > MAX_ASSET {
        return Err("Data URI too large".into());
    }
    Ok(b)
}

impl NetProvider for Resources {
    fn fetch(&self, _: usize, req: Request, handler: Box<dyn NetHandler>) {
        let stats = self.stats.clone();
        let client = self.client.clone();
        let page = self.page.clone();
        let u = req.url;
        let mut finish = Finish::new(stats.clone(), &u);
        let policy = if req.method != Method::GET {
            Err("Unsupported method".into())
        } else if stats.started.fetch_add(1, Ordering::Relaxed) >= ASSETS {
            Err("Asset count limit".into())
        } else if stats.cancelled.load(Ordering::Acquire) {
            Err("Stopped".into())
        } else {
            asset_allowed(&page, &u).and_then(|_| {
                if !client.images
                    && (req
                        .headers
                        .get("accept")
                        .and_then(|v| v.to_str().ok())
                        .is_some_and(|a| a.starts_with("image/"))
                        || u.as_str().starts_with("data:image/")
                        || u.path().rsplit_once('.').is_some_and(|(_, ext)| {
                            matches!(
                                ext.to_ascii_lowercase().as_str(),
                                "png"
                                    | "jpg"
                                    | "jpeg"
                                    | "gif"
                                    | "svg"
                                    | "webp"
                                    | "avif"
                                    | "bmp"
                                    | "ico"
                                    | "heic"
                                    | "jxl"
                            )
                        }))
                {
                    Err("Images disabled".into())
                } else if client.block_ads && crate::filter::blocked(&u) {
                    Err("Blocked by Waypoint".into())
                } else {
                    Ok(())
                }
            })
        };
        if let Err(reason) = policy {
            finish.fail(handler, u, reason);
            return;
        }
        let response = Arc::new(Mutex::new(Some(handler)));
        let receiver = response.clone();
        let rejected_url = u.to_string();
        let job = move || {
            let mut finish = finish;
            finish.report.error = Some("Resource handler interrupted".into());
            let handler = receiver.lock().unwrap().take().unwrap();
            let stopped = || {
                stats.cancelled.load(Ordering::Acquire)
                    || req.signal.as_ref().is_some_and(|s| s.aborted())
            };
            let mut fetch = || -> Result<(String, Vec<u8>)> {
                if stopped() {
                    return Err("Stopped".into());
                }
                let (uri, data) = if u.scheme() == "data" {
                    ("data:".into(), inline_data(&u, &mut finish.report)?)
                } else {
                    let accept = req
                        .headers
                        .get("accept")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("*/*");
                    let b = client.get(u.clone(), &page, stopped, &mut finish.report, accept)?;
                    (b.url.into(), b.bytes)
                };
                finish.report.bytes = data.len();
                if !client.images
                    && (finish.report.media.starts_with("image/")
                        || image::guess_format(&data).is_ok())
                {
                    return Err("Images disabled".into());
                }
                validate_large_font(&data, &finish.report.media)?;
                let (data, px) = crate::bridge::decode_asset(data, &finish.report.media)?;
                stats.budget.lock().unwrap().charge(data.len(), px)?;
                Ok((uri, data))
            };
            match fetch() {
                Ok((uri, b)) if !stopped() => {
                    handler.bytes(uri, b.into());
                    finish.report.error = None;
                }
                other => {
                    finish.fail(handler, u, other.err().unwrap_or_else(|| "Stopped".into()));
                }
            }
        };
        if let Err(e) = self.client.assets.0.try_send(Box::new(job)) {
            if let Some(h) = response.lock().unwrap().take() {
                h.error(rejected_url, "Asset queue full".into());
            }
            drop(e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocker_applies_to_requests_and_redirects() {
        use std::{
            io::{Read, Write},
            net::TcpListener,
        };
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let page = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
        let addr = page.join("ads.js").unwrap();
        let redirect = page.join("go").unwrap();
        let requests = std::thread::spawn(move || {
            let mut paths = Vec::new();
            for stream in listener.incoming().take(3) {
                let mut stream = stream.unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut request = [0; 4096];
                let n = stream.read(&mut request).unwrap();
                let path = String::from_utf8_lossy(&request[..n])
                    .split_ascii_whitespace()
                    .nth(1)
                    .unwrap()
                    .to_string();
                let reply = if path == "/go" {
                    "HTTP/1.1 302 Found\r\nLocation: /ads.js\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                } else {
                    "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok"
                };
                stream.write_all(reply.as_bytes()).unwrap();
                paths.push(path);
            }
            paths
        });
        let mut client = Client::default();
        let get = |c: &Client, url: &Url| {
            c.get(
                url.clone(),
                &page,
                || false,
                &mut ResourceReport::new(url),
                "*/*",
            )
        };
        client.block_ads = true;
        assert!(get(&client, &addr).is_err());
        assert!(get(&client, &redirect).is_err());
        client.block_ads = false;
        assert!(get(&client, &redirect).is_ok());
        assert_eq!(requests.join().unwrap(), ["/go", "/go", "/ads.js"]);
    }
    #[test]
    fn rejected_reservation_preserves_capacity_for_smaller_assets() {
        let mut budget = Budget::default();
        budget.charge(TOTAL_BYTES - 1024, 23_999_999).unwrap();
        assert!(budget.charge(2048, 1).is_err());
        assert!(budget.charge(512, 2).is_err());
        budget.charge(1024, 1).unwrap();
        assert!(budget.charge(1, 0).is_err());
    }
}

// A request and all of its redirects share a single executor. The user
// session (cookies and cache) belongs to Client, never to a global profile.
fn block<F: std::future::Future>(f: F) -> F::Output {
    static EXEC: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    EXEC.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(3)
            .enable_all()
            .build()
            .expect("I/O runtime")
    })
    .block_on(f)
}

impl Client {
    /// Preload same-origin classic and module entry scripts through the tab's
    /// HTTP stack. The worker still owns script evaluation and submodule loading.
    fn scripts(
        &self,
        page: &Url,
        html: &str,
        policies: &[String],
        stop: &impl Fn() -> bool,
    ) -> Vec<(String, String)> {
        let Ok(loader) = self.loader.as_ref() else {
            return vec![];
        };
        let Ok(doc) = (browser_dom::ParseOptions {
            scripting: true,
            ..Default::default()
        })
        .parse(html) else {
            return vec![];
        };
        let base = doc
            .by_tag("base")
            .find_map(|id| page.join(doc.node(id).attribute("href")?).ok())
            .unwrap_or_else(|| page.clone());
        let rules = policy::Rules::new(policies);
        if !policies.is_empty() && doc.by_tag("base").next().is_some() {
            return vec![];
        }
        let mut urls = Vec::new();
        for id in doc.by_tag("script") {
            let node = doc.node(id);
            let kind = node
                .attribute("type")
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            if !matches!(
                kind.as_str(),
                "" | "module"
                    | "text/javascript"
                    | "application/javascript"
                    | "application/ecmascript"
                    | "text/ecmascript"
            ) || node.attribute("nomodule").is_some()
                || node.attribute("integrity").is_some()
            {
                continue;
            }
            if !policies.is_empty()
                && (kind == "module" || !rules.permits(node.attribute("nonce").unwrap_or(""), true))
            {
                continue;
            }
            let Some(src) = node.attribute("src").filter(|s| !s.is_empty()) else {
                continue;
            };
            let Ok(mut u) = base.join(src) else { continue };
            u.set_fragment(None);
            if u.origin() == page.origin() && asset_allowed(page, &u).is_ok() && !urls.contains(&u)
            {
                urls.push(u)
            }
            if urls.len() == 12 {
                break;
            }
        }
        if urls.is_empty() {
            return vec![];
        }
        block(async {
            let mut jobs = tokio::task::JoinSet::new();
            for url in urls {
                let loader = loader.clone();
                let base = page.clone();
                let filter = self.block_ads;
                jobs.spawn(async move {
                    let r = loader
                        .asset(
                            &base,
                            url.clone(),
                            "*/*",
                            2 << 20,
                            if filter {
                                filtered_script
                            } else {
                                |p, u| p.origin() == u.origin() && asset_allowed(p, u).is_ok()
                            },
                        )
                        .await
                        .ok()?;
                    let media = mime(r.headers.get("content-type")?.to_str().ok()?);
                    if r.status.as_u16() != 200
                        || !matches!(
                            media.as_str(),
                            "text/javascript"
                                | "application/javascript"
                                | "application/ecmascript"
                                | "text/ecmascript"
                        )
                    {
                        return None;
                    }
                    Some((url.to_string(), String::from_utf8(r.body).ok()?))
                });
            }
            let deadline = std::time::Instant::now() + Duration::from_secs(6);
            let mut scripts = vec![];
            let mut total = 0;
            while !jobs.is_empty() && !stop() && std::time::Instant::now() < deadline {
                if let Ok(Some(Ok(Some((url, body))))) =
                    tokio::time::timeout(Duration::from_millis(80), jobs.join_next()).await
                {
                    total += body.len();
                    if total > 6 << 20 {
                        break;
                    }
                    scripts.push((url, body));
                }
            }
            scripts
        })
    }
}

fn filtered_asset(p: &Url, u: &Url) -> bool {
    asset_allowed(p, u).is_ok() && !crate::filter::blocked(u)
}
fn filtered_script(p: &Url, u: &Url) -> bool {
    p.origin() == u.origin() && filtered_asset(p, u)
}
