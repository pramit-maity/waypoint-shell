//! One document, one broker, one restricted JavaScript renderer. The host alone
//! owns navigation and accepts only bounded DOM snapshots from the broker.
use crate::Result;
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};
use url::Url;

type Update = (
    Option<String>,
    Vec<String>,
    usize,
    (Option<String>, Vec<String>),
);
impl std::fmt::Debug for Live {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Live")
            .field("restricted", &self.restricted)
            .field("errors", &self.errors)
            .finish_non_exhaustive()
    }
}
pub struct Live {
    input: mpsc::SyncSender<Option<String>>,
    output: mpsc::Receiver<Result<Update>>,
    process: Arc<Mutex<std::process::Child>>,
    busy: Option<Instant>,
    next: Option<Instant>,
    ticks: usize,
    pub errors: usize,
    pub restricted: bool,
    pub(crate) media_policy: Vec<String>,
    pub(crate) changes: (Option<String>, Vec<String>),
}
impl Drop for Live {
    fn drop(&mut self) {
        if let Ok(mut p) = self.process.lock() {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}
fn send(w: &mut impl Write, value: &impl serde::Serialize) -> Result<()> {
    let data = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    if data.len() > 40 << 20 {
        return Err("Script input limit".into());
    }
    w.write_all(&(data.len() as u32).to_le_bytes())
        .and_then(|_| w.write_all(&data))
        .and_then(|_| w.flush())
        .map_err(|e| e.to_string())
}
fn read(r: &mut impl Read) -> Result<Update> {
    let mut size = [0; 4];
    r.read_exact(&mut size)
        .map_err(|_| "Script worker closed")?;
    let n = u32::from_le_bytes(size) as usize;
    if n > 40 << 20 {
        return Err("Script output limit".into());
    }
    let mut data = vec![0; n];
    r.read_exact(&mut data).map_err(|e| e.to_string())?;
    let out: Update = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
    if out.0.as_ref().is_some_and(|s| s.len() > 5 << 20) {
        return Err("Document limit".into());
    }
    let (url, writes) = &out.3;
    if url.as_ref().is_some_and(|s| s.len() > 8192)
        || writes.len() > 32
        || writes.iter().any(|s| s.len() > 4096)
    {
        return Err("Document action limit".into());
    }
    Ok(out)
}
impl Live {
    pub fn start(
        url: &Url,
        html: &str,
        scripts: Vec<(String, String)>,
        cancel: impl Fn() -> bool,
    ) -> Result<(Self, String)> {
        Self::with_policy(url, html, scripts, vec![], String::new(), cancel)
    }
    pub fn with_policy(
        url: &Url,
        html: &str,
        scripts: Vec<(String, String)>,
        policies: Vec<String>,
        visible: String,
        cancel: impl Fn() -> bool,
    ) -> Result<(Self, String)> {
        let exe = std::env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name(if cfg!(windows) {
                "waypoint-runtime.exe"
            } else {
                "waypoint-runtime"
            });
        let mut cmd = Command::new(exe);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd
            .arg("--desktop")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Script worker unavailable • {e}"))?;
        let mut writer = child.stdin.take().unwrap();
        let mut reader = child.stdout.take().unwrap();
        let (input, rx) = mpsc::sync_channel::<Option<String>>(1);
        let (tx, output) = mpsc::sync_channel(1);
        let mut this = Self {
            input,
            output,
            process: Arc::new(Mutex::new(child)),
            busy: None,
            next: None,
            ticks: 0,
            errors: 0,
            changes: Default::default(),
            restricted: !policies.is_empty(),
            media_policy: policies.clone(),
        };
        let init = (
            url.to_string(),
            html.to_string(),
            scripts,
            policies,
            visible,
        );
        std::thread::Builder::new()
            .name("document bridge".into())
            .spawn(move || {
                let mut result = send(&mut writer, &init).and_then(|_| read(&mut reader));
                loop {
                    let stop = result.is_err();
                    if tx.send(result).is_err() || stop {
                        break;
                    }
                    let Ok(event) = rx.recv() else { break };
                    result = send(&mut writer, &event).and_then(|_| read(&mut reader));
                }
            })
            .map_err(|e| e.to_string())?;
        let start = Instant::now();
        loop {
            if cancel() {
                return Err("Stopped".into());
            }
            if start.elapsed() > Duration::from_secs(10) {
                return Err("Script deadline • showing original HTML".into());
            }
            match this.output.recv_timeout(Duration::from_millis(75)) {
                Ok(r) => {
                    let html = this.accept(r?).ok_or("Empty initial snapshot")?;
                    return Ok((this, html));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(_) => return Err("Script worker exited".into()),
            }
        }
    }
    fn accept(&mut self, (html, errors, remaining, changes): Update) -> Option<String> {
        self.changes = changes;
        self.errors += errors.len();
        self.busy = None;
        self.next =
            (remaining > 0 && self.ticks < 80).then(|| Instant::now() + Duration::from_millis(250));
        html
    }
    pub(crate) fn in_flight(&self) -> bool {
        self.busy.is_some()
    }
    pub fn waiting(&self) -> bool {
        self.busy.is_some() || self.next.is_some()
    }
    pub fn trigger(&mut self, event: Option<String>) -> Result<()> {
        if self.busy.is_some() {
            return Ok(());
        }
        self.input
            .try_send(event)
            .map_err(|_| "Script worker stopped")?;
        self.busy = Some(Instant::now());
        self.next = None;
        Ok(())
    }
    pub fn poll(&mut self) -> Result<Option<String>> {
        if self.next.is_some_and(|t| t <= Instant::now()) {
            self.ticks += 1;
            self.trigger(None)?
        }
        if let Some(t) = self.busy {
            if t.elapsed() > Duration::from_secs(10) {
                return Err("Script deadline".into());
            }
            match self.output.try_recv() {
                Ok(r) => return Ok(self.accept(r?)),
                Err(mpsc::TryRecvError::Empty) => (),
                Err(_) => return Err("Script worker stopped".into()),
            }
        }
        Ok(None)
    }
}
