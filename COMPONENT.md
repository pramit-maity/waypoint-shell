# Waypoint Shell 0.6.0 · Component 09

The [current desktop guide](README.md) covers the GPUI browser, native view helper, site compatibility, wallpaper options and builds. [Download the integrated app](https://github.com/pramit-maity/waypoint-shell/releases/tag/0.6.0) with the three matching helpers.

## Earlier navigation prototype

The following historical notes describe the original standalone demonstration. Its paths, screenshots and commands are retained for reference.

### Waypoint 0.1.1

A standalone Rust navigation controller and desktop shell. Use the address bar to load a public page, or try the illustrated field notes offline. Each tab keeps its own history, scroll positions and zoom.

![Waypoint showing the local start page](examples/start.png)

## Resource loading update

Large TrueType and OpenType fonts now have a 12 MiB allowance when the server supplies a supported font media type and the file has a recognized signature. Ordinary assets keep their 6 MiB limit. Waypoint retries transient GET failures up to twice, forwards the stylesheet Accept header and records the final outcome per resource. Failed budget checks leave capacity for other resources. The five live test pages and both verification runs are covered in [the verification report](verification/RESULTS.md).

## Windows 11

Extract the whole archive to a short path and open the **browser-shell** folder. Double-click **waypoint.exe**. A console may open beside the graphical window. The unsigned Windows x64 preview uses desktop OpenGL. The bundled executable needs no Rust installation. The initial page works offline.

1. Choose **Explore the summit**. Follow **Jump to the route**, then go Back twice. The first Back should return to the top of the journal and the second to the start page.
2. Ctrl + click **The harbor** to open it in a background tab. Select it with Ctrl + Tab. Close and reopen it with Ctrl + W and Ctrl + Shift + T.
3. Press Ctrl + L, enter `https://www.iana.org/help/example-domains` and press Enter. Click a link, then try Back and Forward. Loading times and website behavior vary. Entering search terms sends them to DuckDuckGo when you submit.
4. Use the zoom menu to change the page scale. Scroll with the wheel, the keyboard, the scroll track or a drag.

**This is a development preview for public test pages.** Avoid personal accounts, passwords, financial activity and private data. It has no browser process sandbox, site isolation or full browser content security policies. The RustCrypto TLS provider is a pre-release library. The app does not include a WebView, JavaScript, logins, form submission, browser cookies, persistent history, media playback, extensions or downloads. A modern site may be incomplete, render an empty shell or block the client. The app does not automatically hand failed pages off to another browser.

## Controls

| Action | Shortcut |
| --- | --- |
| Select the address | Ctrl + L |
| Back or Forward | Alt + Left or Right, toolbar or mouse side buttons |
| Reload or stop | Ctrl + R or F5, Esc |
| Start page | Alt + Home |
| New, close or reopen tab | Ctrl + T, Ctrl + W, Ctrl + Shift + T |
| Next or previous tab | Ctrl + Tab, Ctrl + Shift + Tab |
| Background link | Ctrl + click or middle-click |
| Change or reset zoom | Ctrl + plus, minus or zero |
| Scroll | Arrows, Space, Page Up, Page Down, Home, End |

There are up to 12 open tabs, 128 history entries per tab and eight recently closed tabs. Closing the last tab opens a new start page. Close the window to quit. All browsing state is in memory. Revisiting a web document can issue a fresh request. A section link on the current page reuses its document.

## PowerShell checks

In Explorer, type `powershell` in the address bar of the extracted folder and press Enter. Run these one at a time.

```powershell
Get-FileHash .\waypoint.exe -Algorithm SHA256
Get-Content .\verification\windows-sha256.txt
.\waypoint.exe --self-test
.\waypoint.exe --snapshot waypoint://start/ start-check.png 1120 710
Start-Process .\start-check.png
.\waypoint.exe --inspect https://www.iana.org/help/example-domains
.\waypoint.exe https://rust-lang.org/
```

The two hashes should match ignoring case. The self-test prints a line starting with `PASS`. Both inspection commands print JSON with the final address, title, response status, link targets, content size and resource counts. The snapshot command creates a new PNG and refuses to overwrite a file. Choose a new filename to run it twice. The last command launches a window.

The `resources` array gives each requested asset's URL path, final path, HTTP status, media type, delivered body size or size at validation, retry reasons and final error. Inline URLs display as `data:`. The resource URL fields omit queries, credentials and fragments. Top-level URLs, link targets, paths and errors can still contain private information. Use public test data only. The report retains the first 96 completions. The counters cover all requests, including rejections.

For a quick check of the two sites in PowerShell, run the following from the extracted folder.

```powershell
foreach ($url in @("https://www.iana.org/help/example-domains", "https://www.w3.org/")) {
    $raw = & .\waypoint.exe --inspect $url
    if ($LASTEXITCODE -ne 0) { throw "Could not inspect $url" }
    $page = $raw | ConvertFrom-Json
    $page | Select-Object title, status, requests_finished, resource_failures, pending
    $page.resources | Format-Table status, bytes, url, error -AutoSize
    if ($page.status -ne 200 -or $page.resource_failures -ne 0 -or $page.pending -ne 0) {
        throw "Resource check failed for $url"
    }
}
```

## Build and integrate

Open the folder with Cargo.toml in RSCode. The lockfile pins dependencies. A Windows build needs a current Rust toolchain and its usual linker. The first source build downloads packages and compiles the CSS engine, which can take several minutes.

```powershell
cargo build --locked --release
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
.\target\release\waypoint.exe --self-test
```

## Repeat the live checks

The following optional Rust examples contact public websites. Run them from the extracted project after installing Rust. Each live run needs a fresh output folder. The checker saves five snapshots and a JSON summary, then returns a failure status if any check failed. The pixel check independently paints nine W3C images and compares IANA's Japanese font with a fallback.

```powershell
cargo run --locked --example live -- .\waypoint.exe run-1
cargo run --locked --example paint_resources
cargo run --locked --example live -- .\waypoint.exe run-2
cargo run --locked --example paint_resources
```

The live checks depend on the observed page titles, minimum counts, file paths and network availability. A website redesign can require updating the fixtures. The pixel comparison depends on available fallback fonts. The browser uses the active proxy settings. On networks that provide both a generic SOCKS proxy and an HTTP proxy, ureq checks `ALL_PROXY` first. This build uses HTTP proxies.

The regression tests run offline after dependencies are installed and need loopback TCP for the local HTTP fixtures. Linux uses X11, Fontconfig and OpenGL for the graphical window. The headless inspection and self-test paths do not require a display.

- [How the components connect](INTEGRATION.md)
- [Verification and limitations](verification/RESULTS.md)
- [Dependency sources and notices](SOURCES.md)

