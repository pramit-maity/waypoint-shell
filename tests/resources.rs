//! Offline transport regressions. These fixtures exercise the actual worker queue and
//! delivery callbacks, including failed callbacks that must never count as successes.
use blitz_traits::net::{AbortController, Bytes, NetHandler, NetProvider, Request};
use browser_shell::net::{Client, ResourceReport, Resources, Stats};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};
use url::Url;
type Delivery = Result<usize, String>;
struct Collect(mpsc::Sender<Delivery>);
impl NetHandler for Collect {
    fn bytes(self: Box<Self>, _: String, bytes: Bytes) {
        self.0.send(Ok(bytes.len())).unwrap();
    }
    fn error(self: Box<Self>, _: String, message: String) {
        self.0.send(Err(message)).unwrap();
    }
}

fn fetch(page: Url, req: Request) -> (Delivery, ResourceReport) {
    let stats = Arc::new(Stats::default());
    let resources = Resources {
        page,
        client: Client::default(),
        stats: stats.clone(),
    };
    let (tx, rx) = mpsc::channel();
    resources.fetch(1, req, Box::new(Collect(tx)));
    let result = rx.recv_timeout(Duration::from_secs(10)).unwrap();
    let start = Instant::now();
    while stats.pending() != 0 {
        assert!(start.elapsed() < Duration::from_secs(3));
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(stats.done(), 1);
    assert_eq!(stats.failed(), usize::from(result.is_err()));
    let reports = stats.reports();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].error.as_ref(), result.as_ref().err());
    assert!(rx.try_recv().is_err());
    (result, reports[0].clone())
}

struct Reply {
    status: u16,
    headers: &'static str,
    bytes: Vec<u8>,
}
fn reply(status: u16, headers: &'static str, bytes: Vec<u8>) -> Reply {
    Reply {
        status,
        headers,
        bytes,
    }
}
fn server(sequence: Vec<Reply>, accept_css: bool) -> (Delivery, ResourceReport) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!(
        "http://{}/file?auth=hidden#fragment",
        listener.local_addr().unwrap()
    ))
    .unwrap();
    listener.set_nonblocking(true).unwrap();
    let run = thread::spawn(move || {
        for reply in sequence {
            let start = Instant::now();
            let mut stream = loop {
                if let Ok((s, _)) = listener.accept() {
                    break s;
                }
                assert!(start.elapsed() < Duration::from_secs(8), "missing request");
                thread::sleep(Duration::from_millis(3));
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut request = String::new();
            let mut reader = BufReader::new(&stream);
            while !request.ends_with("\r\n\r\n") {
                assert_ne!(reader.read_line(&mut request).unwrap(), 0);
            }
            assert!(request.starts_with("GET /file?auth=hidden HTTP/"));
            if accept_css {
                assert!(
                    request
                        .to_ascii_lowercase()
                        .contains("accept: text/css,*/*;q=0.1\r\n")
                );
            }
            write!(
                stream,
                "HTTP/1.1 {} Test\r\n{}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                reply.status,
                reply.headers,
                reply.bytes.len()
            )
            .unwrap();
            // Limit rejection can close the connection before the last byte.
            let _ = stream.write_all(&reply.bytes);
        }
    });
    let mut req = Request::get(url.clone());
    if accept_css {
        req.headers
            .insert("accept", "text/css,*/*;q=0.1".parse().unwrap());
    }
    let out = fetch(url, req);
    run.join().unwrap();
    assert!(!out.1.url.contains("hidden"));
    assert!(!out.1.final_url.contains('#'));
    out
}

