# Integrating Component 9

The controller in [nav.rs](src/nav.rs) has no dependency on a window, network or document object. Waypoint ships with its own preview renderer so the shell works independently. It is a test host for future integration with the earlier Rust modules.

## Navigation contract

1. Create a `Session`. Call `new_tab(true)` and keep the returned tab ID. Select by ID, since tab positions change when another tab closes.
2. Use `address` for user input. Use `resolve_link` for page links. It resolves relative references against the page base and rejects unsupported schemes. Page text never becomes a search query through this path.
3. Before leaving, call `save_scroll([x, y])` with offsets in CSS pixels. Issue `visit(url)`, `go(-1)`, `go(1)` or `reload()`. Each returns a ticket. An empty traversal produces no ticket.
4. If `fragment_only(&ticket)` is true, reuse the current page. Otherwise fetch the main document asynchronously. Give a loader the URL and cancellation status. Keep the final address after redirects, the HTTP status and the decoded content.
5. On the window thread, look up the tab again and check `accepts(&ticket)`. Ignore replies for closed tabs and older requests. Only commit a successful candidate. A failed request calls `stop()` and leaves the existing history intact. The preview can display an HTTP error document supplied by the server.
6. For traversal or reload, restore the saved offsets. For a new fragment, move to the element with the matching ID. Scroll changes are stored on the active entry. The host can defer restoration until the new document has layout.
7. Stop requests by calling `stop()`. Cancellation prevents applying a late reply. A blocking socket read may continue until it returns or times out.

```rust
use browser_shell::nav::{address, Session, HOME};

fn navigate() -> Result<(), String> {
    let mut session = Session::default();
    let id = session.new_tab(true)?;
    let tab = session.tab_mut(id).unwrap();
    let first = tab.visit(address(HOME)?)?;
    tab.commit(&first, first.url.clone(), "Start".into())?;
    tab.save_scroll([0., 75.]);
    let second = tab.visit(address("waypoint://start/summit")?)?;
    tab.commit(&second, second.url.clone(), "Lookout".into())?;
    let back = tab.go(-1).unwrap();
    tab.commit(&back, back.url.clone(), "Start".into())?;
    assert_eq!(tab.current().unwrap().scroll, [0., 75.]);
    Ok(())
}
```

## Replacement points

| Area | Current implementation | Integration point |
| --- | --- | --- |
| Main request | [Client](src/net.rs) via ureq | Supply a decoded `Source` from Component 1. Preserve the ticket and final URL. |
| Assets | A bounded `NetProvider` for styles and images | Route requests through the shared browser loader and image decoder. The desktop controls never need the underlying socket. |
| Document | [Page](src/page.rs) with Blitz, Stylo and Parley | Replace with a bridge to the HTML, CSS, font and layout modules. Provide title, absolute URL, scroll bounds, offsets and hit testing. |
| Pixels | Vello CPU draws an RGBA buffer. egui displays a texture. | Use the painter and compositor to return premultiplied RGBA8. Keep CSS pixels distinct from the scaled texture. A future shared GPU texture path will need another adapter. |
| Input | [Desktop](src/desktop.rs) handles tab and address controls | Feed page input to the compositor. Later DOM event dispatch must be able to cancel a link's default navigation. |
| Persistence | Memory only | Component 12 can save session entries. Never serialize live tickets or callback handles. |

## Boundaries

The viewer uses a 5 MiB main response limit, 6 MiB per ordinary subresource, 12 MiB for supported network SFNT fonts, 96 automatic resource requests and 36 MiB of aggregate accepted asset bytes after HTTP decompression per page. It also limits raster dimensions, DOM depth and the preview surface. The Chrome-like concept of a browser renderer process is absent. These guardrails do not give process isolation or limit all possible work performed by CSS, fonts or SVG.

The client uses HTTP/1.1 GET, a Rustls transport and the pre-release RustCrypto provider. The default trust roots are WebPKI. A configured absolute `SSL_CERT_FILE` containing readable PEM certificates selects that trust bundle. The app does not disable certificate checks. Proxy selection follows ureq's environment settings. A public page's asset request cannot directly name a loopback literal or a private IPv4 address. This is a limited address check, without DNS-based network isolation. The preview blocks userinfo URLs, HTTPS downgrades and HTTP subresources on HTTPS pages. Top-level file, data and JavaScript URLs are disabled.

The built-in pages are compiled from [demo.rs](src/demo.rs), including the original SVG landscapes. `--snapshot` waits up to 75 seconds for resources after loading a document. The desktop paints progressively. The snapshot excludes the window controls. The status counter records transport and policy failures. It cannot detect every unsupported CSS property, failed decode or missing script-driven element.


## Resource delivery in 0.1.1

Each accepted request has at most two additional GET attempts across its redirects. Timeout, broken pipe, connection reset, unexpected end of stream, connection abort, connection failure, or HTTP 408, 502, 503 and 504 may trigger another attempt. A Retry-After header stops automatic HTTP retries. Cancellation is checked between attempts and during the 150 ms and 450 ms waits. Certificate failures, policy blocks, limits, 404 and 429 responses do not trigger retries. A single request uses a 10 second connection timeout and a 32 second global timeout. The CLI's separate page deadline can end the run before retries finish.

A font above 6 MiB must have a supported media type and SFNT signature. This is a bounded admission check. The renderer still parses the actual font. No URL or domain receives a special allowance. Byte and image pixel reservations happen together. One rejected reservation leaves both budgets unchanged.

The report keeps one outcome per logical resource, including retry reasons. The pending count drops after the handler returns. Rejections, cancellations and interrupted handlers count as failures. The renderer handles decoding separately, so transport success alone does not prove that a pixel was painted. The additional examples check representative text and images directly.
