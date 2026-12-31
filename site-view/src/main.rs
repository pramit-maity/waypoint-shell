//! One native view per compatibility tab. No web-to-host script bridge.
//! The control stream is private to the parent browser, never a network listener.
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    sync::mpsc,
    thread,
};
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod win;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn web(s: &str) -> bool {
    s.len() <= 16384
        && url::Url::parse(s).is_ok_and(|u| {
            matches!(u.scheme(), "https" | "http")
                && u.has_host()
                && u.username().is_empty()
                && u.password().is_none()
        })
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let parent = args.next().ok_or("missing parent")?.parse::<usize>()?;
    if parent == 0 {
        return Err("invalid window".into());
    }
    let private = args.next().as_deref() == Some("private");
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(|l| l.ok()) {
            if let Ok(v) = serde_json::from_str::<Value>(&line)
                && tx.send(v).is_err()
            {
                break;
            }
        }
    });
    #[cfg(windows)]
    win::run(parent, private, rx)?;
    #[cfg(target_os = "linux")]
    linux::run(parent, private, rx)?;
    Ok(())
}
fn emit(
    last: &mut Value,
    url: &str,
    title: &str,
    back: bool,
    next: bool,
    busy: bool,
) -> Result<()> {
    if !web(url) {
        return Ok(());
    }
    let msg = json!({"url":url,"title":title.chars().filter(|c| !c.is_control()).take(250).collect::<String>(),"back":back,"next":next,"busy":busy});
    if msg != *last {
        writeln!(io::stdout().lock(), "{msg}")?;
        *last = msg;
    }
    Ok(())
}
#[test]
fn navigation_scope() {
    assert!(web("https://www.youtube.com/"));
    for x in [
        "data:,example",
        "file:///etc/passwd",
        "javascript:void(0)",
        "https://a:b@example.com/",
        "waypoint://start/",
    ] {
        assert!(!web(x))
    }
}