// A synthetic header and padding isolate transport from actual font parsing.
// The separate live check uses the full font served by IANA.
fn sfnt(size: usize) -> Vec<u8> {
    let mut data = vec![0; size];
    data[..4].copy_from_slice(b"\0\x01\0\0");
    data
}
#[test]
fn large_sfnt_delivered_intact() {
    let size = 9_600_000;
    let (r, log) = server(
        vec![reply(200, "Content-Type: FONT/TTF; v=1", sfnt(size))],
        false,
    );
    assert_eq!(r, Ok(size));
    assert_eq!(log.media, "font/ttf");
    assert_eq!(log.bytes, size);
}
#[test]
fn inflated_font_cap_is_still_bounded() {
    let (r, log) = server(
        vec![reply(
            200,
            "Content-Type: font/ttf",
            sfnt(12 * 1024 * 1024 + 1),
        )],
        false,
    );
    assert!(r.is_err());
    assert!(log.retries.is_empty());
}
#[test]
fn mislabeled_large_blob_rejected() {
    let (r, _) = server(
        vec![reply(
            200,
            "Content-Type: font/ttf",
            vec![b'x'; 6 * 1024 * 1024 + 1],
        )],
        false,
    );
    assert!(r.unwrap_err().contains("signature"));
}
#[test]
fn general_cap_still_applies() {
    let (r, log) = server(
        vec![reply(
            200,
            "Content-Type: application/octet-stream",
            sfnt(6 * 1024 * 1024 + 1),
        )],
        false,
    );
    assert!(r.is_err());
    assert!(log.retries.is_empty());
}
#[test]
fn css_negotiation_and_retry_deliver_once() {
    let (r, log) = server(
        vec![
            reply(503, "Connection: close", vec![]),
            reply(502, "Connection: close", vec![]),
            reply(200, "Content-Type: text/css", b"p{color:red}".to_vec()),
        ],
        true,
    );
    assert_eq!(r, Ok(12));
    assert_eq!(log.status, Some(200));
    assert_eq!(log.retries, ["HTTP 503", "HTTP 502"]);
}
#[test]
fn retries_stop_after_three_attempts() {
    let (r, log) = server(
        (0..3)
            .map(|_| reply(504, "Content-Type: text/plain", vec![]))
            .collect(),
        false,
    );
    assert_eq!(r.unwrap_err(), "HTTP 504");
    assert_eq!(log.retries.len(), 2);
}
#[test]
fn permanent_or_deferred_error_stays_visible() {
    for (status, header) in [
        (404, "Content-Type: text/html"),
        (429, "Retry-After: 10"),
        (503, "Retry-After: 90"),
    ] {
        let (r, log) = server(vec![reply(status, header, vec![])], false);
        assert_eq!(r.unwrap_err(), format!("HTTP {status}"));
        assert!(log.retries.is_empty());
    }
}
#[test]
fn abort_is_never_reported_as_success() {
    let ctrl = AbortController::default();
    let page = Url::parse("https://example.org/").unwrap();
    let req = Request::get(page.clone()).signal(ctrl.signal.clone());
    ctrl.abort();
    let (r, log) = fetch(page, req);
    assert_eq!(r.unwrap_err(), "Stopped");
    assert!(log.retries.is_empty());
}
#[test]
fn blocked_resource_is_counted_without_request() {
    let page = Url::parse("https://example.org/").unwrap();
    let req = Request::get(Url::parse("http://example.org/test.png").unwrap());
    let (r, log) = fetch(page, req);
    assert!(r.is_err());
    assert_eq!(log.status, None);
}
#[test]
fn inline_url_payload_is_omitted() {
    let page = Url::parse("https://example.org/").unwrap();
    let req = Request::get(Url::parse("data:text/plain,private").unwrap());
    let (r, log) = fetch(page, req);
    assert_eq!(r, Ok(7));
    assert_eq!(log.url, "data:");
    assert_eq!(log.final_url, "data:");
}

#[test]
fn two_temporary_image_failures_recover_and_paint() {
    use browser_shell::{net::Source, page::Page};
    use image::ImageEncoder;
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = Url::parse(&format!("http://{}/", server.local_addr().unwrap())).unwrap();
    server.set_nonblocking(true).unwrap();
    let run = thread::spawn(move || {
        let start = Instant::now();
        let mut hits = [0, 0];
        while hits.iter().sum::<u32>() < 4 {
            let Ok((mut socket, _)) = server.accept() else {
                assert!(start.elapsed() < Duration::from_secs(10));
                thread::sleep(Duration::from_millis(5));
                continue;
            };
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut request = String::new();
            let mut reader = BufReader::new(&socket);
            while !request.ends_with("\r\n\r\n") {
                assert_ne!(reader.read_line(&mut request).unwrap(), 0);
            }
            let index = match request.split_whitespace().nth(1).unwrap() {
                "/red.png" => 0,
                "/blue.png" => 1,
                other => panic!("unexpected image {other}"),
            };
            hits[index] += 1;
            if hits[index] == 1 {
                let status = [503, 504][index];
                write!(
                    socket,
                    "HTTP/1.1 {status} Temporary\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                )
                .unwrap();
            } else {
                let rgba = [[255, 0, 0, 255], [0, 0, 255, 255]][index];
                let mut data = Vec::new();
                image::codecs::png::PngEncoder::new(&mut data)
                    .write_image(&rgba, 1, 1, image::ExtendedColorType::Rgba8)
                    .unwrap();
                write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",data.len()).unwrap();
                socket.write_all(&data).unwrap();
            }
        }
        assert_eq!(hits, [2, 2]);
    });
    let source=Source{media:vec![],live:None,script_note:None,url,status:200,html:"<!doctype html><style>img{position:absolute;top:4px;width:40px;height:40px}</style><img style='left:4px' src='/red.png'><img style='left:64px' src='/blue.png'>".into()};
    let mut page = Page::new(source, Client::default(), [160, 100], 1.).unwrap();
    page.settle(Duration::from_secs(12)).unwrap();
    run.join().unwrap();
    assert_eq!(page.stats.done(), 2);
    assert_eq!(page.stats.failed(), 0);
    let reports = page.stats.reports();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].retries, ["HTTP 504"]);
    assert_eq!(reports[1].retries, ["HTTP 503"]);
    let pixels = page.pixels().unwrap();
    let pixel = |x: usize| &pixels[4 * (160 * 20 + x)..4 * (160 * 20 + x) + 4];
    assert_eq!(pixel(20), [255, 0, 0, 255]);
    assert_eq!(pixel(80), [0, 0, 255, 255]);
}

#[test]
fn recorded_browser_history_still_matches() {
    let refs: serde_json::Value =
        serde_json::from_str(include_str!("../verification/history.json")).unwrap();
    assert_eq!(refs["steps"].as_array().unwrap().len(), 14);
    let actual = history_trace::run_trace();
    for browser in ["chromium", "webkit"] {
        assert_eq!(serde_json::json!(actual), refs[browser]);
    }
}
#[path = "../examples/support/history.rs"]
mod history_trace;
