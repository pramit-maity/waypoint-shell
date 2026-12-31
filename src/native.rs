//! Isolated platform compatibility tabs. The desktop controls the helper over
//! inherited pipes, validates all reported locations and never executes page data.
use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
};
use url::Url;

fn valid(s: &str) -> Option<Url> {
    let u = Url::parse(s).ok()?;
    (s.len() <= 16384
        && matches!(u.scheme(), "https" | "http")
        && u.has_host()
        && u.username().is_empty()
        && u.password().is_none())
    .then_some(u)
}
pub fn supported(s: &str) -> bool {
    valid(s).is_some_and(|u| {
        let h = u.host_str().unwrap_or_default().trim_end_matches('.');
        ["youtube.com", "youtu.be", "facebook.com", "instagram.com"]
            .iter()
            .any(|name| {
                h == *name
                    || h.strip_suffix(name)
                        .is_some_and(|prefix| prefix.ends_with('.'))
            })
    })
}
struct Process {
    child: Child,
    tx: mpsc::Sender<Value>,
    rx: mpsc::Receiver<Value>,
    bounds: Value,
}
pub struct Site {
    process: Option<Process>,
    pub url: String,
    pub title: String,
    pub back: bool,
    pub next: bool,
    pub busy: bool,
}
#[cfg(windows)]
const NEED: &str = "Compatibility view unavailable. Install or repair Microsoft Edge WebView2 Runtime and reopen the tab.";
#[cfg(not(windows))]
const NEED: &str =
    "Compatibility view unavailable. Check WebKitGTK 4.1 and your X11 or XWayland display.";
impl Site {
    pub fn new(url: &str) -> Self {
        Self {
            process: None,
            url: url.into(),
            title: String::new(),
            back: false,
            next: false,
            busy: true,
        }
    }
    #[cfg(target_os = "linux")]
    pub fn running(&mut self) -> bool {
        self.process
            .as_mut()
            .is_some_and(|p| matches!(p.child.try_wait(), Ok(None)))
    }
    pub fn send(&self, op: &str) {
        if let Some(p) = &self.process {
            let _ = p.tx.send(json!({"cmd":op}));
        }
    }
    pub fn navigate(&mut self, url: &str) {
        self.title.clear();
        self.busy = true;
        self.url = url.into();
        if let Some(p) = &self.process {
            let _ = p.tx.send(json!({"visit":url}));
        }
    }
    pub fn position(
        &mut self,
        w: &Window,
        top: f32,
        visible: bool,
        zoom: u16,
        private: bool,
    ) -> Result<(), String> {
        if self.process.is_none() {
            if !visible {
                return Ok(());
            }
            let id = match HasWindowHandle::window_handle(w)
                .map_err(|e| e.to_string())?
                .as_raw()
            {
                RawWindowHandle::Win32(h) => h.hwnd.get() as usize,
                RawWindowHandle::Xlib(h) => h.window as usize,
                RawWindowHandle::Xcb(h) => h.window.get() as usize,
                _ => return Err(NEED.into()),
            };
            let program = std::env::current_exe()
                .map_err(|e| e.to_string())?
                .with_file_name(format!("waypoint-web{}", std::env::consts::EXE_SUFFIX));
            let mut cmd = Command::new(program);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let folder = crate::profile::root()?.join("WebView2");
                cmd.creation_flags(0x08000000)
                    .env("WEBVIEW2_USER_DATA_FOLDER", folder);
            }
            #[cfg(target_os = "linux")]
            {
                cmd.env("GDK_BACKEND", "x11").env("GDK_SCALE", "1");
                // WebKit uses the XDG directories for the default persistent context.
                if !private {
                    let base = crate::profile::root()?.join("WebKit");
                    cmd.env("XDG_DATA_HOME", base.join("data"))
                        .env("XDG_CACHE_HOME", base.join("cache"));
                }
            }
            let mut child = cmd
                .arg(id.to_string())
                .arg(if private { "private" } else { "normal" })
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| format!("{NEED} {e}"))?;
            let mut input = child.stdin.take().ok_or(NEED)?;
            let output = child.stdout.take().ok_or(NEED)?;
            let (tx, requests) = mpsc::channel::<Value>();
            let (events, rx) = mpsc::sync_channel(32);
            thread::spawn(move || {
                for msg in requests {
                    if writeln!(input, "{msg}").is_err() {
                        break;
                    }
                }
            });
            thread::spawn(move || {
                for line in BufReader::new(output).lines().map_while(Result::ok) {
                    if let Ok(msg) = serde_json::from_str(&line)
                        && events.send(msg).is_err()
                    {
                        break;
                    }
                }
            });
            let _ = tx.send(json!({"visit":&self.url}));
            self.process = Some(Process {
                child,
                tx,
                rx,
                bounds: Value::Null,
            });
        }
        if let Some(p) = self.process.as_mut() {
            let factor = w.scale_factor();
            let s = w.viewport_size();
            let rect = [
                (top * factor).round() as u32,
                (f32::from(s.width) * factor).round() as u32,
                ((f32::from(s.height) - top) * factor).round() as u32,
            ];
            let z = zoom as f32 / 100. * if cfg!(windows) { 1. } else { factor };
            let bounds = json!({"show":visible,"rect":rect,"zoom":z});
            if p.bounds != bounds {
                p.tx.send(bounds.clone()).map_err(|_| NEED)?;
                p.bounds = bounds
            }
        }
        Ok(())
    }
    pub fn poll(&mut self) -> Result<bool, String> {
        let Some(p) = self.process.as_mut() else {
            return Ok(false);
        };
        if p.child.try_wait().map_err(|e| e.to_string())?.is_some() {
            return Err(NEED.into());
        }
        let mut changed = false;
        while let Ok(m) = p.rx.try_recv() {
            if let Some(url) = m["url"].as_str().and_then(valid) {
                self.url = url.into();
                self.title = m["title"].as_str().unwrap_or_default().to_owned();
                self.back = m["back"] == true;
                self.next = m["next"] == true;
                self.busy = m["busy"] == true;
                changed = true
            }
        }
        Ok(changed)
    }
}
impl Drop for Site {
    fn drop(&mut self) {
        if let Some(Process { mut child, tx, .. }) = self.process.take() {
            let _ = tx.send(json!({"show":false,"rect":[1,1,1]}));
            drop(tx);
            thread::spawn(move || {
                for _ in 0..40 {
                    if matches!(child.try_wait(), Ok(Some(_))) {
                        return;
                    }
                    thread::sleep(std::time::Duration::from_millis(50));
                }
                let _ = child.kill();
                let _ = child.wait();
            });
        }
    }
}
#[test]
fn exact_hosts_only() {
    for host in [
        "www.youtube.com",
        "youtu.be",
        "m.facebook.com",
        "instagram.com",
        "M.Instagram.Com.",
    ] {
        assert!(supported(&format!("https://{host}/")))
    }
    for url in [
        "https://fakeyoutube.com/",
        "https://youtube.com.fake/",
        "https://example.com/#instagram.com",
        "file:///facebook.com",
        "https://evil.com@youtube.com/",
    ] {
        assert!(!supported(url))
    }
}
