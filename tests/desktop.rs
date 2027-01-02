use browser_shell::{bridge, net::Client};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};
use url::Url;
fn fixture(media: &'static str, body: &'static str) -> Url {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!("http://{}/index", l.local_addr().unwrap())).unwrap();
    thread::spawn(move || {
        let (mut stream, _) = l.accept().unwrap();
        let mut buf = [0; 4096];
        let _ = stream.read(&mut buf);
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: {media}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
    });
    url
}
#[test]
fn two_roots_and_styles() {
    let p = bridge::parse(
        "<title>A &amp; B</title><style>body {background-color:#326549}</style><p>OK",
        900.,
        false,
    )
    .unwrap();
    assert_eq!(p.title, "A & B");
    assert_eq!(p.rules, 1);
    assert_eq!(p.canvas, [50, 101, 73, 255]);
    assert!(p.markup.contains("<p>OK</p>"));
}
#[test]
fn static_svg_header() {
    let data=br#"<?xml version="1.0"?>
    <!-- from a drawing tool -->
    <!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd">
    <svg xmlns="http://www.w3.org/2000/svg" width="20" height="12"><rect fill="blue" width="10" height="8"/></svg>"#;
    let (png, n) = bridge::decode_asset(data.to_vec(), "image/svg+xml").unwrap();
    assert_eq!(n, 240);
    assert!(png.starts_with(b"\x89PNG"));
}
#[test]
fn reject_entity_subset() {
    let data=br#"<!DOCTYPE svg [<!ENTITY a "should be blocked">]><svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><text>&a;</text></svg>"#;
    assert!(bridge::decode_asset(data.to_vec(), "image/svg+xml").is_err());
}
#[test]
fn download_atomic_and_no_clobber() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("data.bin");
    let url = fixture("application/octet-stream", "1234");
    let c = Client::default();
    assert_eq!(c.download(&url, &path).unwrap(), 4);
    assert!(c.download(&url, &path).is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"1234")
}
#[test]
fn page_policy_disables_script() {
    let u = fixture(
        "text/html\r\nContent-Security-Policy: script-src 'none'",
        "<title>Safe</title><script>document.title='Bad'</script>",
    );
    let src = Client::default().source(&u, || false).unwrap();
    assert!(src.live.is_none());
    assert!(src.script_note.unwrap().contains("policy"))
}
#[test]
fn disabled_script_preference() {
    let url = fixture("text/html", "<script>document.title='no'</script>");
    let mut c = Client::default();
    c.javascript = false;
    let src = c.source(&url, || false).unwrap();
    assert!(src.live.is_none());
    assert!(src.script_note.is_none())
}
#[test]
fn sdr_blend() {
    let mut px = [0, 0, 0, 0, 127, 0, 0, 127, 20, 30, 40, 255];
    browser_compositor::present_sdr([3, 1], &mut px, [255; 4]).unwrap();
    assert_eq!(
        &px,
        &[255, 255, 255, 255, 255, 128, 128, 255, 20, 30, 40, 255]
    );
    assert!(browser_compositor::present_sdr([1, 1], &mut px, [255; 4]).is_err())
}
#[test]
fn js_keeps_state_and_dom_changes() {
    let p = std::process::Command::new(env!("CARGO_BIN_EXE_waypoint"))
        .arg("--self-test")
        .status()
        .unwrap();
    assert!(p.success())
}
#[test]
fn page_to_script_to_html() {
    let u = fixture(
        "text/html",
        r#"<title>Wait</title><p id="p">Before</p><script>document.getElementById('p').textContent='After';document.title='Verified';</script>"#,
    );
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_waypoint"))
        .args(["--inspect", u.as_str()])
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let result: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(result["title"], "Verified");
    assert_eq!(result["script_active"], true);
    assert_eq!(result["script_errors"], 0)
}

#[test]
fn same_origin_script_and_language() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", l.local_addr().unwrap());
    let handle = thread::spawn(move || {
        for path in ["/", "/app.js"] {
            let (mut stream, _) = l.accept().unwrap();
            let mut buf = [0; 4096];
            let len = stream.read(&mut buf).unwrap();
            assert!(String::from_utf8_lossy(&buf[..len]).starts_with(&format!("GET {path} HTTP/")));
            let (media, body) = if path == "/" {
                (
                    "text/html",
                    "<title>Before</title><script src='/app.js'></script>",
                )
            } else {
                (
                    "text/javascript",
                    "document.title=navigator.languages.includes(navigator.language)?'Loaded':'Unexpected'",
                )
            };
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: {media}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
    });
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_waypoint"))
        .args(["--inspect", &url])
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let data: serde_json::Value = serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(data["title"], "Loaded");
    assert_eq!(data["script_errors"], 0);
    handle.join().unwrap()
}

