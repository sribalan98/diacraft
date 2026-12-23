# Hardware and platform parity

> **Last reviewed:** 2026-10-31

This page records where DiaCraft builds and runs, and what has been tried on each platform. The target is the reference app's
desktop edition. The reference app was never taken apart: what it does comes from public documentation and public sample files.
The files DiaCraft writes are tested by opening them in the reference app, in LibreOffice Draw and in draw.io.

**Headline:** DiaCraft builds for Linux, macOS, Windows and the browser, and has run on each (measured). It ran on Linux, on an
Intel Mac and an Apple silicon Mac, on one Windows 11 PC (x64), and in headless Chrome and Firefox. No test checks the
performance targets; [Performance](#performance) gives what was last measured.

## Platforms

| Feature | Linux | macOS | Windows | Web |
|---|---|---|---|---|
| Builds | Yes, on every push and in the release workflow, for x86_64 and ARM64. | Yes, on every push and in the release workflow, for Apple silicon and for Intel. | Yes, on every push and in the release workflow, for x64 and ARM64. An `.msi` was built on the Windows 11 PC. | Yes. `cargo xtask wasm` compiles it on every gate, and `cargo xtask site --web` builds it with trunk. |
| Runs | Yes, on Wayland and on X11. | Yes, on an Intel MacBook Pro (macOS 26.7.3) and on a MacBook Air with an Apple M4 (macOS 27.2.1). The window draws on the power-saving GPU. | Yes, on one Windows 11 PC (x64), through Vulkan on its AMD GPU. Install, open, draw, save and reopen passed on the 0.2.7 release candidate. | Yes, in headless Chrome 158 and Firefox 160 on Linux, with software WebGL 2. Neither had a WebGPU adapter. |
| Tests | The whole workspace, on every push. | The workspace's tests passed on the Intel Mac, but for one that fails only with a local git setting. The 61 tests that need Linux are ignored on macOS with that reason. | The smoke test of the release workflow, for x64 and ARM64. The engine's file-access tests passed on the Windows 11 PC, 41 of 41. | The app starts under the site's content security policy, draws, connects and labels shapes. A random run of 400 clicks, drags, keys and wheel turns raised no error. |
| Not tried | None recorded. | Keys typed on a keyboard, an input method, the Open and Save dialogs, Quit with Cmd+Q, printing, the app menu, and the first-open prompt for a downloaded file. | Printing through the spooler, the window on ARM64, the fallback through other graphics adapters, and the report of a start that crashed. | Safari, Edge, browsers on Windows or macOS, a tablet, a real GPU, and the file dialogs of the File System Access API. |
| Limits | None recorded. | None recorded. | `diacraft.exe` prints nothing in a terminal; `diacraft-cli.exe --version` does. | No printer, one thread, and the built-in typefaces only: Hack, Ubuntu Light and DejaVu Sans. A drawing past the 1 GiB budget is refused in words: 20,000 shapes opened, 40,000 did not. |
| Touch and pen | Not tried on a touch screen or with a pen. Touch is played in tests only (`integration-tests/crates/ui-egui/it/canvas/touch.rs`). | Not tried with a pen. | Not tried on a touch screen or with a pen. A pen that Windows sends as a touch counts as a finger. | Tried by hand on one phone for 0.2.8: dragging and placing shapes worked. Not tried on a tablet or with a pen. |
| Download | An AppImage, a `.deb`, an `.rpm` and a `.tar.gz`, for x86_64 and ARM64. | A `.dmg` and a `.zip` for Apple silicon, and the same for Intel. macOS 11 or newer. No universal build. | An `.msi`, per user with no administrator rights, and a portable `.zip`, for x64 and ARM64. | A `.zip` of the app, to serve from a folder of one's own server. `https://diacraft.app/` runs it in the browser. |
| Signed | No | Signed ad hoc: the first opening needs a confirmation. | No: SmartScreen may ask for a confirmation. | No. The app's site is served over HTTPS. |

[Releasing](releasing.md) names each download and what it needs. The web app opens, saves and exports files through the browser,
and saves a PDF of the print. It keeps its settings and My Shapes in the browser's storage and sends none of it anywhere.
After the load it asks its own site only, for the files a person reaches ([The web app](web-app.md#data-outside-the-module)).

## Performance

[The design overview](design/overview.md) sets the targets for a synthetic drawing of 10,000 shapes. A dragged glued shape is
recalculated and rerouted within one frame at 60 Hz (16.7 ms). Pan and zoom stay at 60 Hz. Opening takes under 2 seconds.

No test and no step of the gate compares a time with them. A person measures with the ignored timing tests
([Testing](testing.md#ignored-tests)) and with probes. The last figures, of 2026-12-22, are from release builds on a 32-core
Linux machine under load. The drawings hold 12,000 shapes or about as many.

| What | Time |
|---|---|
| Open, 40 pages, 4 threads (`.vsdx`, `.diacraft`, `.odg`) | 0.31 to 0.58 s: within the target |
| Save, the same drawings | 0.75 to 1.0 s |
| Draw a whole frame anew, 11,925 shapes | 467 ms on 1 thread, 52 ms on 31 |
| Move one shape on a page of 12,000 | 24 ms at best: the target of 16.7 ms is missed |

## Web module size

| Number | Value | Kind |
|---|---|---|
| Web module | 31.25 MiB (32,764,502 bytes), in four parts of at most 8 MiB | measured on the 0.3.0 release candidate, 2026-12-23 |

Cloudflare Pages allows a file of 25 MiB. [The web app](web-app.md#size-and-budget) gives the module's budget.
