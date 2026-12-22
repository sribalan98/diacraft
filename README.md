# DiaCraft

![DiaCraft — diagramming software, with an engraved octopus connecting diagram shapes](assets/branding/diacraft-cover.png)

DiaCraft is an open-source diagramming app written in pure Rust. It has stencils and masters, ShapeSheet formulas and smart connectors. It runs on macOS, Windows and Linux, and in a web browser.

An agent can do everything a person can, through the command line and an MCP server. To keep an agent to the folders you grant, give `--automation-read-root` and `--automation-write-root` ([`docs/mcp.md`](docs/mcp.md)). With neither, it reaches any file you can.

**[Watch the 5-minute overview of DiaCraft 0.2.6](https://youtu.be/OIVUibWJjSk)**, or the [55-second Short](https://www.youtube.com/shorts/lcnmzfaxEDA). The [YouTube channel](https://www.youtube.com/@DiaCraft-app) has a clip for each feature and deep dives into UML, BPMN and C4.

## What it does

- A window laid out like a diagramming app: ribbon, Shapes window, rulers and grid, page tabs, status bar and File view.
- Drawing by hand: drop shapes, move and resize them, join them with connectors, type labels, colour them, and turn, flip, align and reorder them.
- The ShapeSheet window, alt text with an accessibility check, and shape operations such as Union, Fragment and Fit Curve.
- The ribbon, the mini toolbar and the right-click menu in Brazilian Portuguese, Danish, French, German, Italian, Spanish or Swedish, and a spelling check.
- A command engine, a control channel, the command line (`diacraft-cli`) and an MCP server.
- [The stencil list](docs/stencils.md): <!-- generated: stencils count -->275 built-in stencils with 6,883 masters, and the 95 templates of File, New. Another 97 masters do not show in a stencil, such as parts and forms that come with another master and masters kept so older drawings open.<!-- end generated -->

## File formats

DiaCraft opens and saves Visio drawings, stencils and templates (`.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx`, `.vstm`),
OpenDocument drawings and templates (`.odg`, `.otg`, `.fodg`) and `.diacraft` files ([public specification](docs/diacraft-format.md)). It also:

- opens draw.io diagrams (`.drawio`, `.dio`, and diagrams inside `.drawio.svg` and `.drawio.png` images) as new drawings, and saves them as `.drawio` files or images again;
- opens Excalidraw drawings (`.excalidraw`, and scene and clipboard `.json`) as editable shapes ([mapping](docs/scene-json-import.md));
- pastes a scene copied in Excalidraw, and saves a page as an Excalidraw scene, alone or inside a PNG or SVG picture;
- opens legacy XML drawings, stencils and templates (`.vdx`, `.vsx`, `.vtx`) as new drawings and stencils;
- opens Graphviz DOT (`.dot`, `.gv`), GraphML (`.graphml`), BPMN 2.0 (`.bpmn`) and Mermaid flowcharts (`.mmd`, `.mermaid`) as new drawings, and pastes Mermaid text as shapes;
- opens an SVG or SVGZ file as a new drawing that holds one picture, or adds it to a drawing by Insert, a drop or a copied file;
- turns such a picture, or an EMF or WMF picture, into a group of shapes with Convert to Group;
- exports a page as PNG, SVG or PDF, every page as one web page, or the pages as the slides of a presentation (`.pptx`).

[`docs/file-format-parity.md`](docs/file-format-parity.md) says what each format keeps and leaves out.

## Status

**0.2.8 is an early release.** Many of the window's controls are drawn but do nothing. [`ROADMAP.md`](ROADMAP.md) says what comes next, and the [changelog](https://diacraft.dev/changelog) what each release brought.

## Install

Each release on the [GitHub releases page](https://github.com/intergrado/diacraft/releases) has these downloads, and a `SHA256SUMS.txt` file to check them against:

- **Linux** (x86_64, ARM64): AppImage, `.deb`, `.rpm` or `.tar.gz`. Needs glibc 2.35 or newer, Wayland or X11, and a Vulkan or OpenGL driver.
- **Windows 10 or 11** (x64, ARM64): `.msi`, which needs no administrator rights, or a portable `.zip`. Needs a DirectX 12, Vulkan or OpenGL driver.
- **macOS 11 or newer** (Apple silicon, Intel): `.dmg` or `.zip`.
- **Your own web server**: `-web.zip`, the browser version as plain files. Features that a browser keeps for secure pages need HTTPS or `localhost`.

The [download section of the site](https://diacraft.dev/#download) says what each one needs. Each download holds the app (`diacraft`) and the command line (`diacraft-cli`). The downloads are not signed, so Windows and macOS ask you to confirm the first time you open the app ([how](docs/releasing.md#opening-an-unsigned-download)).

Each release also has MCP bundles (`.mcpb`) for an app that installs MCP servers ([`docs/mcp.md`](docs/mcp.md)). To build from source, see [`CONTRIBUTING.md`](CONTRIBUTING.md).

**In the browser**, the same window runs in a tab: [Open DiaCraft in your browser](https://diacraft.dev/browser) says what it leaves out. Everything stays on your own computer, and DiaCraft sends none of it anywhere. It has no printer, only PDF.

## How it is built

Most of DiaCraft's code and documentation is written by AI coding agents. The human maintainer decides what is built, in what order, and what ships. The agents follow the rules in [`AGENTS.md`](AGENTS.md):

- DiaCraft is written from public information only. It uses nothing from another vendor's program, and copies no code under a copyleft licence.
- The desktop app whose files DiaCraft opens and saves, the reference app, is never taken apart. Its behaviour comes from public documentation and sample files, and claims about it stay marked unverified.
- Lints refuse `unsafe`, `unwrap`, `expect` and `panic` in shipped code. The file readers are fuzzed, more than 800 properties are proved with Kani ([the count](docs/proofs.md)), and a gate of more than 36,000 tests passes before a push.
- [`docs/provenance.md`](docs/provenance.md) lists the code copied from other projects, and [`ATTRIBUTION.md`](ATTRIBUTION.md) every asset. The branding art is AI-assisted, as [`NOTICE`](NOTICE) says.

**The files DiaCraft writes are being tested in the reference app, LibreOffice Draw and draw.io.** If a DiaCraft file does not open as you expect in one of them, a public issue that says what happened helps a lot.

The architecture and standards follow the [storytold craft apps](https://github.com/storytold/vectorcraft), and some of their permissively licensed code is reused with attribution. DiaCraft is an independent project, not affiliated with or endorsed by the owners of the trademarks it names. [`NOTICE`](NOTICE) lists them.

## License

Code and original assets are licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

[`THIRD-PARTY-LICENSES.txt`](THIRD-PARTY-LICENSES.txt) holds the licences of the libraries DiaCraft is built from. Every download carries it beside [`NOTICE`](NOTICE) and [`ATTRIBUTION.md`](ATTRIBUTION.md), and the window shows it under File, About, Third-party licences. The web build has a separate list, [`THIRD-PARTY-LICENSES-WEB.txt`](THIRD-PARTY-LICENSES-WEB.txt).

## Forked dependencies

Some libraries come from forks in the [`intergrado`](https://github.com/intergrado) organisation, each pinned at a full revision in [`Cargo.toml`](Cargo.toml). The [fork list](docs/forked-dependencies.md) says why each fork is kept and when it goes back to the official version.
