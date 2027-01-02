use browser_shell::{
    nav::*,
    net::{Client, Source, asset_allowed},
    page::Page,
};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::Duration,
};
use url::Url;
fn u(s: &str) -> Url {
    Url::parse(s).unwrap()
}
fn next(t: &mut Tab, s: &str) {
    let a = t.visit(u(s)).unwrap();
    t.commit(&a, a.url.clone(), s.into()).unwrap();
}
fn pair() -> Tab {
    let mut t = Tab::new(1);
    next(&mut t, "https://example.org/a");
    next(&mut t, "https://example.org/b");
    t
}
fn go(t: &mut Tab, n: isize) {
    let p = t.go(n).unwrap();
    t.commit(&p, p.url.clone(), "back".into()).unwrap();
}
#[test]
fn default_https() {
    assert_eq!(
        address("  rust-lang.org/a b ").unwrap().as_str(),
        "https://rust-lang.org/a%20b"
    );
}
#[test]
fn local_ports() {
    assert_eq!(
        address("localhost:9000/foo").unwrap().as_str(),
        "http://localhost:9000/foo"
    );
    assert_eq!(address("[::1]:8080").unwrap().scheme(), "http");
}
#[test]
fn search_encoding() {
    let a = address("rust & CSS").unwrap();
    assert_eq!(a.query_pairs().next().unwrap().1, "rust & CSS");
}
#[test]
fn domain_unicode() {
    assert_eq!(
        address("bücher.de").unwrap().host_str(),
        Some("xn--bcher-kva.de")
    );
}
#[test]
fn control_and_invalid_urls() {
    for s in [
        "",
        "https://",
        "javascript:alert(1)",
        "file:///a",
        "mailto:me@example.com",
        "data:text/html,x",
        "https://me:pass@host.test",
        "http://[xyz]",
        "a\nb",
    ] {
        assert!(address(s).is_err(), "{s}")
    }
}
#[test]
fn internal_address_scope() {
    for s in [
        "waypoint://private/",
        "waypoint://start/config",
        "waypoint://start:44/",
    ] {
        assert!(address(s).is_err());
    }
    assert!(resolve_link(&u("https://a.test"), HOME).is_err());
}
#[test]
fn relative_links() {
    let base = u("https://a.test/folder/inner/a?p=1");
    assert_eq!(
        resolve_link(&base, "../b#hi").unwrap().as_str(),
        "https://a.test/folder/b#hi"
    );
    assert_eq!(
        resolve_link(&base, "//b.test").unwrap().as_str(),
        "https://b.test/"
    );
}
#[test]
fn subresources() {
    let root = u("https://a.test/");
    for blocked in [
        "http://a.test/plain",
        "https://127.0.0.1:4001/",
        "https://[::1]/",
        HOME,
        "file:///tmp/test",
    ] {
        assert!(asset_allowed(&root, &u(blocked)).is_err())
    }
    assert!(asset_allowed(&root, &u("https://b.test/img.png")).is_ok());
}
#[test]
fn empty_history() {
    let mut t = Tab::new(0);
    assert!(t.go(-1).is_none() && t.go(1).is_none() && t.reload().is_none());
}
#[test]
fn forward_back() {
    let mut t = pair();
    go(&mut t, -1);
    assert!(!t.can_back() && t.can_forward());
    go(&mut t, 1);
    assert!(!t.can_forward());
}
#[test]
fn stop_does_not_discard_forward() {
    let mut t = pair();
    go(&mut t, -1);
    let a = t.visit(u("https://b.test")).unwrap();
    t.stop();
    assert!(a.cancelled());
    assert!(t.can_forward());
    assert_eq!(t.index(), Some(0));
}
#[test]
fn branching() {
    let mut t = pair();
    go(&mut t, -1);
    next(&mut t, "https://new.test");
    assert!(!t.can_forward());
    assert_eq!(t.history().len(), 2);
}
#[test]
fn older_response_cannot_win() {
    let mut t = pair();
    let a = t.go(-1).unwrap();
    let b = t.visit(u("https://f.test")).unwrap();
    assert!(a.cancelled());
    assert!(t.commit(&a, a.url.clone(), "old".into()).is_err());
    assert!(t.accepts(&b));
}
#[test]
fn different_tabs_do_not_share_tickets() {
    let mut t = pair();
    let mut other = pair();
    let a = t.reload().unwrap();
    let b = other.reload().unwrap();
    assert!(!t.accepts(&b) && !other.accepts(&a));
}
#[test]
fn single_commit() {
    let mut t = pair();
    let a = t.reload().unwrap();
    t.commit(&a, a.url.clone(), "once".into()).unwrap();
    assert!(!t.accepts(&a));
    assert_eq!(t.history().len(), 2);
}
#[test]
fn reload_preserves_offset() {
    let mut t = pair();
    t.save_scroll([2., 66.]);
    let a = t.reload().unwrap();
    t.commit(&a, a.url.clone(), "updated".into()).unwrap();
    assert_eq!(t.current().unwrap().scroll, [2., 66.]);
}
#[test]
fn history_scroll_independent() {
    let mut t = pair();
    t.save_scroll([0., 63.]);
    go(&mut t, -1);
    t.save_scroll([0., 180.]);
    go(&mut t, 1);
    assert_eq!(t.current().unwrap().scroll, [0., 63.]);
}
#[test]
fn redirect_commit() {
    let mut t = pair();
    let a = t.visit(u("https://start.test/")).unwrap();
    t.commit(&a, u("https://end.test/"), "redirected".into())
        .unwrap();
    assert_eq!(t.history().len(), 3);
    assert_eq!(t.current().unwrap().url.host_str(), Some("end.test"));
}
#[test]
fn fragment_uses_same_document() {
    let mut t = pair();
    let a = t.visit(u("https://example.org/b#go")).unwrap();
    assert!(t.fragment_only(&a));
    let b = t.visit(u("https://example.org/b?a#go")).unwrap();
    assert!(!t.fragment_only(&b));
}
#[test]
fn bound_history() {
    let mut t = Tab::new(3);
    for i in 0..200 {
        next(&mut t, &format!("https://pages.test/{i}"));
    }
    assert_eq!(t.history().len(), HISTORY_LIMIT);
    assert_eq!(t.index(), Some(HISTORY_LIMIT - 1));
    go(&mut t, -127);
    assert!(!t.can_back());
}
#[test]
fn background_open_close() {
    let mut s = Session::default();
    let a = s.new_tab(true).unwrap();
    let b = s.new_tab(false).unwrap();
    assert_eq!(s.active(), Some(a));
    s.select(b);
    s.close(a);
    assert_eq!(s.active(), Some(b));
    s.close(b);
    assert_eq!(s.active(), None);
}
#[test]
fn restore_closed_tabs_with_history() {
    let mut s = Session::default();
    let a = s.new_tab(true).unwrap();
    let tab = s.tab_mut(a).unwrap();
    next(tab, HOME);
    next(tab, "waypoint://start/summit");
    let pending = tab.reload().unwrap();
    s.close(a);
    assert!(pending.cancelled());
    let b = s.reopen().unwrap();
    assert_ne!(a, b);
    let tab = s.tab(b).unwrap();
    assert!(tab.can_back() && !tab.accepts(&pending));
}
#[test]
fn tab_limit() {
    let mut s = Session::default();
    for _ in 0..TAB_LIMIT {
        s.new_tab(true).unwrap();
    }
    assert!(s.new_tab(true).is_err());
}
#[test]
fn built_in_test() {
    browser_shell::checks::run().unwrap();
}
fn make_page(html: &str, size: [u32; 2], scale: f32) -> Page {
    let source = Source {
        media: vec![],
        live: None,
        script_note: None,
        url: u("https://a.test/x/doc"),
        status: 200,
        html: html.into(),
    };
    let mut p = Page::new(source, Client::default(), size, scale).unwrap();
    p.settle(Duration::from_secs(5)).unwrap();
    p
}
#[test]
fn actual_paint() {
    let mut p = make_page("<body style='margin:0;background:#76b53c'>", [240, 160], 1.);
    let b = p.pixels().unwrap();
    assert_eq!(&b[1024..1028], &[118, 181, 60, 255]);
}
#[test]
fn anchor_on_descendant_and_base() {
    let p = make_page(
        "<base href='../dir/'><body style='margin:0'><a href='post' target='_blank'><div style='height:60px'>open</div></a>",
        [260, 180],
        1.,
    );
    let a = p.link_at([80., 15.]).unwrap();
    assert!(a.new_tab);
    assert_eq!(a.href, "https://a.test/dir/post");
}
#[test]
fn blocked_links() {
    let p = make_page(
        "<a href='javascript:alert(1)'>JS</a><a href='file:///tmp'>file</a><a href='#x'>ok</a>",
        [200, 100],
        1.,
    );
    assert_eq!(p.links().len(), 1);
}
#[test]
fn zoom_and_click() {
    let p = make_page(
        "<body style='margin:0'><a href='abc' style='position:absolute;display:block;left:60px;top:25px;width:60px;height:40px'>zoom</a>",
        [400, 240],
        2.,
    );
    assert!(p.link_at([70., 30.]).is_none());
    assert!(p.link_at([165., 64.]).is_some());
}
#[test]
fn scroll_and_click() {
    let mut p = make_page(
        "<body style='margin:0'><div style='height:400px'></div><a href='yes' style='display:block;height:44px'>ok</a><div style='height:300px'></div>",
        [400, 200],
        1.,
    );
    p.scroll(0., 400.);
    assert_eq!(p.link_at([20., 18.]).unwrap().href, "https://a.test/x/yes");
}
#[test]
fn fragment_jump() {
    let mut p = make_page(
        "<body style='margin:0'><div style='height:500px'></div><div id='ab c' style='height:400px'>jump</div>",
        [400, 220],
        1.,
    );
    p.position(u("https://a.test/x/doc#ab%20c"), None);
    p.pixels().unwrap();
    assert!((p.offset()[1] - 500.).abs() < 1.);
}
#[test]
fn resize_and_clamp() {
    let mut p = make_page("<div style='height:620px'></div>", [640, 480], 1.);
    p.scroll(0., 2000.);
    assert!(p.offset()[1] > 100.);
    p.resize([700, 960], 1.).unwrap();
    p.pixels().unwrap();
    assert_eq!(p.offset()[1], 0.);
}
#[test]
fn reject_bad_surface() {
    let mut p = make_page("<p>ok", [150, 100], 1.);
    for (size, z) in [([0, 200], 1.), ([4000, 4000], 1.), ([180, 200], f32::NAN)] {
        assert!(p.resize(size, z).is_err());
    }
    assert_eq!(p.size(), [150, 100]);
}
#[test]
fn embedded_svg() {
    let mut p = make_page(
        "<img style='position:absolute;top:0;left:0;width:40px;height:40px' src='data:image/svg+xml,%3Csvg xmlns=%22http://www.w3.org/2000/svg%22 width=%2240%22 height=%2240%22%3E%3Crect width=%2240%22 height=%2240%22 fill=%22red%22/%3E%3C/svg%3E'>",
        [200, 100],
        1.,
    );
    let b = p.pixels().unwrap();
    let i = 4 * (20 * 200 + 20);
    assert_eq!(&b[i..i + 4], &[255, 0, 0, 255]);
}
fn server() -> Url {
    let srv = TcpListener::bind("127.0.0.1:0").unwrap();
    let host = srv.local_addr().unwrap();
    thread::spawn(move || {
        srv.set_nonblocking(true).unwrap();
        let start = std::time::Instant::now();
        while start.elapsed() < Duration::from_secs(10) {
            let Ok((mut stream, _)) = srv.accept() else {
                thread::sleep(Duration::from_millis(4));
                continue;
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut data = [0; 4096];
            let n = stream.read(&mut data).unwrap_or(0);
            let input = String::from_utf8_lossy(&data[..n]);
            let path = input.split_whitespace().nth(1).unwrap_or_default();
            let (status, extra, body) = match path {
                "/r" => ("302 Found", "Location: /doc\r\n", ""),
                "/loop" => ("301 Moved Permanently", "Location: /loop\r\n", ""),
                "/bad" => ("302 Found", "Location: file:///abc\r\n", ""),
                "/doc" => (
                    "200 OK",
                    "Content-Type: text/html; charset=utf-8\r\n",
                    "<!doctype html><title>Bundle</title><link rel=stylesheet href='/style'><body><a href='/two'>Second</a>",
                ),
                "/style" => (
                    "200 OK",
                    "Content-Type: text/css\r\n",
                    "html,body{background:#ff0077;}",
                ),
                "/text" => (
                    "200 OK",
                    "Content-Type: text/plain\r\n",
                    "<a href='next'>example</a>",
                ),
                "/binary" => (
                    "200 OK",
                    "Content-Type: application/octet-stream\r\n",
                    "bytes",
                ),
                "/none" => ("204 No Content", "", ""),
                _ => (
                    "404 Not Found",
                    "Content-Type: text/html\r\n",
                    "<title>Missing</title>",
                ),
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    u(&format!("http://{host}/"))
}
fn local(path: &str) -> browser_shell::Result<Source> {
    Client::default().source(&server().join(path).unwrap(), || false)
}
#[test]
fn redirect_preserves_hash() {
    let s = local("r#ok").unwrap();
    assert_eq!(s.url.path(), "/doc");
    assert_eq!(s.url.fragment(), Some("ok"));
}
#[test]
fn redirect_loop() {
    assert!(local("loop").unwrap_err().contains("loop"));
}
#[test]
fn redirect_scheme() {
    assert!(local("bad").unwrap_err().contains("Only HTTP"));
}
#[test]
fn no_content() {
    assert!(local("none").unwrap_err().contains("204"));
}
#[test]
fn http_error_page() {
    assert_eq!(local("unknown").unwrap().status, 404);
}
#[test]
fn text_escaped() {
    assert!(local("text").unwrap().html.contains("&lt;a href="));
}
#[test]
fn binary_not_executed() {
    assert!(local("binary").unwrap_err().contains("Unsupported"));
}
#[test]
fn stylesheet_and_relative_link() {
    let source = local("doc").unwrap();
    let link = source.url.join("two").unwrap();
    let mut p = Page::new(source, Client::default(), [260, 180], 1.).unwrap();
    p.settle(Duration::from_secs(6)).unwrap();
    assert_eq!(p.stats.failed(), 0);
    assert_eq!(p.links()[0].href, link.as_str());
    let bytes = p.pixels().unwrap();
    assert_eq!(
        &bytes[4 * 260 * 100..4 * 260 * 100 + 4],
        &[255, 0, 119, 255]
    );
}
#[test]
fn cancelled_before_fetch() {
    assert_eq!(
        Client::default()
            .source(&u("https://a.test/"), || true)
            .unwrap_err(),
        "Stopped"
    );
}
#[test]
fn extra_authority_slashes() {
    for target in [
        "///example.org/three",
        "////example.org/three",
        r"\\example.org\three",
    ] {
        assert_eq!(
            resolve_link(&u("https://origin.example/dir"), target)
                .unwrap()
                .as_str(),
            "https://example.org/three"
        );
    }
}
#[test]
fn browser_reference_urls() {
    let refs: serde_json::Value =
        serde_json::from_str(include_str!("../verification/before-links.json")).unwrap();
    let page = make_page(include_str!("../examples/links.html"), [1120, 710], 1.);
    let actual = page.links().into_iter().map(|l| l.href).collect::<Vec<_>>();
    for engine in ["chromium", "firefox", "webkit"] {
        assert_eq!(
            serde_json::json!(actual),
            refs["results"][engine],
            "{engine}"
        );
    }
}
