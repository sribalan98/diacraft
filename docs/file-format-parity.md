# File format parity

> **Last reviewed:** 2026-12-17

This page lists every file type in scope and how far DiaCraft supports it. The help topic `guides/file-formats.md` tells people
which files open and save; this page gives the status and its evidence.

The target is the reference app's desktop edition. The reference app was never taken apart: what it does comes from public
documentation and public sample files. The files DiaCraft writes are tested by opening them in the reference app, in LibreOffice
Draw and in draw.io. No file the reference app made is committed or used as a fixture.

**Headline:** DiaCraft opens and saves Visio drawings, stencils and templates (`.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx`, `.vstm`), OpenDocument drawings and templates (`.odg`, `.otg`, `.fodg`) and its own `.diacraft` files.

It also opens and saves draw.io diagrams and Excalidraw scenes, and opens DOT, GraphML, BPMN 2.0, Mermaid and the older XML
types. A page exports as a picture, a PDF, a web page or a presentation. Support is measured by tests built in code and, for
the formulas, by public sample files.

## Levels

| Level | Meaning |
|---|---|
| Full | DiaCraft opens and saves the type, and a save keeps what an edit did not touch. |
| Partial | DiaCraft opens or saves the type, and names what it approximates or leaves out. |
| Open only | The type opens as a drawing with no file. Nothing saves it. |
| Export only | DiaCraft writes the type. Nothing opens it. |
| None | DiaCraft neither opens nor saves the type. |

## Support table

