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
