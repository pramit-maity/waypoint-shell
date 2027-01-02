![Waypoint Desktop shell · component 09 · 0.7.0 · Input event → Tab state → Window update](media/route.svg)

[Waypoint Browser](https://github.com/pramit-maity/waypoint-browser)  ·  [Where this fits](https://github.com/pramit-maity/waypoint-browser/tree/0.7.0/components/browser-shell)  ·  [Source](src/desktop.rs)  ·  [Why Rust](#why-rust)  ·  [Try it](#try-it)  ·  [Contribute](CONTRIBUTING.md)  ·  [License](LICENSE)

# Desktop shell

**[Release 0.7.0](https://github.com/pramit-maity/waypoint-shell/releases/tag/0.7.0)** · [Windows setup](https://github.com/pramit-maity/waypoint-shell/releases/download/0.7.0/Waypoint-0.7.0-Setup-x64.exe) · [Linux package](https://github.com/pramit-maity/waypoint-shell/releases/download/0.7.0/Waypoint-0.7.0-amd64.deb) · [Source](https://github.com/pramit-maity/waypoint-shell/releases/download/0.7.0/Waypoint-0.7.0-source.zip)

Rustium now renders pages on Windows and Linux without the WebKitGTK or WebView2 helper. The home page mixes Indian and international news sources, filters Science stories, and checks for updates every five minutes. Public listings can appear in a reading view.

**Manage tabs, navigation and downloads.** Open a tab, follow a link and go back. The shell owns the visible tab state and connects navigation, history, bookmarks, zoom, downloads and worker responses to the native window.

![Waypoint desktop in GPUI](https://raw.githubusercontent.com/pramit-maity/waypoint-browser/0.7.0/validation/local-india.png)

[Preview instructions](https://github.com/pramit-maity/waypoint-browser/blob/0.7.0/GPUI.md) · [Homepage and panels](src/surfaces.rs) · [News and backgrounds](src/start.rs) · [Request rules](src/filter.rs)

## Why Rust

**What if the previous page finishes loading after the next one?**

Suppose you type a second address while the first page is still loading. [The navigation controller](src/nav.rs) gives each load a `Ticket`. Before committing a response, the tab checks the ticket’s identity, serial number, tab, address and cancellation flag.

Rust’s `Drop` implementation stops pending navigation when a tab is released. The [live document](src/live.rs) also owns its worker handle and cleans up the child process when dropped.

### Why it matters

A slow response cannot replace a newer navigation through this commit path. Resource cleanup follows the lifetime of the tab, including when code returns early.

## Try it

The shell needs nine sibling components, the installer icon and the runtime worker. Use the [main checkout](https://github.com/pramit-maity/waypoint-browser/tree/0.7.0) so Cargo can resolve those paths. Run these commands from a short parent directory in Developer PowerShell after installing the [build tools](https://github.com/pramit-maity/waypoint-browser/blob/0.7.0/BUILD.md#source-build).

```powershell
git clone --branch 0.7.0 --depth 1 https://github.com/pramit-maity/waypoint-browser.git
cd waypoint-browser
.\Build.ps1 -AppOnly
```

To try your edits, work in `components/browser-shell` inside that checkout.

From the main checkout, launch `.\dist\waypoint.exe`. Try Ctrl+T, Ctrl+L and Ctrl+J in sequence. Ctrl+Shift+T reopens the last closed tab.

The build above also runs the shell tests and the Rustium self-test with the image and script workers.

## Limits in 0.7.0

Rustium handles every tab. Some public pages use a simplified reading view. Complex websites can stop at a script check.

The window uses English controls and manual downloads capped at 256 MiB. Full form editing, media playback and extensions remain incomplete.

## Read the code

Start with [`src/desktop.rs`](src/desktop.rs) and [`src/nav.rs`](src/nav.rs). The [original component guide](COMPONENT.md) preserves earlier examples and verification notes. Its references to bundled executables and previous version numbers describe the earlier distribution. This repository contains source.

## Contributing

Contributions are welcome. Test two pending navigations that complete in reverse order. Assert that the newer address wins and that the history remains correct.

[Contribution guide](CONTRIBUTING.md) · [Report an issue](https://github.com/pramit-maity/waypoint-shell/issues) · [License](LICENSE)

**[Waypoint Community License 1.0](LICENSE)** · You can build, modify, contribute and share original Waypoint code for free with credit. Identify your changes and keep the license. Selling copies or including them in a paid product requires separate written permission. You may only claim authorship of your own work. This is a source-available license. Separate licenses continue to govern third-party material.

See this component in the [Waypoint 0.7.0 source tree](https://github.com/pramit-maity/waypoint-browser/tree/0.7.0/components/browser-shell).

[← Compositor](https://github.com/pramit-maity/waypoint-compositor)  ·  [All twelve components](https://github.com/pramit-maity/waypoint-browser#components)  ·  [JavaScript engine →](https://github.com/pramit-maity/waypoint-js)