| Format | Types | Open | Save | Round trip | Level | Evidence |
|---|---|---|---|---|---|---|
| VSDX | `.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx`, `.vstm` | Into the model with their formulas. Every part DiaCraft does not model is kept with its bytes. A read has a memory budget of 2.6 GB; a larger file is refused in words. | All six types, by Save, Save As and `convert`. A drawing with no file is written from the model. | A save patches the file's own bytes where an edit touched them. Unknown parts, the order of cells and the spelling of names stay as read. | Full | Tests built in code from `-*.md`: the writer's tests in `integration-tests/crates/vsdx/it/write/write.rs`, the save check in `integration-tests/crates/engine/it/io/check/save_check_splice.rs`, held parts in `integration-tests/crates/engine/it/io/disk/vsdx_held_parts.rs` and memory peaks in `integration-tests/crates/engine/it/io/disk/vsdx_save_peak.rs`, with fuzz properties. Formulas are checked against public sample files. |
| OpenDocument Graphics | `.odg`, `.otg`, `.fodg` | Styles, pages, master pages, layers, plain and custom shapes, frames with text or a picture, text with runs, lists and fields, glued connectors, groups, and shapes inside a hyperlink. A flat `.fodg` opens by every route. | In their own format. Save writes an opened file back in place, a flat file as a flat file. Save As writes `.odg` or `.otg`, never `.fodg`. | A save into the opened file changes only what an edit touched. What the format cannot say, such as glue to a guide, rides in DiaCraft's own data, which another program may drop. | Partial | Tests built in code: `integration-tests/crates/odg/it`, the engine's `integration-tests/crates/engine/it/io/formats/odgfile/odg_visit_shapes.rs` and its siblings, a byte-for-byte oracle over seven template families, and fuzz targets of the reader and the writer. LibreOffice Draw opens the files DiaCraft writes and converts them to PDF. |
| DiaCraft's own | `.diacraft`, `.diacraft-stencil`, `.diacraft-template` | By every route, recognised by its bytes. It is read part by part within the memory budget. Damage confined to pictures opens with a note. A template opens as a drawing with no file. | Save and Save As. It is the format of a drawing with no file. | Two processes write the same bytes. `diacraft-cli roundtrip --via diacraft` sends a VSDX file through it and back and reports the content check. | Full | `integration-tests/crates/native/it` (the spec's vectors, hostile packages, cost and memory under `ulimit -v`), `crates/native/fuzz`, and the engine's `integration-tests/crates/engine/it/io/formats/nativefile/native_*.rs` (open, save, the content stamp, reopen equivalence). The format is in [`diacraft-format.md`](diacraft-format.md). |
| draw.io | `.drawio`, `.dio`, `.drawio.svg`, `.drawio.png` | As a drawing with no file: pages, layers, shapes, glued connectors, text, data, pictures and page colours. Seven draw.io libraries open as DiaCraft's shapes; other library shapes become rectangles. | Every page, plain or compressed, by Save, Save As, Export and `convert`. The answer counts each class of thing the file cannot hold. | Library shapes are saved back under their names. A connector's labels keep their place along the route. | Partial | Built in code, with no draw.io file of anyone's: `integration-tests/crates/mxfile/it/model/text_vectors.rs`, `integration-tests/crates/mxfile/it/model/picture_vectors.rs`, `integration-tests/crates/engine/it/io/formats/drawiofile/drawio_open.rs`, the save routes in `integration-tests/crates/engine/it/io/formats/drawiofile/drawio_save_route.rs` and `integration-tests/apps/diacraft-cli/it/convert/convert.rs`, and the window's `integration-tests/crates/ui-egui/it/files/drawio_window.rs`. |
| Excalidraw | `.excalidraw`, `.excalidraw.png`, `.excalidraw.svg` | A scene opens as a drawing of editable shapes, as the [mapping](scene-json-import.md) says. A scene copied in Excalidraw pastes as shapes. | One page as a scene, by Save, Save As, Export and the command line. Export also writes it inside a PNG or SVG picture. | A scene DiaCraft opened keeps each element's `id` and `seed`. Its hand-drawn look and frames become clean lines, plain fills and rectangles. | Partial | `integration-tests/crates/scenejson/it`, `integration-tests/crates/engine/it/io/formats/scenejsonfile/scenejson_open.rs`, `integration-tests/crates/engine/it/io/clipboard/excalidraw_save.rs` and `integration-tests/crates/engine/it/io/clipboard/excalidraw_write.rs`, with fuzz targets. [Excalidraw scenes](#excalidraw-scenes) says what a scene keeps. |
| Graphviz DOT | `.dot`, `.gv` | Nodes open as editable shapes and edges as glued connectors, with labels, colours, arrowheads and sizes. A file with a layout keeps it; any other is laid out. | No | None | Open only | `integration-tests/crates/dot/it`, `integration-tests/crates/engine/it/io/formats/dotfile/dot_vectors.rs`, and `integration-tests/crates/engine/it/io/formats/dotfile/dot_open.rs`, which checks that a curved edge stays attached when its target moves. |
| GraphML | `.graphml` | A page for each graph. Nodes keep their outlines, colours and labels, groups become containers and data becomes Shape Data. A file that places every node keeps its layout. | No | None | Open only | `integration-tests/crates/graphml/it` and `integration-tests/crates/engine/it/io/formats/graphmlfile/graphml_vectors.rs`. [Gaps](gaps.md) lists what is approximated or left out. |
| BPMN 2.0 | `.bpmn` | Each diagram is a page of BPMN stencil shapes. Pools hold their lanes, and flows are glued connectors. A model with no diagram is laid out. | No | None | Open only | `integration-tests/crates/bpmn/it` and `integration-tests/crates/engine/it/io/formats/bpmnfile/bpmn_vectors.rs`. |
| Mermaid | `.mmd`, `.mermaid` | Flowcharts open, and flowchart text pastes as shapes. Every bracket form and shape name opens. Other Mermaid diagrams are refused. | No | None | Open only | `integration-tests/crates/mermaid/it` and `integration-tests/crates/engine/it/io/formats/mermaidfile/mermaid_vectors.rs`. [Gaps](gaps.md) lists what is approximated or left out. |
| Older XML | `.vdx`, `.vsx`, `.vtx` | A drawing, or a stencil for a `.vsx`: pages, shapes, masters, styles, connections, text, pictures and every section's cells with their formulas. What is left out is counted. | No. Save writes a file of another type. | None | Open only | Vectors composed for as tests of the reader (`integration-tests/crates/vdx`), command tests, a fuzz target and Kani proofs. No other reader has been compared. |
| Older binary | `.vsd`, `.vss`, `.vst` | No | No | None | None | None |
| Web drawing | `.vdw` | No | No | None | None | None |
| CAD | `.dxf`, `.dwg` | No | No | None | None | None |
| Pictures | `.svg`, `.svgz`, `.emf`, `.wmf`, `.pdf`, `.xps`, `.png`, `.jpg`, `.gif`, `.tif`, `.bmp` | An SVG or SVGZ file opens as a drawing that holds it as one picture. EMF, EMF+, WMF, PNG, JPEG and BMP pictures inside a drawing are drawn. | A page exports as SVG, PNG or PDF. | None | Partial | Tests built in code, pixel tests by record class in `crates/render`, a fuzz test and timed hostile tests. No real picture file is read by a test. |
| Web page | `.html` | No | Every page, or the pages asked for, as one file of inline SVG with links and a table of shape data. | None | Export only | `integration-tests/crates/engine/it/io/export/html_export.rs`. |
| Presentation | `.pptx` | No | A wide slide for each page that is not a background: the page's name as its title and the page as a picture with its alt text. Shapes cannot be edited. | None | Export only | The vectors, read back by DiaCraft's own package and XML readers. The decks are checked against the published schemas and converted by LibreOffice. |
| Other diagram formats | Lucidchart export, Gliffy, Dia, PlantUML; objects embedded in office documents | No | No | None | None | None |

## Which format a save writes

- A drawing with no file saves as `.diacraft`.
- A drawing opened from a VSDX or an OpenDocument file saves in that file's format.
- A drawing opened from any other type has no file. Its Save asks for a name, and offers `<stem>.drawio` for a draw.io file.
- Save As and `convert` write any type the table saves. A drawing saved across the VSDX and OpenDocument formats is written by
  the model writer of the target.
- An `.odg` save is refused for memory from about 250,000 top-level shapes after one whole-drawing edit. Shapes with detailed
  outlines reach the limit much sooner: a garden opened from an `.odg` file, above about 134 plants of Curly Endive
  ([gaps](gaps.md) F226). Save As writes such a drawing as a `.diacraft` file.

