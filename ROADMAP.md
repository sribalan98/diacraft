# DiaCraft roadmap

> **Last reviewed:** 2026-12-17

DiaCraft aims to do what the reference app does: the desktop diagramming application whose files DiaCraft opens and saves. It also adds what that app lacks: Linux, macOS and browser builds, control by agents through a command line and an MCP server, and a free licence.

The reference app was never taken apart. What it does comes from public documentation and public sample files. The files DiaCraft writes are tested by opening them in it, in LibreOffice Draw and in draw.io.

## Where it stands

DiaCraft 0.2.8 is an early release. A drawing can be drawn, formatted, arranged, themed, set up and saved, and much of the reference app is still missing. The [changelog](https://diacraft.dev/changelog) says what each release brought.

| Area | Where it stands | Details |
|---|---|---|
| Features | 60% weighted feature breadth over 978 rows: 99% of P0, 78% of P1 and 33% of P2, measured by `cargo xtask parity`. | [Parity checklist](docs/parity-checklist.md) |
| Window | The whole window is drawn. Formatting, arranging, drawing tools, page setup, themes, layers, containers, comments and the panes work; many other controls do nothing yet. | [UI parity](docs/ui-parity.md) |
| File formats | VSDX, OpenDocument, draw.io, Excalidraw and `.diacraft` files open and save. DOT, GraphML, BPMN, Mermaid and older XML files open; `.vsd` files do not. | [File format parity](docs/file-format-parity.md) |
| Platforms | Run on Linux, on two Macs and on one Windows 11 machine. The browser version runs in headless Chrome and Firefox. | [Hardware parity](docs/hardware-parity.md) |
| Languages | The ribbon, mini toolbar, right-click menu and some dialogs come in seven more languages, the rest in English. Spelling is checked as you type. | [Localization parity](docs/localization-parity.md) |
| Automation | The command line, the MCP server and the window run the same commands. An agent's files can be kept to the folders a person grants. | [Command line](docs/cli.md), [MCP server](docs/mcp.md) |

**Stencils.** <!-- generated: stencils count -->275 built-in stencils with 6,883 masters, and the 95 templates of File, New. Another 97 masters do not show in a stencil, such as parts and forms that come with another master and masters kept so older drawings open.<!-- end generated --> The [stencil list](docs/stencils.md) names them.

## Next releases

### 0.3.0

0.3.0 puts the code and the docs in order. It also fixes the bugs that a review of the whole code found, and brings the libraries up to date. It adds no new tools to the window. These are the main things that work differently on purpose:

- A draw.io container is drawn behind the shapes it holds, as draw.io draws it.
- A new drawing has print margins of a quarter of an inch, and a page larger than its paper prints on sheets that overlap by the margins.
- A new freehand line, or a new result of Fit Curve, can differ very slightly.
- A very large glow, soft edge or inner shadow is left out of a picture or a print from a smaller size than before. This keeps the memory it needs in bounds.

### 0.3.1

0.3.1 is planned to bring these items:

- The window of the master editor and of editable stencils: the Document Stencil, a stencil open for editing, the master window and My Shapes. Their commands came in 0.2.8.
- Export options and more picture types, JPEG among them. The Save As dialog, and the Open view with Read-Only, Copy and Recover.
- DXF import and export.
- Excalidraw libraries as stencils, a scene opened from a PNG or SVG picture, and a hand-drawn shape style.
- A smaller web module for the browser version.
- Arrange All and Cascade for the windows of a drawing, Tab from shape to shape, the rulers' zero point and the picture in the Pan & Zoom window.
- The rest of the window, the command line's help, the help topics and the website, translated with AI. German, French, Spanish, Brazilian Portuguese, Japanese and Simplified Chinese come first.
- What programs read, such as the MCP server's answers and formula names, stays in English. Text gets AutoCorrect.
- Older binary drawing, stencil and template files (`.vsd`, `.vss` and `.vst`) open as new drawings, if public documentation and samples allow it.
- Live SharePoint and SQL connections, tried against a test service.
- Pen pressure, and a test of the touch gestures on a device with a digitizer.
- More Kani proofs.
- A study of the ways to build live collaboration, where people draw together in one drawing. Live collaboration itself comes in 0.3 or later.

### Later

- **The milestone 0.3.** An `.odg` drawing comes back from `.diacraft` with the same content, and a drawing is checked before a save. [Gaps](docs/gaps.md) lists what is left.
- **Connectors that route around shapes.** A right-angle or curved connector goes round the shapes in its way, and is routed again when a shape moves. What is left is the live picture of the routes while a shape is dragged.
- **The ShapeSheet window.** It reads and edits cells, rows and sections. AutoComplete, a reference by a click and the `.odg` round trip of its edits come next.
- **Other operating systems.** FreeBSD, OpenBSD and NetBSD come last, at the lowest priority.

## Milestones

No hours or dates are given until M1 sets the parity count. The order is not the scope: a feature that comes late stays in the count.

| Milestone | Delivers | State |
|---|---|---|
| M0 Foundations | Repository, workspace, gates, CI, rules, an empty window, control channel, command line and MCP skeleton | Done |
| M1 Baseline | Feature and format inventories, ShapeSheet spec, sample files, ranked common formats | Running |
| M2 Open and view | Current VSDX formats read, formula engine, rendering, viewer | Running |
| M3 First real editor | Drop, move, resize, rotate, text, glued connectors with rerouting, undo, Shapes panel, opening stencils, saving `.vsdx` | Running |
| M4 Diagram depth | Layers, containers and lists, themes, ShapeSheet window, printing, control handles and right-click shape actions | Not started as a milestone |
| M5 Libraries | Original stencils and templates, and the calendar, timeline and Gantt generators | Running |
| M6 Formats | Legacy binary and XML formats, CAD, other exports, common diagram formats | Started |
| M7 Data | Shape Data, data graphics, linking, reports, the org-chart layout engine | Started |
| M8 Automation | Validation rules and plug-ins; VBA macros stay out of scope | Started |
| M9 Reach | Review, accessibility, localization, packaging | Started |
| 0.2 First public release | DiaCraft's own `.diacraft` format as the default for new drawings, with `.vsdx` and `.odg` kept first-class | Released |
| 0.3 | An `.odg` drawing comes back from `.diacraft` with the same content, and a drawing is checked before a save | Next |
| Other operating systems | FreeBSD, OpenBSD and NetBSD | Not started; lowest priority |

## Beyond the reference app

- **AI agents in the app.** A chat pane where a person talks to an agent, which reads and changes the drawing through the app's commands. It is an idea, not designed or scheduled.
- **MCP directories.** Each release has six `.mcpb` bundles and an entry for the official MCP Registry, `app.diacraft/diacraft`. They are not yet tried in a host.
- **Doubling and halving connection points.** A key, a right-click row and a ribbon row double the connection points of an edge or of the selected shapes, and halve them again. Connectors stay glued.
- **Decorative connector styles.** DiaCraft's own 30 line ends and 20 dash styles, for a connector or any line.
- **Shared engines.** DiaCraft shares engines with the other Craft apps through craft-libs. [Architecture](docs/architecture.md#shared-libraries) lists them in their order.

## Out of scope by policy

DiaCraft does not run VBA macros or COM add-ins (owner, 2026-11-07), as the other Craft apps do not. Running macros from files is a common route for malware. A VBA engine and the reference app's object model are each a large project.

A drawing's VBA project, with its signature parts, is kept byte for byte by every save. It is never run, read or edited. Saving the drawing as a macro-free type asks first.

Automation goes through the commands that the window, the control channel, the command line and the MCP server reach. Plug-ins will go through the shared Craft plugin host when craft-libs has one.
