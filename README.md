![Waypoint Desktop shell · component 09 · 0.6.0 · Input event → Tab state → Window update](https://raw.githubusercontent.com/pramit-maity/waypoint-shell/0.6.0/media/route.svg)

# Waypoint Shell 0.6.0 · Component 09

The desktop shell connects Waypoint’s GPUI window to navigation, history, bookmarks, downloads and background workers. This repository contains the shell source. The downloads below include the **complete Waypoint Browser** for Windows and Linux.

**[Release notes](https://github.com/pramit-maity/waypoint-shell/releases/tag/0.6.0)** · [Browse 0.6.0 source](https://github.com/pramit-maity/waypoint-shell/tree/0.6.0) · [Test results](https://github.com/pramit-maity/waypoint-browser/blob/0.6.0/validation/GPUI.md) · [Why Rust](#why-rust) · [Browser integration](https://github.com/pramit-maity/waypoint-browser/tree/0.6.0/components/browser-shell) · [Contribute](#contributing) · [License](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/LICENSE)

| Platform | Installer | Portable |
| --- | --- | --- |
| Windows 11 x64 | [Download setup (.exe)](https://github.com/pramit-maity/waypoint-shell/releases/download/0.6.0/Waypoint-GPUI-Setup-0.6.0-x64.exe) | [Windows ZIP](https://github.com/pramit-maity/waypoint-shell/releases/download/0.6.0/Waypoint-0.6.0-Windows-x64.zip) |
| Debian / Ubuntu x86-64 | [Download package (.deb)](https://github.com/pramit-maity/waypoint-shell/releases/download/0.6.0/Waypoint-GPUI-0.6.0-amd64.deb) | [Linux archive (.tar.xz)](https://github.com/pramit-maity/waypoint-shell/releases/download/0.6.0/Waypoint-0.6.0-Linux-x86_64.tar.xz) |

[Install or uninstall](https://github.com/pramit-maity/waypoint-browser/blob/0.6.0/RELEASE-0.6.0.md#install-or-run) · [Full browser source ZIP](https://github.com/pramit-maity/waypoint-shell/releases/download/0.6.0/Waypoint-0.6.0-source.zip) · [SHA-256 checksums](https://github.com/pramit-maity/waypoint-shell/releases/download/0.6.0/SHA256SUMS.txt)

> **Building 0.6.0?** Use the [0.6.0 tag](https://github.com/pramit-maity/waypoint-shell/tree/0.6.0) or the source ZIP above. The code on `main` is still at 0.5.0.

![Waypoint settings over Polar night with glass, ad filtering and site compatibility controls](media/waypoint-0.6.0-settings.png)

*Waypoint Shell 0.6.0 on Linux. The settings panel shows the glass effect, zoom and site compatibility controls.*

## What changed in 0.6.0

- [Tab and window controls](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/native.rs) share a single row. Pinned tabs show the website icon or a fallback letter.
- [Artwork loading](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/online.rs) fetches Bing’s daily photo and credit, then caches the last good photo for offline use. Select **Customize → Bing daily photograph** to enable it.
- [The site view helper](https://github.com/pramit-maity/waypoint-shell/tree/0.6.0/site-view/src) opens YouTube, Facebook and Instagram inside the active tab with WebView2 on Windows or WebKitGTK 4.1 on Linux. Rustium 0.5.0 remains the default for other sites.

| New tab · Alpine glow | Customize homepage · Bing daily photo |
| --- | --- |
| ![Alpine glow new tab with YouTube, Facebook and Instagram pinned, homepage shortcuts and technology headlines](media/waypoint-0.6.0-home.png) | ![Customize homepage panel with Bing daily photograph enabled and pinned shortcuts](media/waypoint-0.6.0-customize.png) |

[GPUI guide](https://github.com/pramit-maity/waypoint-browser/blob/0.6.0/GPUI.md) · [Homepage and panels](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/surfaces.rs) · [Request rules](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/filter.rs)

## Why Rust

**What if the previous page finishes loading after the next one?**

Suppose you type a second address while the first page is still loading. [The navigation controller](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/nav.rs) gives each load a `Ticket`. Before committing a response, the tab checks the ticket’s identity, serial number, tab, address and cancellation flag.

Rust’s `Drop` implementation stops pending navigation when a tab is released. The [live document](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/live.rs) also owns its worker handle and cleans up the child process when dropped.

### Why it matters

A slow response cannot replace a newer navigation through this commit path. Resource cleanup follows the lifetime of the tab, including when code returns early.

## Try it

The shell needs nine sibling components, the installer icon and the runtime worker. Use the [tagged browser checkout](https://github.com/pramit-maity/waypoint-browser/tree/0.6.0) so Cargo can resolve those paths. Run these commands from a short parent directory in Developer PowerShell after installing the [build tools](https://github.com/pramit-maity/waypoint-browser/blob/0.6.0/BUILD.md#source-build).

```powershell
git clone --branch 0.6.0 --depth 1 https://github.com/pramit-maity/waypoint-browser.git
cd waypoint-browser
.\Build.ps1 -AppOnly
```

To try your edits, work in `components/browser-shell` inside that checkout.

From the browser checkout, launch `.\dist\waypoint.exe`. Try Ctrl+T, Ctrl+L and Ctrl+J in sequence. Ctrl+Shift+T reopens the last closed tab.

The build above also runs the shell tests and the Rustium self-test with the image and script workers.

## Limits in 0.6.0

Compatibility tabs have separate site data and browsing policies. Waypoint’s ad filter and clear-cookies control apply only to Rustium. The Linux preview displayed YouTube search and the Facebook and Instagram sign-in pages. Account sign-in, playback and DRM remain unverified. The Windows packages are unsigned. Use public test pages and avoid sensitive data.

The window uses English controls and manual downloads capped at 256 MiB. Full form editing, media playback and extensions remain incomplete.

## Read the code

Start with [`src/desktop.rs`](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/desktop.rs) and [`src/nav.rs`](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/nav.rs). The [original component guide](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/COMPONENT.md) preserves earlier examples and verification notes. Its references to bundled executables and previous version numbers describe the earlier distribution. This repository contains source.

## Contributing

Contributions are welcome. Test two pending navigations that complete in reverse order. Assert that the newer address wins and that the history remains correct.

[Contribution guide](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/CONTRIBUTING.md) · [Report an issue](https://github.com/pramit-maity/waypoint-shell/issues) · [License](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/LICENSE)

**[Waypoint Community License 1.0](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/LICENSE)** · You can build, modify, contribute and share original Waypoint code for free with credit. Identify your changes and keep the license. Selling copies or including them in a paid product requires separate written permission. You may only claim authorship of your own work. This is a source-available license. Separate licenses continue to govern third-party material.

[Rustium has separate license terms](https://github.com/pramit-maity/waypoint-shell/blob/0.6.0/src/RUSTIUM-LICENSE.txt). See this component in the [Waypoint 0.6.0 source tree](https://github.com/pramit-maity/waypoint-browser/tree/0.6.0/components/browser-shell).

[← Compositor](https://github.com/pramit-maity/waypoint-compositor)  ·  [All twelve components](https://github.com/pramit-maity/waypoint-browser#components)  ·  [JavaScript engine →](https://github.com/pramit-maity/waypoint-js)
