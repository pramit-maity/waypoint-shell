![Waypoint Desktop shell · component 09 · 0.5.0 · Input event → Tab state → Window update](media/route.svg)

[Waypoint Browser](https://github.com/pramit-maity/waypoint-browser)  ·  [Where this fits](https://github.com/pramit-maity/waypoint-browser/tree/v0.5.0/components/browser-shell)  ·  [Source](src/desktop.rs)  ·  [Try it](#try-it)

# Desktop shell

**Manage tabs, navigation and downloads.** Open a tab, follow a link and go back. The shell owns the visible tab state and connects navigation, history, bookmarks, zoom, downloads and worker responses to the native window.

![Downloads panel in the Waypoint desktop window on the Linux test host](media/downloads.png)

*Downloads panel in the Waypoint desktop window on the Linux test host.*

## Try it

The shell needs nine sibling components, the installer icon and the runtime worker. Use the [main checkout](https://github.com/pramit-maity/waypoint-browser/tree/v0.5.0) so Cargo can resolve those paths. Run these commands from a short parent directory in Developer PowerShell after installing the [build tools](https://github.com/pramit-maity/waypoint-browser/blob/v0.5.0/BUILD.md#source-build).

```powershell
git clone --branch v0.5.0 --depth 1 https://github.com/pramit-maity/waypoint-browser.git
cd waypoint-browser
.\Build.ps1 -AppOnly
```

To try your edits, work in `components/browser-shell` inside that checkout.

From the main checkout, launch `.\dist\waypoint.exe`. Try Ctrl+T, Ctrl+L and Ctrl+J in sequence. Ctrl+Shift+T reopens the last closed tab.

The build above also runs the shell tests and the self-test with both workers.

## Why Rust here

Rust lets a tab own its navigation state and receive completed work through explicit messages. Tests can exercise history changes separately from the window that draws them.

## Limits in 0.5.0

The window uses English controls and manual downloads capped at 256 MiB. Full form editing, media playback and extensions remain incomplete. The installer has not been exercised on native Windows.

## Read the code

Start with [`src/desktop.rs`](src/desktop.rs) and [`src/nav.rs`](src/nav.rs). The [original component guide](COMPONENT.md) preserves earlier examples and verification notes. Its references to bundled executables and previous version numbers describe the earlier distribution. This repository contains source.

**AI-assisted development** · Waypoint used AI assistance for implementation, integration and documentation. This component is the `v0.5.0` snapshot of the matching folder in the browser repository.

[← Compositor](https://github.com/pramit-maity/waypoint-compositor)  ·  [All twelve components](https://github.com/pramit-maity/waypoint-browser#components)  ·  [JavaScript engine →](https://github.com/pramit-maity/waypoint-js)