fn inspected(url: &Url) -> serde_json::Value {
    let r = std::process::Command::new(env!("CARGO_BIN_EXE_waypoint"))
        .args(["--inspect", url.as_str()])
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    serde_json::from_slice(&r.stdout).unwrap()
}
#[test]
fn nonce_checks_in_worker_and_no_string_eval() {
    let u = fixture(
        "text/html\r\nContent-Security-Policy: default-src 'none'; script-src 'nonce-Permit' 'strict-dynamic' 'unsafe-inline'",
        r#"<title>Start</title><script nonce="Permit">document.title='Ran';try{eval("document.title='Escape'")}catch(e){document.title+=' safely'}</script>
    <script nonce="permit">document.title='Wrong case'</script><script>document.title='Missing nonce'</script>"#,
    );
    let r = inspected(&u);
    assert_eq!(r["title"], "Ran safely");
    assert_eq!(r["script_active"], true);
    assert_eq!(r["script_errors"], 0);
}
#[test]
fn meta_intersects_headers_and_ordinary_text_is_inert() {
    let u = fixture(
        "text/html\r\nContent-Security-Policy: script-src 'nonce-One'",
        r#"<meta http-equiv="Content-Security-Policy" content="script-src 'nonce-Two'"><title>Safe</title><script nonce="One">document.title="Oops"</script>"#,
    );
    assert_eq!(inspected(&u)["title"], "Safe");
    let u = fixture(
        "text/html",
        r#"<p>Content-Security-Policy</p><script>document.title="Normal"</script>"#,
    );
    assert_eq!(inspected(&u)["title"], "Normal");
    let u = fixture(
        "text/html\r\nContent-Security-Policy: default-src 'none'\r\nContent-Security-Policy: script-src 'nonce-One'",
        r#"<title>Safe</title><script nonce="One">document.title="Oops"</script>"#,
    );
    let r = inspected(&u);
    assert_eq!(r["title"], "Safe");
    assert_eq!(r["script_active"], false);
}
#[test]
fn revalidating_assets_send_cache_control() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!("http://{}/rss", l.local_addr().unwrap())).unwrap();
    let h = thread::spawn(move || {
        let (mut stream, _) = l.accept().unwrap();
        let mut buf = [0; 4096];
        let n = stream.read(&mut buf).unwrap();
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nContent-Type: application/rss+xml\r\nConnection: close\r\n\r\n<rss/>").unwrap();
        String::from_utf8_lossy(&buf[..n]).to_lowercase()
    });
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let loader = browser_loader::Loader::with_limits(Default::default())
        .unwrap()
        .with_revalidation(true);
    let res = rt
        .block_on(
            loader.asset(&url, url.clone(), "application/rss+xml", 1024, |p, u| {
                p.origin() == u.origin()
            }),
        )
        .unwrap();
    assert_eq!(res.body, b"<rss/>");
    let headers = h.join().unwrap();
    assert!(headers.contains("cache-control: no-cache"));
    assert!(!headers.contains("cookie:"));
}
fn two_pages(
    first: &'static str,
    header: &'static str,
    second: &'static str,
    media: &'static str,
) -> (serde_json::Value, String) {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let u = Url::parse(&format!("http://{}/start", l.local_addr().unwrap())).unwrap();
    let h = thread::spawn(move || {
        l.set_nonblocking(true).unwrap();
        let timeout = std::time::Instant::now() + std::time::Duration::from_secs(25);
        let mut req = String::new();
        for (headers, body, mime) in [(header, first, "text/html"), ("", second, media)] {
            let mut stream = loop {
                assert!(std::time::Instant::now() < timeout, "navigation timeout");
                if let Ok((s, _)) = l.accept() {
                    break s;
                }
                thread::sleep(std::time::Duration::from_millis(20));
            };
            stream.set_nonblocking(false).unwrap();
            let mut buf = [0; 4096];
            let n = stream.read(&mut buf).unwrap();
            req = String::from_utf8_lossy(&buf[..n]).into_owned();
            write!(stream,"HTTP/1.1 200 OK\r\n{headers}Content-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).unwrap();
        }
        req
    });
    let r = inspected(&u);
    (r, h.join().unwrap())
}
#[test]
fn same_origin_document_navigation_and_cookie_isolation() {
    let (r, second) = two_pages(
        r#"<title>Start</title><script>
                 if (document.cookie === "friendly=visible" && window.location === document.location) {
                    document.cookie="private=wrong; Path=/";
                    document.cookie="theme=night; Path=/";
                    document.cookie="restricted=no; Path=/; HttpOnly";
                    document.cookie="cross=no; Domain=example.org";
                    location.replace("/done?color=blue");
                 }</script>"#,
        "Set-Cookie: private=locked; Path=/; HttpOnly\r\nSet-Cookie: friendly=visible; Path=/\r\n",
        "<title>Arrived</title>",
        "text/html",
    );
    assert_eq!(r["title"], "Arrived", "{r}");
    assert!(second.starts_with("GET /done?color=blue "));
    assert!(second.contains("private=locked") && second.contains("theme=night"));
    assert!(
        !second.contains("private=wrong")
            && !second.contains("restricted=no")
            && !second.contains("cross=no")
    );
}
#[test]
fn allowed_same_origin_external_script_with_csp() {
    let (r, req) = two_pages(
        r#"<title>Wait</title><script src="/bundle.js"></script><script>document.title="Denied"</script>"#,
        "Content-Security-Policy: default-src 'none'; script-src 'self'\r\n",
        "document.title='Started'",
        "text/javascript",
    );
    assert!(req.starts_with("GET /bundle.js "));
    assert_eq!(r["title"], "Started", "{r}");
}
#[test]
fn cross_origin_auto_navigation_is_rejected() {
    let u = fixture(
        "text/html",
        r#"<title>Safe</title><script>
      try{window.location="https://example.org/other";document.title="Unexpected"}catch(e){document.title="Blocked"}
    </script>"#,
    );
    let r = inspected(&u);
    assert_eq!(r["title"], "Blocked");
    assert_eq!(r["url"], u.as_str());
}

#[test]
fn markup_is_discovered_but_csp_can_deny_it() {
    for (mime, n) in [
        ("text/html", 1),
        ("text/html\r\nContent-Security-Policy: media-src 'none'", 0),
        ("text/html\r\nContent-Security-Policy: media-src 'self'", 1),
        (
            "text/html\r\nContent-Security-Policy: media-src 'self'\r\nContent-Security-Policy: default-src 'none'",
            0,
        ),
    ] {
        let u = fixture(
            mime,
            "<video controls><source src='/clip.mp4' type='video/mp4'></video>",
        );
        let s = Client::default().source(&u, || false).unwrap();
        assert_eq!(s.media.len(), n, "{mime}");
    }
}
#[test]
fn script_created_video_reaches_browser() {
    let u = fixture(
        "text/html",
        r#"<body><script>let v=document.createElement('video'); if(v.canPlayType('video/mp4')){v.controls=true;v.src='/video.mp4'; document.body.appendChild(v);}</script>"#,
    );
    let r = inspected(&u);
    assert_eq!(r["script_errors"], 0);
    assert_eq!(r["media_candidates"], 1);
}
#[test]
fn native_media_worker_decodes_picture_and_sound() {
    use std::process::{Command, Stdio};
    let input = include_bytes!("media/clock.mp4");
    for start in [0u32, 1000] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_waypoint-media"))
            .arg("--decode-v1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut pipe = child.stdin.take().unwrap();
        pipe.write_all(&start.to_le_bytes()).unwrap();
        pipe.write_all(input).unwrap();
        drop(pipe);
        let mut data = child.stdout.take().unwrap();
        let read = |r: &mut std::process::ChildStdout| rustium_media::word(r).unwrap();
        assert_eq!(read(&mut data), rustium_media::MAGIC);
        assert!((1950..2100).contains(&read(&mut data)));
        assert_eq!(read(&mut data), 44100);
        let samples = read(&mut data) as usize;
        assert!((170000..190000).contains(&samples));
        assert_eq!(read(&mut data), 1);
        let mut audio = vec![0; samples * 2];
        data.read_exact(&mut audio).unwrap();
        assert!(audio.iter().any(|&s| s != 0));
        let mut times = vec![];
        let mut frames = vec![];
        loop {
            let t = read(&mut data);
            if t == u32::MAX {
                break;
            }
            assert_eq!((read(&mut data), read(&mut data)), (160, 90));
            let mut data_frame = vec![0; 160 * 90 * 4];
            data.read_exact(&mut data_frame).unwrap();
            times.push(t);
            frames.push(data_frame)
        }
        assert!(child.wait().unwrap().success());
        assert_eq!(times[0], start);
        assert_eq!(frames.len(), if start == 0 { 24 } else { 12 });
        assert!(times.windows(2).all(|ts| ts[0] < ts[1]));
        assert!(frames.windows(2).all(|fs| fs[0] != fs[1]));
    }
}
#[test]
fn no_navigation_fetch_before_play() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!(
        "http://{}/clock.mp4?token=redacted",
        l.local_addr().unwrap()
    ))
    .unwrap();
    let c = Client::default();
    let s = c.source(&url, || false).unwrap();
    assert_eq!(s.media.len(), 1);
    l.set_nonblocking(true).unwrap();
    assert!(l.accept().is_err());
    l.set_nonblocking(false).unwrap();
    let fixture = thread::spawn(move || {
        let (mut stream, _) = l.accept().unwrap();
        let mut req = [0; 4096];
        let n = stream.read(&mut req).unwrap();
        let header = String::from_utf8_lossy(&req[..n]).to_lowercase();
        assert!(!header.contains("\ncookie:"));
        assert!(header.contains("video/mp4"));
        let bytes = include_bytes!("media/clock.mp4");
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: video/mp4\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",bytes.len()).unwrap();
        stream.write_all(bytes).unwrap()
    });
    let raw = c.media_bytes(&url, &s.media[0]).unwrap();
    assert_eq!(raw, include_bytes!("media/clock.mp4"));
    fixture.join().unwrap();
}
