![Waypoint Desktop shell · component 09 · 0.5.0 · Input event → Tab state → Window update](media/route.svg)

[Waypoint Browser](https://github.com/pramit-maity/waypoint-browser)  ·  [Where this fits](https://github.com/pramit-maity/waypoint-browser/tree/main/components/browser-shell)  ·  [Source](src/desktop.rs)  ·  [Why Rust](#why-rust)  ·  [Try it](#try-it)  ·  [Contribute](CONTRIBUTING.md)  ·  [License](LICENSE)

# Desktop shell

**Manage tabs, navigation and downloads.** Open a tab, follow a link and go back. The shell owns the visible tab state and connects navigation, history, bookmarks, zoom, downloads and worker responses to the native window.

![Downloads panel in the Waypoint desktop window on the Linux test host](media/downloads.png)

*Downloads panel in the Waypoint desktop window on the Linux test host.*

## Why Rust

**What if the previous page finishes loading after the next one?**

Suppose you type a second address while the first page is still loading. [The navigation controller](src/nav.rs) gives each load a `Ticket`. Before committing a response, the tab checks the ticket’s identity, serial number, tab, address and cancellation flag.

Rust’s `Drop` implementation stops pending navigation when a tab is released. The [live document](src/live.rs) also owns its worker handle and cleans up the child process when dropped.

### Why it matters

A slow response cannot replace a newer navigation through this commit path. Resource cleanup follows the lifetime of the tab, including when code returns early.

## Try it

The shell needs nine sibling components, the installer icon and the runtime worker. Use the [main checkout](https://github.com/pramit-maity/waypoint-browser/tree/main) so Cargo can resolve those paths. Run these commands from a short parent directory in Developer PowerShell after installing the [build tools](https://github.com/pramit-maity/waypoint-browser/blob/main/BUILD.md#source-build).

```powershell
git clone --branch main --depth 1 https://github.com/pramit-maity/waypoint-browser.git
cd waypoint-browser
.\Build.ps1 -AppOnly
```

To try your edits, work in `components/browser-shell` inside that checkout.

From the main checkout, launch `.\dist\waypoint.exe`. Try Ctrl+T, Ctrl+L and Ctrl+J in sequence. Ctrl+Shift+T reopens the last closed tab.

The build above also runs the shell tests and the self-test with both workers.

## Limits in 0.5.0

The window uses English controls and manual downloads capped at 256 MiB. Full form editing, media playback and extensions remain incomplete. The installer has not been exercised on native Windows.

## Read the code

Start with [`src/desktop.rs`](src/desktop.rs) and [`src/nav.rs`](src/nav.rs). The [original component guide](COMPONENT.md) preserves earlier examples and verification notes. Its references to bundled executables and previous version numbers describe the earlier distribution. This repository contains source.

## Contributing

Contributions are welcome. Test two pending navigations that complete in reverse order. Assert that the newer address wins and that the history remains correct.

[Contribution guide](CONTRIBUTING.md) · [Report an issue](https://github.com/pramit-maity/waypoint-shell/issues) · [License](LICENSE)

**[Waypoint Community License 1.0](LICENSE)** · You can build, modify, contribute and share original Waypoint code for free with credit. Identify your changes and keep the license. Selling copies or including them in a paid product requires separate written permission. You may only claim authorship of your own work. This is a source-available license. Separate licenses continue to govern third-party material.

See this component in the [Waypoint 0.5.0 source tree](https://github.com/pramit-maity/waypoint-browser/tree/main/components/browser-shell).

[← Compositor](https://github.com/pramit-maity/waypoint-compositor)  ·  [All twelve components](https://github.com/pramit-maity/waypoint-browser#components)  ·  [JavaScript engine →](https://github.com/pramit-maity/waypoint-js)
