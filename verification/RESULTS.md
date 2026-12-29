# Waypoint 0.1.1 · Component 9 verification

26 December 2026 · Linux x64 runtime · Windows x64 cross-build

## What went wrong

The [previous run](previous-live.json) counted one failed resource on IANA and two on W3C. That build stored counts only. I repeated those two pages using the original loading logic with diagnostic output added.

- [IANA replay](baseline-iana.txt) reproduced the failure. The response for Noto Sans Japanese exceeded the old 6,291,456-byte limit after HTTP decompression. Both final runs delivered 9,586,480 bytes. The larger allowance depends on a font media type and file signature, with a 12 MiB maximum. The total page allowance remains 36 MiB, and the normal asset limit remains 6 MiB.
- [W3C replay](baseline-w3c.txt) succeeded on the original loader for all 12 assets. Their earlier two failures cannot be attributed to specific files or causes from the saved evidence. The revised loader now forwards stylesheet Accept headers, retries transient GET errors up to twice and records URL paths, statuses, sizes, retries and failures. There are no site-specific exceptions in the loader.

## Two complete runs

| Page | Original failures | Run 1 loaded | Run 2 loaded |
| --- | ---: | ---: | ---: |
| Example Domain | 0 | 0 of 0 | 0 of 0 |
| Rust home | 0 | 13 of 13 | 13 of 13 |
| IANA example domains | 1 | 8 of 8 | 8 of 8 |
| W3C home | 2 | 12 of 12 | 12 of 12 |
| Wikipedia article on Rust | 0 | 39 of 39 | 39 of 39 |
| **Total** | **3** | **72 of 72** | **72 of 72** |

For each run, [the live checker](../examples/live.rs) started a fresh Waypoint process per URL and generated a new snapshot. It required a successful exit, HTTP 200, a matching title, a nonblank decoded 1120 × 710 PNG, the previous minimum resource count, zero pending requests and zero failures. Each resource had to have a nonempty body, a matching record and a successful status for network requests. The two complete runs recorded the same set of resource paths, including repeated paths. The tests used the configured HTTP proxy and PEM trust store, with certificate checks enabled. The network can supply cached responses. Initial setup required selecting the HTTP proxy over a generic SOCKS setting. No proxy address or machine certificate is bundled.

All five first-viewport PNGs matched byte for byte between runs. Compare [the first set of snapshot hashes](pass-1/snapshot-sha256.txt) with [the second set](pass-2/snapshot-sha256.txt). The ZIP includes the hashes and the code to generate new snapshots. This comparison checks repeatability within Waypoint only.

Both runs recorded zero resource retries. These numbers exclude the main document. The checks measure this particular set of resources requested by Waypoint. They do not measure the fraction of the web that works.

| Check | First run | Second run |
| --- | --- | --- |
| Rust tests | [57 passed with three threads](pass-1/tests.txt) | [57 passed with one thread](pass-2/tests.txt) |
| CLI self-test | [Passed](pass-1/self-test.txt) | [Passed](pass-2/self-test.txt) |
| Formatting and Clippy with warnings denied | [Passed](pass-1/lint.txt) | [Passed](pass-2/lint.txt) |
| Page and resource summaries | [5 of 5 pages](pass-1/live.txt) | [5 of 5 pages](pass-2/live.txt) |
| Per-resource records | [Run 1](pass-1/live.json) | [Run 2](pass-2/live.json) |
| Isolated pixel checks | [10 of 10](pass-1/pixels.txt) | [10 of 10](pass-2/pixels.txt) |
| Desktop input replay | [Passed](pass-1/desktop.txt) | [Passed](pass-2/desktop.txt) |
| Recorded navigation trace | [14 of 14](pass-1/history.json) | [14 of 14](pass-2/history.json) |

## Additional evidence

[The pixel example](../examples/paint_resources.rs) paints a separate test sheet using all nine images from the W3C page. Each image must change pixels in its own cell. It also compares Japanese text with and without IANA's downloaded font. These checks supplement the two real-site snapshots. They cannot establish full CSS fidelity or confirm that every glyph on the original page uses that font.

The [local server tests](../tests/resources.rs) include a page where the first two image requests receive HTTP 503 and HTTP 504 respectively. The next request for each succeeds. The test checks for a red pixel and a blue pixel in their expected positions and exactly one retry per image. It also checks that persistent errors stay visible, that Retry-After is respected, that resource and signature limits still hold, and that cancelled and blocked requests are accounted for. A separate budget test confirms rejected reservations leave room for other assets.

The 44 existing regression tests remain intact. The 32 link cases use [recorded Chromium, Firefox and WebKit results](before-links.json). The 14-step trace checks [recorded Chromium and WebKit navigation](history.json). Browser reference data came from the previous version's comparison. Both new runs execute the current Rust controller against those saved expectations.

## Limits and timing

The graphical replays used an X11 virtual display and software OpenGL. They exercised the original summit click, toolbar and keyboard navigation, tabs, reopening a tab, a public address, reload input, late responses and a local HTTP 204. The title check after reload does not count requests. One preliminary replay under concurrent build load missed a synthetic click on the local 204 link. It did not register at the server before the test timeout. That incomplete attempt was discarded. With longer waits between page changes and shorter synthetic button holds, both full replays passed. The exact cause of the missed input remains unresolved.

[Windows build information](windows-build.txt), [SHA-256](windows-sha256.txt) and [DLL imports](windows-imports.txt) are included. The Windows executable was cross-compiled and checked as a 64-bit PE file. It was not run on Windows. Actual Windows input, hardware acceleration and device-specific behavior remain unverified.

Waypoint is a development preview. It has no JavaScript execution, login support or browser process sandbox. Use public test pages only. See [the integration notes](../INTEGRATION.md) for the remaining limits.