## Connector labels

How a connector's label moves and turns when a connected shape moves, in each kind of drawing.

- **A connector drawn in DiaCraft.** Its label starts halfway along the path. A moved label keeps its fraction of the path and
  its distance to the side. A turned label keeps its angle on the page. Both survive a save and a reopen of a `.diacraft` file.
- **draw.io.** Ordinary labels stay horizontal. A rotated label keeps its angle on the page. A label within 3 degrees of its
  line is laid along the line and follows it. A label placed off centre follows the route.
- **VSDX.** DiaCraft keeps the label's angle formula or its nonzero local angle. A numeric angle turns with the connector's
  frame. Rerouting sets a label with the default angle upright.
- **`.odg`.** A label on an untransformed connector on the page reads horizontally to the right. A label on a symmetric bend
  can be kept left or right of centre by padding on one side. LibreOffice Draw keeps the text editable on the connector.

## VSDX label on a retained bend

VSDX Save As keeps the direction and size of an off-centre label on a DiaCraft bend glued at both ends. The label must follow
the line between the ends with no local turn and use the standard size and pin formulas. A label with its own sizing, pin or
rotation formulas keeps them. This was measured on four variants of such a label.

## Text-run colour in an existing ODG

- Save As of an unedited `.odg` copies every entry but `meta.xml`, which takes the time of the save.
- An edit of another shape's label keeps a text run's colour formula, such as `RGB(18,52,86)`, in the file.
- An edit of the text that owns such a formula keeps the formula too, in Save and in Save As.
- A `.diacraft` drawing keeps the formula, and so does an `.odg` written from it. The `.odg` holds the displayed colour for other
  programs and the formula in DiaCraft's data.

## Line and fill colours in an existing ODG

- Save As of an unchanged drawing copies every entry but `meta.xml`, which takes the time of the save.
- On reopen, each line, fill and text colour formula is kept.
- A colour another program changed replaces only that cell's formula. The other formulas stay.

## Org chart style families

The twelve families of the Org Chart tab are cells of each position. DiaCraft's own readers and writers give these results
(`org_style.rs` and `orgchart_files.rs` in `integration-tests/crates/engine/it/draw/relayout/`); no other program has opened these files.

| Format | What a family keeps | What it does not keep |
|---|---|---|
| `.diacraft` and VSDX | Geometry with its formulas, gradient stops, line, shadow, text block, text colour, size and alignment, the user rows and the picture. A family can be changed or taken off after a reopen. | None found |
| `.odg` written from the model | The same look for all twelve families, the people, the links and the pictures. A position that is one shape with a picture keeps its words in the picture. | None found |
| `.odg` opened from a file and saved into it | The default look, each family put on a chart or changed to another, and a chart laid out again. | A position's picture added, changed or deleted. The save is refused in words, and the file stays as it was. |

## Excalidraw scenes

`.excalidraw` scenes open as drawings ([mapping](scene-json-import.md)). One page of a drawing saves as a scene by Save As, Save,
Export, `file.save_as`, `file.export`, and the command line's `convert` and `export` (`--page N`). `.excalidraw.png` and
`.excalidraw.svg` are pictures of the page with the scene inside them. **Copy as Excalidraw** and **Copy Page as Excalidraw** put
the same scene on the clipboard. Holds the mapping.

| Part of a page | What the scene holds |
|---|---|
| Rectangles, ellipses, diamonds | The same kinds of element, with their place, turn, corner radius, line, fill and transparency |
| Any other outline | A line for each figure, curves within a quarter of a pixel, in a group; a hole is filled (counted) |
| Connectors and lines | An arrow or a line through the route's points, with the nearest of the editor's 14 line ends; glue to a box, a picture or a text |
| Text | Bound to its box or its arrow when it stands there, and free in a group otherwise; its first size, colour and font (a font the editor lacks is saved as Liberation Sans, counted) |
| Pictures | PNG, JPEG, GIF, WebP, BMP and SVG with their flip and crop; any other as a grey rectangle (counted) |
| Groups, links, locks | Nested groups, the first web or email link, and the lock against selection |
| Background pages | One colour is the scene's background colour; any other is written behind the page, locked |
| Not in the file, said once | Formulas, master shapes, shape data and layers; also line jumps, sizes of line ends, the drawing scale, page size, print setup, comments, macros and properties |
| Counted when left out or changed | Other pages, shapes on hidden layers, patterns, gradients, effects, text formats, fields, some glue, containers, other links and protections, and lines past 75,000 pixels |

A scene that DiaCraft opened and saves again keeps each element's `id` and `seed`. [Gaps](gaps.md) says what is missing.

## Cell order of a VSDX file

A VSDX save keeps the order of the `Cell` elements it read, in every sheet and row, on both writers. The order travels through
`.diacraft`. A cell DiaCraft adds takes the order of the reference app's own files: the ten transform cells first, a row in the
order of its section. Whether the reference app lays such a file out as the original is unverified until research opens one.
