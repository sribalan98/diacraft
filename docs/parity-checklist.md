# Parity checklist

> **Last reviewed:** 2026-12-13

The target is the reference app's desktop edition. The reference app was never taken apart. What it does comes from public documentation and public sample files. The files DiaCraft writes are tested by opening them in the reference app, LibreOffice Draw and draw.io.

This page is the backlog. It has one row for each row of the feature inventories in `/` (`inventory-*.md`), with the inventory's area, feature name and priority. Each row is scored by what the code does on the date above.

**How a row is scored.**

* **D** (done): an engine command does what the row's grade says. For a feature a person uses in the window, a window control or a key sends it. A dialog or a second key that is only another way to the same function may be missing; a part of the behaviour the grade names may not.
* **P** (partial): part of it. [`parity-evidence.md`](parity-evidence.md) says what is missing: the window does not send the engine's command (engine only), the engine lacks the behaviour of a window control, or a named part of the behaviour is absent.
* **M** (missing): otherwise. A P2 row is M unless the evidence page says more.
* Drawing what an opened file holds (themes, background pages, layers, pictures) belongs to the viewer and is not a row. A row that asks for the act (apply a theme, assign a layer, insert a picture) is scored on that act.
* Scores err low. A row is D only for what is there and works, not for a menu item that exists.
* **Out of scope by policy** ([roadmap](../ROADMAP.md#out-of-scope-by-policy)): running VBA, the Visual Basic editor, recording VBA macros and COM add-ins stay M and are not planned. A file's VBA project is kept and never run.

**Numbers.** D counts 1, P a half and M 0. A P0 row weighs 3, a P1 row 2 and a P2 row 1. The counts and percentages below are **measured**: `cargo xtask parity` computes them from the rows. Each D, P or M is **estimated**: a reading of the command registry, the window's source and tests, and the docs, not a test of each row. [`parity-evidence.md`](parity-evidence.md) gives the evidence for the rows scored D or P.

**What some rows cover.**

* The Common diagram formats row covers draw.io files: opening them, compressed or not, and saving and exporting them, as files and inside SVG and PNG pictures. [`file-format-parity.md`](file-format-parity.md) gives the detail.
* The same row covers DOT, GraphML, BPMN 2.0 and Mermaid imports, which open as editable shapes and glued connectors. The feature inventories have no row for them.
* Scene JSON import counts in that row too, as partial support, and changes no score. Its mapping and what is left are in [the evidence](parity-evidence.md#scene-json-import).
* DiaCraft's own UML, BPMN, network and database stencils give shapes to the rows under Diagram kinds: UML, Networks and cloud, and Database diagrams, and to the BPMN rows under Flowcharts. A stencil alone makes none of those rows done. No row names C4.

What comes next, and in which order, is on the [roadmap](../ROADMAP.md#next-releases).

<!-- SUMMARY -->
**Weighted breadth parity: 60%** over 978 features.

| Priority | Features | Done | Partial | Missing | Parity |
|---|---|---|---|---|---|
| P0 | 56 | 55 | 1 | 0 | 99% |
| P1 | 296 | 186 | 88 | 22 | 78% |
| P2 | 626 | 136 | 143 | 347 | 33% |

| Area | Parity |
|---|---|
| Document | 82% |
| Shapes | 83% |
| Connectors | 63% |
| ShapeSheet | 53% |
| Styling | 84% |
| Diagram kinds | 48% |
| Data | 63% |
| Process | 41% |
| Automation | 12% |
| Review | 46% |
| Backstage | 35% |
| Cloud | 0% |

Open P0 items: Automatic reroute on moving shapes.

## Rows

### Document: Pages and page tabs

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Add a page from the page tabs | P1 | D |
| Document | Insert a page with chosen properties | P1 | D |
| Document | Delete a page | P1 | D |
| Document | Rename a page | P1 | D |
| Document | Reorder pages by dragging a tab | P1 | D |
| Document | Reorder pages with renumbering | P1 | D |
| Document | Duplicate a page | P1 | D |
| Document | Move between pages | P1 | D |
| Document | Drag shapes to another page tab | P1 | M |
| Document | Copy shapes between pages and files | P1 | P |

### Document: Background pages

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Create a background page | P1 | D |
| Document | Turn a foreground page into a background | P2 | D |
| Document | Assign a background to a page | P1 | D |
| Document | Background shapes are read-only from the foreground | P1 | D |
| Document | Backgrounds gallery | P1 | P |
| Document | Borders and Titles gallery | P1 | P |
| Document | New page shares the latest background | P2 | M |
| Document | Shared background takes the largest page size | P2 | P |
| Document | Watermark on a background page | P2 | M |
| Document | Theme on a border page reaches its drawing page | P2 | M |

### Document: Page setup and drawing scale

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Page size independent of printer paper | P1 | D |
| Document | Page size presets and custom size | P0 | D |
| Document | Page orientation | P0 | D |
| Document | Auto Size extends the page | P0 | D |
| Document | Fit page to drawing | P1 | D |
| Document | Resize the page by dragging its edge | P1 | D |
| Document | Drawing scale presets and custom ratio | P1 | D |
| Document | Measurement units per page | P1 | D |
| Document | Page rotation by handle | P2 | M |
| Document | View as Horizontal and View as Vertical | P2 | M |
| Document | Center the drawing on the page | P2 | M |

### Document: Grid, rulers, guides and snapping

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Show or hide the grid | P0 | D |
| Document | Variable grid density | P1 | D |
| Document | Fixed grid spacing | P2 | D |
| Document | Grid origin | P2 | P |
| Document | Show or hide rulers | P1 | D |
| Document | Ruler position markers | P2 | M |
| Document | Ruler subdivisions | P2 | D |
| Document | Ruler zero point | P2 | P |
| Document | Show or hide guides | P1 | D |
| Document | Create and delete guides | P1 | D |
| Document | Guide points | P2 | D |
| Document | Glue shapes to guides | P1 | D |
| Document | Snap on or off | P0 | D |
| Document | Choice of snap targets | P1 | D |
| Document | Snap strength | P2 | D |
| Document | Shape extension lines | P2 | D |
| Document | Isometric angle lines | P2 | D |
| Document | Page breaks shown on the page | P1 | D |

### Document: Layers

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Create, rename and delete layers | P1 | D |
| Document | Assign shapes to layers | P1 | D |
| Document | Active layers | P1 | D |
| Document | Layer visibility | P1 | D |
| Document | Layer printing | P1 | D |
| Document | Layer lock | P1 | D |
| Document | Layer snap and glue | P2 | D |
| Document | Layer colour and transparency | P2 | D |
| Document | Remove unreferenced layers | P2 | D |
| Document | Layers come with shapes | P2 | M |

### Document: Viewing and windows

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Scroll and zoom with the wheel | P0 | D |
| Document | Zoom controls and keys | P0 | D |
| Document | Zoom and pan by Ctrl+Shift | P1 | D |
| Document | Pan & Zoom window | P1 | P |
| Document | Touch pinch and drag | P2 | D |
| Document | Task panes show, hide and float | P1 | D |
| Document | New window on the same drawing | P2 | D |
| Document | Arrange, cascade and switch windows | P2 | M |
| Document | Right-to-left view direction | P2 | M |
| Document | Drawing Explorer window | P2 | D |

### Document: Undo and protection

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Multi-level undo and redo | P0 | D |
| Document | Protect Document | P2 | M |

### Document: Printing

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Print a drawing | P0 |D |
| Document | Print range | P1 |D |
| Document | Fit current view to one sheet | P2 | M |
| Document | Print preview | P1 |P |
| Document | Tiling across sheets | P1 |D |
| Document | Print zoom Adjust to | P1 |P |
| Document | Print zoom Fit to sheets | P1 |P |
| Document | Printer paper size and orientation | P1 |D |
| Document | Print margins and centring | P2 |P |
| Document | Print gridlines | P2 | M |
| Document | Printed headers and footers | P1 | D |
| Document | Print without the background | P2 | M |
| Document | Non-printing shapes | P2 |P |
| Document | Background printing | P2 |P |

### Shapes: Shapes window and stencils

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | [Shapes window with stacked stencils](ui-parity.md#stencil-gallery) | P0 | D |
| Shapes | Drag a master onto the page | P0 | D |
| Shapes | Insert a selected master by keyboard | P2 | D |
| Shapes | Stamp tool | P2 | M |
| Shapes | Minimize the Shapes window | P1 | D |
| Shapes | Open a stencil from More Shapes | P0 | D |
| Shapes | Close and reorder stencils | P1 | D |
| Shapes | Search for shapes | P1 | D |
| Shapes | Shape search options | P2 | P |
| Shapes | Search result becomes a document master | P2 | M |
| Shapes | Online shape search and download | P2 | M |
| Shapes | Quick Shapes | P1 | D |
| Shapes | My Shapes folder and Favorites | P1 | P |
| Shapes | Stencil view modes | P2 | M |

### Shapes: Masters and custom stencils

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Create a custom stencil | P1 | P |
| Shapes | Edit a stencil | P1 | P |
| Shapes | Add a master by dragging a shape to a stencil | P1 | P |
| Shapes | Edit a master | P1 | P |
| Shapes | Instances inherit from their master | P0 | D |
| Shapes | Rename and delete masters | P1 | P |
| Shapes | Edit a master's icon | P2 | M |
| Shapes | Document stencil | P1 | P |
| Shapes | Master Explorer | P2 | M |
| Shapes | Drop shape resizes to the drawing scale | P1 | D |
| Shapes | Share a stencil file | P2 | M |

### Shapes: Selecting shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Select a shape by clicking | P0 | D |
| Shapes | Add to and remove from a selection | P0 | D |
| Shapes | Primary shape in a multiple selection | P1 | D |
| Shapes | Area selection | P0 | D |
| Shapes | Lasso selection | P1 | D |
| Shapes | Select partly enclosed shapes | P2 | D |
| Shapes | Select all | P0 | D |
| Shapes | Select by Type | P1 | D |
| Shapes | Clear the selection | P0 | D |
| Shapes | Keyboard focus and selection | P1 | M |

### Shapes: Moving, sizing and turning shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Move by dragging | P0 | D |
| Shapes | Nudge with arrow keys | P1 | D |
| Shapes | Move Shapes by distance | P2 | D |
| Shapes | Resize with handles | P0 | D |
| Shapes | Resize a 1-D shape by its endpoints | P0 | D |
| Shapes | Size & Position window | P1 | D |
| Shapes | Units and arithmetic in Size & Position | P1 | D |
| Shapes | Pin position | P1 | D |
| Shapes | Rotate by handle | P1 | D |
| Shapes | Rotate by typed angle | P1 | D |
| Shapes | Rotate 90 and flip | P1 | D |
| Shapes | Rotate or flip a whole diagram | P2 | D |
| Shapes | Duplicate by Ctrl-drag | P1 | D |
| Shapes | Cut, copy and paste | P0 | D |
| Shapes | Duplicate command | P1 | D |
| Shapes | Paste as hyperlink | P2 | P |
| Shapes | Paste Special | P1 | D |
| Shapes | Delete | P0 | D |
| Shapes | Change Shape | P1 | D |
| Shapes | Control handles | P1 | D |
| Shapes | Shape-specific menu commands | P1 | D |
| Shapes | Mini toolbar on right-click | P1 | D |
| Shapes | Touch tap sequence | P2 | D |
| Shapes | Touch to add shapes | P2 | D |
| Shapes | Live preview from galleries | P1 | D |

### Shapes: Arrange

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Align shapes | P0 | D |
| Shapes | Auto Align | P1 | D |
| Shapes | Auto Align and Space | P1 | D |
| Shapes | Auto Space and Spacing Options | P1 | D |
| Shapes | Distribute shapes | P1 | D |
| Shapes | Distribute with guides | P2 | D |
| Shapes | Array shapes | P2 | D |
| Shapes | Move off Page Breaks | P2 | D |
| Shapes | Dynamic grid | P1 | D |
| Shapes | Bring to front and send to back | P0 | D |
| Shapes | Bring forward and send backward | P1 | D |
| Shapes | Group and ungroup | P0 | D |
| Shapes | Add to and remove from a group | P1 | D |
| Shapes | Nested groups | P1 | D |
| Shapes | Convert to Group | P2 | D |
| Shapes | Select a shape inside a group | P1 | D |
| Shapes | Group behaviour settings | P2 | D |

### Shapes: Drawing tools and geometry

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Rectangle and ellipse tools | P1 | D |
| Shapes | Line tool | P1 | D |
| Shapes | Build a shape from segments | P1 | D |
| Shapes | Pencil tool | P1 | D |
| Shapes | Arc tool | P1 | D |
| Shapes | Freeform tool | P1 | D |
| Shapes | Edit vertices | P1 | D |
| Shapes | Close a path into a filled shape | P1 | D |
| Shapes | 1-D and 2-D shape behaviour | P0 | D |
| Shapes | Union | P1 | D |
| Shapes | Combine | P1 | D |
| Shapes | Fragment | P1 | D |
| Shapes | Intersect | P1 | D |
| Shapes | Subtract | P1 | D |
| Shapes | Join | P2 | D |
| Shapes | Trim | P2 | D |
| Shapes | Offset | P2 | D |
| Shapes | Fit Curve | P2 | D |
| Shapes | Update Alignment Box | P2 | D |
| Shapes | Corner rounding | P1 | D |
| Shapes | Measure tool shapes | P2 | D |
| Shapes | Dimension shapes | P2 | D |

### Shapes: Shape properties

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Shape protection locks | P1 | P |
| Shapes | Lock from selection | P2 | M |
| Shapes | Double-click action | P2 | M |
| Shapes | Name a shape | P2 | M |
| Shapes | ScreenTip on a shape | P1 | D |
| Shapes | Hyperlinks on a shape | P1 | D |
| Shapes | Follow a hyperlink | P1 | D |
| Shapes | Embed an object from another program | P2 | M |

### Shapes: Text

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Type text on a selected shape | P0 | D |
| Shapes | Double-click to edit text | P0 | D |
| Shapes | Auto zoom while editing small text | P1 | M |
| Shapes | Text tool and text boxes | P0 | D |
| Shapes | Vertical text box | P2 | P |
| Shapes | Text Block tool | P1 | D |
| Shapes | Rotate text | P1 | D |
| Shapes | Font and size | P0 | D |
| Shapes | Font colour | P0 | D |
| Shapes | Bold, italic and underline | P0 | D |
| Shapes | Double underline | P2 | M |
| Shapes | Strikethrough | P2 | D |
| Shapes | Case changes | P1 | D |
| Shapes | Subscript and superscript | P1 | D |
| Shapes | Font width scale | P2 | D |
| Shapes | Overline | P2 | M |
| Shapes | Horizontal paragraph alignment | P0 | D |
| Shapes | Vertical text alignment | P1 | D |
| Shapes | Indents and paragraph spacing | P1 | P |
| Shapes | Text ruler | P1 | M |
| Shapes | Bulleted lists | P1 | D |
| Shapes | Tab stops | P1 | P |
| Shapes | Text block margins and text background | P2 | P |
| Shapes | Right-to-left text direction | P2 | D |
| Shapes | Text fields | P1 | P |
| Shapes | Insert symbol | P2 | D |
| Shapes | Equation Editor object | P2 | M |
| Shapes | Find text | P1 | P |
| Shapes | Replace text | P1 | P |

Text fields stay partial. The round-trip test [`odg_fields_across.rs`](../integration-tests/crates/engine/it/io/formats/odgfile/odg_fields_across.rs) checks the date, clock and field formats through VSDX and two ODG saves. It also checks that a changed paragraph alignment is reported.

### Shapes: Callouts and containers

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Add a callout | P1 | P |
| Shapes | Callout follows its shape | P1 | D |
| Shapes | Callout shapes from stencils | P2 | M |
| Shapes | Add a container | P1 | D |
| Shapes | Container membership by drop | P1 | D |
| Shapes | Members move, copy and delete with the container | P1 | D |
| Shapes | Attach a shape to a container edge | P2 | P |
| Shapes | Container style and margins | P1 | D |
| Shapes | Container fit and auto resize | P1 | D |
| Shapes | Lock a container | P2 | D |
| Shapes | Disband a container | P1 | D |
| Shapes | Select container contents | P2 | D |
| Shapes | Connect to a container | P2 | P |
| Shapes | Container heading position | P2 | P |
| Shapes | List shapes | P2 | M |

The partial grade for Container heading position covers the two OpenDocument heading directions and the text area in standard markup. The text size sits on the spans' named text style. In LibreOffice Draw, all four titles of the two test drawings read on one line inside the strip, in the intended direction, and each title can be edited on its own.

### Shapes: Pictures and inserted objects

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Insert a picture from file | P1 | P |
| Shapes | Stock images, icons and online pictures | P2 | M |
| Shapes | Move, resize and format a picture | P1 | D |
| Shapes | Crop a picture | P1 | M |
| Shapes | Picture brightness and contrast | P2 | M |
| Shapes | Picture image controls | P2 | M |
| Shapes | Picture AutoBalance | P2 | M |
| Shapes | Compress pictures | P2 | M |
| Shapes | Insert a chart | P2 | M |
| Shapes | Tables from shapes | P2 | M |
| Shapes | Insert a CAD drawing | P2 | M |

### Connectors: Drawing connectors

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Connector tool | P0 | D |
| Connectors | Connect Shapes command | P1 | P |
| Connectors | AutoConnect arrows and flyout | P0 | D |
| Connectors | AutoConnect drag to an existing shape | P1 | D |
| Connectors | Drop a master on an AutoConnect arrow | P1 | D |
| Connectors | AutoConnect toggle at two levels | P1 | P |
| Connectors | Which shapes the AutoConnect flyout offers | P2 | P |
| Connectors | Alternative connector shapes | P2 | M |
| Connectors | Connector control on the Insert tab | P2 | M |

### Connectors: Glue and connection points

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Point-to-point glue | P0 | D |
| Connectors | Shape-to-shape glue | P0 | D |
| Connectors | Mixed glue on one connector | P1 | D |
| Connectors | Glue master switch and targets | P1 | P |
| Connectors | Glued and unglued end markers | P1 | D |
| Connectors | Unglue one end by dragging | P0 | D |
| Connectors | Unglue both ends with an arrow key | P2 | M |
| Connectors | Connector to connector | P2 | P |
| Connectors | Show connection points | P1 | P |
| Connectors | Add, move and delete connection points | P1 | M |
| Connectors | Inward, outward and both point types | P2 | M |
| Connectors | Glue to the shape outline or its alignment box | P2 | M |
| Connectors | Which side a shape-glued 1-D shape takes | P2 | M |

### Connectors: Routing

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Right-angle connectors | P0 | D |
| Connectors | Straight connectors | P1 | P |
| Connectors | Curved connectors | P1 | P |
| Connectors | Default connector type for a page | P1 | D |
| Connectors | Routing style per page and connector | P1 | P |
| Connectors | Automatic reroute on moving shapes | P0 | P |
| Connectors | Route around placeable shapes | P1 | P |
| Connectors | Reset Connector | P1 | D |
| Connectors | Edit a connector path by hand | P0 | D |
| Connectors | Reverse Ends | P1 | D |
| Connectors | Connector splits when a shape drops on it | P1 | P |
| Connectors | Healing a connector when a shape is deleted | P1 | M |
| Connectors | Move shapes away on drop | P2 | M |
| Connectors | Page spacing for routing | P2 | P |

For Automatic reroute on moving shapes, a generated VSDX test file moves a glued target and reopens the drawing. A local text angle follows the connector, a page-relative formula keeps the page angle, and a bare zero turns upright. A Kani proof covers which imported angle cells reach the automatic angle rule, for every finite pair of angles and all four flips. [Format evidence](file-format-parity.md#connector-labels)

On VSDX export, a label moved off a kept bend keeps its baseline and text-block offset as the glued target moves, in two trials on Windows. A test covers Save As and reopen, and a Kani proof covers the export selector over eight varied cells. [Measurements and scope](file-format-parity.md#vsdx-label-on-a-retained-bend)

### Connectors: Line jumps

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Show line jumps | P1 | P |
| Connectors | Line jump style | P2 | P |
| Connectors | Which connector carries the jump | P2 | P |
| Connectors | Line jump size | P2 | D |
| Connectors | Line jump direction on a connector | P2 | P |

### Connectors: Connector text

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Text on a connector | P0 | D |
| Connectors | Move connector text along the line | P1 | P |
| Connectors | Save a custom connector | P2 | M |
| Connectors | Connector tool uses the selected master | P1 | M |

### Connectors: Automatic layout

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Re-Layout Page | P1 | P |
| Connectors | Layout placement, flip and spacing options | P2 | P |
| Connectors | Layout on a selection | P1 | M |
| Connectors | Exclude a shape from layout | P2 | M |
| Connectors | Avoid Page Breaks option | P2 | D |

### ShapeSheet: Opening a sheet

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Open the sheet of a shape, page or document | P1 | D |
| ShapeSheet | Sheets of other objects | P2 | P |
| ShapeSheet | Run in developer mode | P2 | M |
| ShapeSheet | Sheet stays on the object it opened with | P2 | D |
| ShapeSheet | Open each sheet in the same window | P2 | M |

### ShapeSheet: Reading a sheet

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Sections, rows and cells in a sheet window | P1 | P |
| ShapeSheet | Drawing and sheet update together | P2 | D |
| ShapeSheet | Selecting a vertex cell marks it on the drawing | P2 | M |
| ShapeSheet | Show formulas or values | P1 | D |
| ShapeSheet | Local and inherited cell colours | P2 | D |
| ShapeSheet | Error values in cells | P2 | D |
| ShapeSheet | Move around a sheet with the keyboard | P2 | P |
| ShapeSheet | Show or hide sections | P2 | D |
| ShapeSheet | Collapse or expand a section | P2 | D |

### ShapeSheet: Editing formulas

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Edit in the cell or the formula bar | P1 | D |
| ShapeSheet | Type a new formula | P1 | D |
| ShapeSheet | Empty formula returns to inheriting | P1 | D |
| ShapeSheet | Reference a cell by clicking it | P2 | M |
| ShapeSheet | Copy a formula between cells | P2 | D |
| ShapeSheet | Formula AutoComplete | P2 | M |
| ShapeSheet | Edit a long formula in a larger editor | P2 | D |
| ShapeSheet | Insert a function from a list | P2 | M |
| ShapeSheet | Insert a cell name from a list | P2 | M |

### ShapeSheet: Sections and rows

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Insert a section | P2 | D |
| ShapeSheet | Delete a section | P2 | D |
| ShapeSheet | Insert a row | P2 | D |
| ShapeSheet | Delete a row | P2 | D |
| ShapeSheet | Change a row's type | P2 | M |
| ShapeSheet | Expand a row | P2 | M |
| ShapeSheet | Row commands for shape data, hyperlinks and actions | P2 | D |

### ShapeSheet: Tracing formulas

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Formula Tracing window | P2 | M |
| ShapeSheet | Trace dependent cells | P2 | M |
| ShapeSheet | Trace precedent cells | P2 | M |
| ShapeSheet | Go to a traced cell | P2 | M |
| ShapeSheet | Trace back and forward | P2 | M |

### ShapeSheet: Style Explorer

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Style Explorer window | P2 | M |
| ShapeSheet | Show which cells inherit from a style | P2 | M |
| ShapeSheet | Show which style a cell inherits from | P2 | M |

### ShapeSheet: Action tags and shape identity

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Action tags on a shape | P2 | M |
| ShapeSheet | Turn action tags on or off | P2 | M |
| ShapeSheet | Show a shape's ID | P2 | M |

### Styling: Themes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Apply a theme | P0 | D |
| Styling | Apply a theme to one page or all | P1 | D |
| Styling | Remove a theme | P1 | D |
| Styling | Apply theme to new shapes | P1 | D |
| Styling | Stop a theme reaching a shape | P1 | D |
| Styling | Standard colours stay put | P1 | D |
| Styling | Theme variants | P1 | D |
| Styling | Swap a theme's colours | P1 | P |
| Styling | Swap a theme's effects | P2 | D |
| Styling | Swap a theme's connector style | P2 | D |
| Styling | Theme embellishment | P2 | P |
| Styling | Custom theme colours | P2 | D |
| Styling | Text stays visible against a dark background | P2 | M |
| Styling | Theme background colour | P2 | M |

### Styling: Quick Styles and format copying

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Apply a Quick Style | P1 | D |
| Styling | Format Painter | P1 | D |
| Styling | Format Painter on many shapes | P1 | D |

### Styling: Fill

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Fill colour | P0 | D |
| Styling | Custom colours by RGB or hex | P1 | D |
| Styling | Fill transparency | P1 | D |
| Styling | Gradient fill | P1 | D |
| Styling | Gradient rotates with the shape | P2 | D |
| Styling | Pattern fill | P1 | D |
| Styling | Custom fill, line and line-end patterns | P2 | P |
| Styling | Color Palette dialog | P2 | M |

### Styling: Line

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Line colour | P0 | D |
| Styling | Line weight | P0 | D |
| Styling | Line dash style | P1 | D |
| Styling | Arrowheads on lines | P0 | D |
| Styling | Line cap | P2 | D |
| Styling | Compound line | P2 | D |
| Styling | Line transparency | P1 | D |
| Styling | Gradient line | P2 | D |
| Styling | Format ink | P2 | M |

### Styling: Effects

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Format Shape pane with live preview | P1 | D |
| Styling | Drop shadow | P1 | D |
| Styling | Page shadow offset | P2 | M |
| Styling | Reflection | P2 | P |
| Styling | Glow | P2 | P |
| Styling | Soft edges | P2 | P |
| Styling | Bevel | P2 | P |
| Styling | 3-D rotation | P2 | P |
| Styling | Hand-drawn themes and sketch effect | P2 | P |

### Styling: Named styles

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Apply a named style | P2 | M |
| Styling | Define a named style | P2 | M |

### Diagram kinds: Starting from a template

The File view's `New` setup can finish with an editable template page. The rows of organization charts made from a data file record the completed employee import.

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Start a drawing from a template | P0 | D |
| Diagram kinds | Template opens its stencils | P0 | D |
| Diagram kinds | Template sets page scale, size and orientation | P1 | D |
| Diagram kinds | Choose metric or US units when starting | P1 | D |
| Diagram kinds | Browse templates by category | P1 | P |
| Diagram kinds | Search for a template | P1 | D |
| Diagram kinds | Template adds its own ribbon tab | P1 | M |
| Diagram kinds | Starter diagrams beside the blank template | P2 | M |
| Diagram kinds | Sample diagrams for the common kinds | P2 | D |
| Diagram kinds | Save a drawing as a custom template | P1 | P |
| Diagram kinds | Start a drawing from a custom template | P1 | P |
| Diagram kinds | Partner-created templates and diagrams | P2 | M |

### Diagram kinds: Flowcharts

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Flowchart template | P0 | D |
| Diagram kinds | Off-page reference links two pages | P1 | M |
| Diagram kinds | Number Shapes | P2 | M |
| Diagram kinds | Cross-Functional Flowchart template | P1 | D |
| Diagram kinds | Swimlane orientation | P1 | D |
| Diagram kinds | Insert a swimlane | P1 | D |
| Diagram kinds | Swimlane holds its shapes | P1 | D |
| Diagram kinds | Move and resize swimlanes | P1 | P |
| Diagram kinds | Swimlane label text and direction | P1 | D |
| Diagram kinds | Phase separators | P1 | D |
| Diagram kinds | Work Flow Diagram template | P2 | D |
| Diagram kinds | BPMN Diagram template | P1 | P |
| Diagram kinds | BPMN shape variants by right-click | P1 | P |
| Diagram kinds | BPMN connector types | P1 | P |
| Diagram kinds | BPMN refuses non-standard styling | P2 | P |
| Diagram kinds | BPMN workflow starter templates | P2 | M |
| Diagram kinds | SDL Diagram template | P2 | D |
| Diagram kinds | IDEF0 Diagram template | P2 | D |
| Diagram kinds | IDEF0 title block and activity boxes | P2 | M |
| Diagram kinds | IDEF0 arrow join, fork, branch and tunnel | P2 | M |
| Diagram kinds | IDEF0 node trees | P2 | M |
| Diagram kinds | Microsoft SharePoint Workflow template | P2 | M |

### Diagram kinds: Process methods

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Audit Diagram template | P2 | P |
| Diagram kinds | Event-driven Process Chain template | P2 | P |
| Diagram kinds | Fault Tree Analysis template | P2 | P |
| Diagram kinds | ITIL Diagram template | P2 | M |
| Diagram kinds | Six Sigma Diagram template | P2 | P |
| Diagram kinds | House of Quality matrix | P2 | P |
| Diagram kinds | TQM Diagram template | P2 | P |
| Diagram kinds | Value Stream Map template | P2 | P |
| Diagram kinds | Cause and Effect Diagram template | P2 | P |

### Diagram kinds: Schedules

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Calendar template | P1 | P |
| Diagram kinds | Generate a month or day calendar with dates | P1 | D |
| Diagram kinds | Generate a week or multi-week calendar | P2 | D |
| Diagram kinds | Generate a year calendar | P2 | D |
| Diagram kinds | Calendar appointment shapes | P2 | P |
| Diagram kinds | Calendar multi-day events | P2 | P |
| Diagram kinds | Calendar day markers and text | P2 | D |
| Diagram kinds | Thumbnail month shape | P2 | D |
| Diagram kinds | Timeline template | P1 | P |
| Diagram kinds | Timeline bar with dates and scale | P1 | D |
| Diagram kinds | Timeline date formats and markings | P2 | P |
| Diagram kinds | Timeline milestones | P1 | D |
| Diagram kinds | Timeline intervals | P1 | D |
| Diagram kinds | Timeline text moves off the bar with a bracket | P2 | P |
| Diagram kinds | Today marker and elapsed time update themselves | P2 | P |
| Diagram kinds | Expanded timeline | P2 | P |
| Diagram kinds | Synchronized milestones and intervals | P2 | P |
| Diagram kinds | Change timeline, milestone and interval style | P2 | D |
| Diagram kinds | Import a Project file into a timeline | P2 | M |
| Diagram kinds | Export a timeline to a Project file | P2 | M |
| Diagram kinds | Gantt Chart template | P1 | P |
| Diagram kinds | Gantt timescale range and units | P2 | D |
| Diagram kinds | Gantt task rows and durations | P1 | D |
| Diagram kinds | Gantt milestones as zero-length tasks | P2 | D |
| Diagram kinds | Gantt summary tasks by indent | P2 | P |
| Diagram kinds | Gantt task dependencies | P1 | D |
| Diagram kinds | Gantt percent complete | P2 | P |
| Diagram kinds | Gantt bar and marker styles | P2 | M |
| Diagram kinds | Gantt data columns | P2 | P |
| Diagram kinds | Gantt working time | P2 | P |
| Diagram kinds | Gantt timescale navigation | P2 | D |
| Diagram kinds | Gantt frame and timescale width | P2 | P |
| Diagram kinds | Build a Gantt chart from a data file | P2 | M |
| Diagram kinds | PERT Chart template | P2 | P |
| Diagram kinds | PERT hierarchical summary shape | P2 | D |

### Diagram kinds: Organization charts

Eleven families of org chart shapes give each position kind as a group, with a team frame, title blocks and three reporting lines. Change Style moves a chart to another family, also on a page with no position, and opens its stencil. Each position keeps its centre, in one undo step. With Apply Automatic Layouts to Shape Styles checked, as it is at the start, a second step lays the chart out again.

Change Position Type turns one position into another kind. A position may be a group of members. The layout, the links, Insert Picture on the group's frame member, the style families and the wizard work on it, and the commands take a member's ID. In the window, the first click selects the group and a second click its member. The Org Chart tab and the right-click menu serve the position either way.

The employee wizard imports CSV, TSV and XLSX records by column index and glues a connector for each supervisor link. Its fields are the employee key, the supervisor, the shown name and title, and other stored properties. Other data sources, pictures and manual pagination are not built.

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Organization Chart template | P1 | D |
| Diagram kinds | Drop a shape on its manager | P1 | P |
| Diagram kinds | Change a position's type | P2 | D |
| Diagram kinds | Org chart layout for a whole chart | P1 | P |
| Diagram kinds | Arrange one manager's subordinates | P1 | P |
| Diagram kinds | Re-layout an org chart | P1 | D |
| Diagram kinds | Fit an org chart to the page | P2 | M |
| Diagram kinds | Org chart spacing | P2 | M |
| Diagram kinds | Show or hide subordinates | P2 | M |
| Diagram kinds | Move a report left or right | P2 | M |
| Diagram kinds | Org chart shape styles | P2 | P |
| Diagram kinds | Org chart families of position shapes | P2 | D |
| Diagram kinds | Org chart shape size controls | P2 | M |
| Diagram kinds | Org chart picture on a shape | P1 | P |
| Diagram kinds | Org chart pictures from a folder | P2 | M |
| Diagram kinds | Fields shown on org chart shapes | P2 | M |
| Diagram kinds | Team frame and dotted-line reports | P2 | D |
| Diagram kinds | Org chart wizard from a data file | P1 | P |
| Diagram kinds | Org chart wizard from a database or directory | P2 | M |
| Diagram kinds | Org chart wizard makes a sample data file | P2 | M |
| Diagram kinds | Org chart wizard field choices | P2 | P |
| Diagram kinds | Org chart across several pages | P2 | M |
| Diagram kinds | Hyperlink a person across pages | P2 | M |
| Diagram kinds | Synchronized copies of a person | P2 | M |
| Diagram kinds | Refresh an org chart from its data | P2 | M |
| Diagram kinds | Compare two versions of an org chart | P2 | P |
| Diagram kinds | Export org chart data | P2 | M |

### Diagram kinds: Brainstorming and mind maps

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Brainstorming Diagram template | P1 | P |
| Diagram kinds | Add main topic, subtopic and peer | P1 | P |
| Diagram kinds | Add multiple subtopics at once | P2 | M |
| Diagram kinds | Auto-arrange topics | P1 | M |
| Diagram kinds | Outline window for topics | P2 | M |
| Diagram kinds | Re-parent topics in the outline | P2 | M |
| Diagram kinds | Reorder topics in the outline only | P2 | M |
| Diagram kinds | Move a topic to a new page | P2 | M |
| Diagram kinds | Association line between topics | P2 | D |

### Diagram kinds: Charts and marketing shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Charts and Graphs template | P2 | D |
| Diagram kinds | Bar graph shapes | P2 | P |
| Diagram kinds | 3-D bar graph and axis | P2 | P |
| Diagram kinds | Line graph shape | P2 | P |
| Diagram kinds | Pie chart shape | P2 | D |
| Diagram kinds | Pie slice shapes for an emphasized slice | P2 | P |
| Diagram kinds | Graph axis labels and annotations | P2 | P |
| Diagram kinds | Marketing Charts and Diagrams template | P2 | D |
| Diagram kinds | Circle-spoke shape | P2 | P |
| Diagram kinds | Market analysis and marketing mix shapes | P2 | P |
| Diagram kinds | Matrix shape | P2 | P |
| Diagram kinds | Pyramid and triangle shapes | P2 | P |
| Diagram kinds | Venn diagram shape | P2 | P |

### Diagram kinds: General diagrams

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Diagram template | P0 | D |
| Diagram kinds | Block Diagram template | P1 | D |
| Diagram kinds | Open-ended blocks that flow together | P2 | M |
| Diagram kinds | Tree shapes in block diagrams | P2 | M |
| Diagram kinds | Concentric layers for onion diagrams | P2 | M |
| Diagram kinds | Block Diagram With Perspective template | P2 | P |
| Diagram kinds | Second vanishing point | P2 | M |
| Diagram kinds | Depth of a perspective block | P2 | M |
| Diagram kinds | Business Matrix diagrams | P2 | P |
| Diagram kinds | Cycle diagrams | P2 | P |
| Diagram kinds | Pyramid diagrams | P2 | P |
| Diagram kinds | Venn Diagram template | P2 | M |
| Diagram kinds | Graph and Math Shapes stencil | P2 | M |
| Diagram kinds | Infographic, sticky note and icon stencils | P2 | D |
| Diagram kinds | Three-dimensional stencils and templates | P2 | M |

### Diagram kinds: PivotDiagram

The shared reader can select a worksheet or a static named range and retain its numeric values. The breakdown and totals rows await the diagram builder.

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | PivotDiagram template | P2 | P |
| Diagram kinds | Break a node down by category | P2 | M |
| Diagram kinds | PivotDiagram totals | P2 | M |
| Diagram kinds | Filter PivotDiagram nodes | P2 | M |
| Diagram kinds | Limit nodes in a breakdown | P2 | M |
| Diagram kinds | Sort a PivotDiagram breakdown | P2 | M |
| Diagram kinds | Rename PivotDiagram items | P2 | M |
| Diagram kinds | Refresh a PivotDiagram | P2 | M |
| Diagram kinds | PivotDiagram from an analysis cube | P2 | M |

### Diagram kinds: Education

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Algebra template | P2 | M |
| Diagram kinds | Analog Clock template | P2 | M |
| Diagram kinds | Electromagnetism template | P2 | M |
| Diagram kinds | Geometry template | P2 | M |
| Diagram kinds | Molecular Models template | P2 | M |
| Diagram kinds | Music Instruments and Notes template | P2 | M |
| Diagram kinds | Organic Compounds and Equations template | P2 | M |
| Diagram kinds | Planisphere template | P2 | M |
| Diagram kinds | School Posters template | P2 | M |
| Diagram kinds | Science Posters template | P2 | M |
| Diagram kinds | Sets template | P2 | M |
| Diagram kinds | Soccer Formations template | P2 | M |
| Diagram kinds | Tournament Fixtures template | P2 | M |
| Diagram kinds | Trigonometry template | P2 | M |

### Diagram kinds: Networks and cloud

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Network Diagram template | P1 | P |
| Diagram kinds | Detailed Network Diagram template | P1 | P |
| Diagram kinds | Network backbone with built-in connectors | P2 | P |
| Diagram kinds | Legend shape | P2 | P |
| Diagram kinds | Label Shapes add-on | P2 | M |
| Diagram kinds | Rack Diagram template | P2 | D |
| Diagram kinds | Rack units on the rack shape | P2 | P |
| Diagram kinds | Equipment glues into a rack | P2 | P |
| Diagram kinds | LDAP Directory template | P2 | P |
| Diagram kinds | Active Directory template | P2 | M |
| Diagram kinds | Azure Diagrams template | P1 | P |
| Diagram kinds | AWS Diagrams template | P1 | P |
| Diagram kinds | Kubernetes shapes | P2 | D |

### Diagram kinds: Maps and floor plans

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Floor Plan template | P1 | D |
| Diagram kinds | Room shapes | P1 | P |
| Diagram kinds | Walls glue and clean up at intersections | P1 | P |
| Diagram kinds | Doors and windows fit into walls | P1 | P |
| Diagram kinds | Wall fixtures glue to walls | P2 | P |
| Diagram kinds | Dimension a wall and type its size | P2 | P |
| Diagram kinds | Add a plan on top of a floor plan | P2 | M |
| Diagram kinds | Home Plan template | P2 | D |
| Diagram kinds | Office Layout template | P1 | P |
| Diagram kinds | Space Plan template | P2 | D |
| Diagram kinds | Space plan startup steps | P2 | M |
| Diagram kinds | Space Explorer and Category Explorer | P2 | M |
| Diagram kinds | Space shape auto-size | P2 | P |
| Diagram kinds | Import space and resource data | P2 | M |
| Diagram kinds | Space plan display options | P2 | M |
| Diagram kinds | Site Plan template | P2 | D |
| Diagram kinds | Parking and plants glue to guides | P2 | M |
| Diagram kinds | HVAC Control Logic template | P2 | P |
| Diagram kinds | Reflected Ceiling Plan template | P2 | D |
| Diagram kinds | HVAC Plan template | P2 | D |
| Diagram kinds | Duct shapes resize by data and join by size | P2 | P |
| Diagram kinds | Duct size label | P2 | P |
| Diagram kinds | Plumbing and Piping Plan template | P2 | D |
| Diagram kinds | Electrical and Telecom Plan template | P2 | D |
| Diagram kinds | Security and Access Plan template | P2 | D |
| Diagram kinds | Plant Layout template | P2 | D |
| Diagram kinds | Directional Map template | P2 | P |
| Diagram kinds | Road and metro base width | P2 | P |
| Diagram kinds | Directional Map 3D template | P2 | P |
| Diagram kinds | Crime Scene Investigation template | P2 | P |
| Diagram kinds | Social-distancing floor plans | P2 | M |

### Diagram kinds: Engineering

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Electrical template | P2 | P |
| Diagram kinds | Circuits and Logic template | P2 | P |
| Diagram kinds | Industrial Control Systems template | P2 | P |
| Diagram kinds | Systems template | P2 | P |
| Diagram kinds | Fluid Power template | P2 | P |
| Diagram kinds | Part and Assembly Drawing template | P2 | P |
| Diagram kinds | Belt drawing with tangent shapes | P2 | D |
| Diagram kinds | Feature control frames | P2 | P |
| Diagram kinds | Welding symbols | P2 | P |
| Diagram kinds | Piping and Instrumentation Diagram template | P2 | P |
| Diagram kinds | Process Flow Diagram template | P2 | P |
| Diagram kinds | Pipeline connects anywhere on equipment | P2 | M |
| Diagram kinds | Valve splits a pipeline | P2 | P |
| Diagram kinds | Component tag numbers | P2 | P |
| Diagram kinds | Renumber process components | P2 | M |

### Diagram kinds: UML

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | UML Class template | P1 | P |
| Diagram kinds | UML class members and fields | P1 | P |
| Diagram kinds | UML Sequence template | P1 | P |
| Diagram kinds | Sequence lifelines | P1 | P |
| Diagram kinds | Sequence messages | P1 | P |
| Diagram kinds | Sequence fragments | P2 | P |
| Diagram kinds | Sequence activation and destruction | P2 | P |
| Diagram kinds | UML Use Case template | P1 | P |
| Diagram kinds | UML Activity template | P1 | P |
| Diagram kinds | UML Component template | P2 | P |
| Diagram kinds | UML component holds other components | P2 | M |
| Diagram kinds | UML stereotype label on a shape | P2 | P |
| Diagram kinds | UML connector type and multiplicity | P2 | P |
| Diagram kinds | UML Deployment template | P2 | P |
| Diagram kinds | UML State Machine template | P2 | P |
| Diagram kinds | UML Communication template | P2 | P |
| Diagram kinds | UML Database Notation template | P2 | P |

### Diagram kinds: Database diagrams

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Crow's Foot Database Notation template | P1 | P |
| Diagram kinds | Set relationship end symbols | P1 | P |
| Diagram kinds | Entity height follows its attributes | P2 | D |
| Diagram kinds | Show attribute types on an entity | P2 | M |
| Diagram kinds | Chen's Database Notation template | P2 | P |
| Diagram kinds | IDEF1X Database Notation template | P2 | P |
| Diagram kinds | Database Model Diagram template | P2 | P |
| Diagram kinds | Table definition and columns | P2 | M |
| Diagram kinds | Column data types | P2 | M |
| Diagram kinds | Portable and physical data types | P2 | M |
| Diagram kinds | User-defined data types | P2 | M |
| Diagram kinds | Composite types and typed tables | P2 | M |
| Diagram kinds | Collection types on a column | P2 | M |
| Diagram kinds | Relationship creates a foreign key | P2 | M |
| Diagram kinds | Relationship cardinality | P2 | M |
| Diagram kinds | Relationship notation on a database model | P2 | M |
| Diagram kinds | Referential integrity actions | P2 | M |
| Diagram kinds | Database indexes | P2 | M |
| Diagram kinds | Database views | P2 | M |
| Diagram kinds | Check clauses, triggers and code window | P2 | M |
| Diagram kinds | Reverse engineer a database | P2 | M |
| Diagram kinds | Import a modelling tool's file | P2 | M |
| Diagram kinds | Data Flow Diagram template | P2 | P |
| Diagram kinds | Data Flow Model Diagram with Gane-Sarson notation | P2 | P |
| Diagram kinds | Yourdon-Coad notation shapes | P2 | P |
| Diagram kinds | COM and OLE template | P2 | P |
| Diagram kinds | Enterprise Application template | P2 | P |
| Diagram kinds | Program Structure template | P2 | P |

### Diagram kinds: Web and interface design

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Conceptual Web Site template | P2 | P |
| Diagram kinds | Generate a web site map | P2 | M |
| Diagram kinds | Mark broken links on a site map | P2 | M |
| Diagram kinds | Report broken links | P2 | M |
| Diagram kinds | Compare two site maps | P2 | M |
| Diagram kinds | Wireframe Diagram template | P2 | D |
| Diagram kinds | Wireframe Website template | P2 | P |
| Diagram kinds | Wireframe Mobile App template | P2 | P |
| Diagram kinds | Wireframe containers fill from their items | P2 | P |
| Diagram kinds | Wireframe control states | P2 | D |

### Data: Shape Data

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Shape Data window | P1 | D |
| Data | Enter shape data values | P1 | D |
| Data | Add and delete shape data fields | P1 | D |
| Data | Shape data field types | P1 | D |
| Data | Fixed and variable list fields | P1 | D |
| Data | Field display format | P2 | D |
| Data | Prompt text on a field | P2 | D |
| Data | Ask for data on drop | P2 | P |
| Data | Hidden shape data fields | P2 | D |
| Data | Shape data field order | P2 | D |
| Data | Field language and calendar | P2 | P |
| Data | Shape data sets | P2 | D |
| Data | Apply a data set to shapes | P2 | P |

### Data: Importing external data

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Import an Excel workbook through the wizard | P2 | D |
| Data | Quick Import of a workbook | P2 | D |
| Data | Import an Access database | P2 | M |
| Data | Import a SharePoint list | P2 | M |
| Data | Import a SQL Server table or view | P2 | M |
| Data | Import through OLE DB or ODBC | P2 | M |
| Data | Import a delimited text file | P1 | D |
| Data | Reuse a saved data connection | P2 | M |
| Data | Choose a worksheet or range to import | P2 | D |
| Data | Choose columns and rows to import | P2 | P |
| Data | Filter and sort rows on import | P2 | M |
| Data | Key column for matching rows | P1 | D |
| Data | Several data sources in one drawing | P2 | D |

### Data: External Data window

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | External Data window | P1 | D |
| Data | Rename a data column | P2 | D |
| Data | Reorder data columns | P2 | D |
| Data | Hide a data column | P2 | D |

### Data: Linking rows to shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Link a row to a shape by hand | P1 | D |
| Data | Link rules between rows and shapes | P1 | D |
| Data | Linked columns become shape data | P1 | D |
| Data | Link many rows by matching values | P1 | D |
| Data | Create shapes from rows | P1 | D |
| Data | Find the shape or row at the other end of a link | P2 | D |
| Data | Unlink rows and shapes | P2 | D |

### Data: Refreshing data

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Refresh linked data | P1 | D |
| Data | Refresh on a schedule | P2 | D |
| Data | Offer refresh when a drawing opens | P2 | D |
| Data | Link new rows after a refresh | P2 | D |
| Data | Resolve a deleted-row conflict | P2 | D |
| Data | Resolve a duplicate-key conflict | P2 | D |

### Data: Data Graphics

The Data bar graphic and Text callout graphic rows include the field-bound gauge and pointed tag in standard ODG markup. See the [reader evidence](parity-evidence.md#windows-reader-checks-on-026-drawings).

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Choose fields shown as graphics | P1 | P |
| Data | Data graphic scope by selection | P1 | D |
| Data | Graphics applied on import | P1 | D |
| Data | Data bar graphic | P1 | D |
| Data | Data bar label and value settings | P2 | D |
| Data | Icon set graphic | P1 | D |
| Data | Text callout graphic | P1 | D |
| Data | Color by value | P1 | D |
| Data | Position graphics on many shapes | P2 | P |
| Data | Move one graphic by its handle | P2 | M |
| Data | Data graphic legend | P1 | P |
| Data | Build and edit a data graphic | P2 | D |
| Data | Remove a data graphic | P1 | D |
| Data | Apply a graphic after linking | P2 | D |
| Data | SmartSpace on the Data tab | P2 | M |

### Data: Data Visualizer

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Data Visualizer templates | P2 | M |
| Data | Excel data template from the preview | P2 | M |
| Data | Build a diagram from a table | P2 | M |
| Data | Map functions and phases | P2 | M |
| Data | Map process step columns | P2 | M |
| Data | Map values to shapes | P2 | M |
| Data | Connect steps from data | P2 | M |
| Data | Extra columns become shape data | P2 | M |
| Data | Refresh a diagram from its table | P2 | M |
| Data | Write a diagram back to its table | P2 | M |
| Data | Relink a diagram's workbook | P2 | M |
| Data | Open a diagram's workbook | P2 | M |
| Data | Data Visualizer layouts | P2 | M |
| Data | Export a template package | P2 | M |
| Data | Install a template package | P2 | M |

### Data: Shape reports

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Run a report on shape data | P2 | P |
| Data | Supplied report definitions | P2 | M |
| Data | Report to a web page or XML file | P2 | M |
| Data | Report to an Excel worksheet | P2 | M |
| Data | Report as a shape on the drawing | P2 | P |
| Data | Define a report's scope | P2 | M |
| Data | Choose report columns | P2 | M |
| Data | Report subtotals and grouping | P2 | M |
| Data | Report sort and column order | P2 | M |
| Data | Save a report definition | P2 | M |

### Data: Database export

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Export shape data to a database table | P2 | M |
| Data | Choose cells for database export | P2 | M |
| Data | Repeat a database export | P2 | M |
| Data | ODBC retry and monitor settings | P2 | M |
| Data | Link a shape to a database | P2 | M |

### Process: Checking a diagram

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | Check a diagram against its rules | P1 | D |
| Process | Issues window | P1 | D |
| Process | Rule sets shipped with templates | P1 | P |
| Process | Choose which rule sets are active | P2 | D |
| Process | Import rules into a drawing | P2 | P |
| Process | Ignore one issue | P2 | D |
| Process | Ignore a rule | P2 | D |
| Process | Show ignored issues | P2 | D |
| Process | Stop ignoring an issue or rule | P2 | D |
| Process | Go to a shape from an issue | P2 | D |
| Process | Arrange the Issues window | P2 | D |
| Process | Issues saved with the drawing | P2 | D |
| Process | Write custom validation rules | P2 | P |

### Process: Subprocesses

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | New subprocess page for a shape | P1 | M |
| Process | Move shapes out into a subprocess | P1 | M |
| Process | Subprocess page keeps swimlanes | P2 | M |
| Process | Link a shape to an existing subprocess | P1 | M |

### Process: SharePoint workflows

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | Export a SharePoint workflow | P2 | M |
| Process | Import a SharePoint workflow | P2 | M |
| Process | SharePoint workflow rule set | P2 | M |
| Process | Create a workflow from a stage view | P2 | M |
| Process | Create a workflow diagram from the Process tab | P2 | M |
| Process | Process repository on SharePoint | P2 | M |
| Process | Import a cloud flow as a BPMN diagram | P2 | M |

### Process: Documenting a process in Word

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | Export a page to a Word document | P2 | M |
| Process | Pick and order Word snippets | P2 | M |
| Process | Word export property options | P2 | M |
| Process | Word export shape options | P2 | M |

### Automation: Macros

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Record a macro | P2 | M |
| Automation | Pause and resume a recording | P2 | M |
| Automation | List and run macros | P2 | M |
| Automation | Macro shortcut key | P2 | M |
| Automation | Run a VBA project | P2 | M |
| Automation | Visual Basic editor | P2 | M |
| Automation | Keep a VBA project on save | P2 | D |
| Automation | Remove a VBA project from a drawing | P2 | P |

### Automation: Security

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Macro security settings | P2 | M |
| Automation | Trusted publishers and locations | P2 | M |
| Automation | Add-in trust settings | P2 | M |
| Automation | External app link settings | P2 | M |

### Automation: Add-ons and add-ins

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Run a bundled add-on | P2 | M |
| Automation | COM add-ins | P2 | M |
| Automation | Add-ins tab for older menus | P2 | M |
| Automation | Custom ribbon from a solution | P2 | M |

### Automation: Object model

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Program access to documents, pages and shapes | P2 | D |
| Automation | Run a command by id | P2 | D |
| Automation | Events a program can subscribe to | P2 | M |
| Automation | Events stored in a document | P2 | M |
| Automation | Data connections through the object model | P2 | M |
| Automation | Embed the drawing surface in another program | P2 | M |

### Automation: Developer tools

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Show the Developer tab | P2 | P |
| Automation | Controls on a drawing | P2 | M |
| Automation | Design mode for controls | P2 | M |
| Automation | Event Monitor tool | P2 | M |
| Automation | Persistent Events tool | P2 | M |
| Automation | Print ShapeSheet tool | P2 | M |
| Automation | Stencil window explorer | P2 | M |
| Automation | Drawing Page on the Stencil tab | P2 | M |
| Automation | Developer Reference | P2 | M |
| Automation | Master shortcut on a stencil | P2 | M |

### Review: Comments

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Add a comment to a shape or page | P1 | D |
| Review | Comment stays with its shape | P1 | D |
| Review | Comment markers on the page | P1 | D |
| Review | Show or hide comment markers | P2 | D |
| Review | Comments Pane | P1 | D |
| Review | Reply to a comment | P1 | D |
| Review | Edit a comment | P1 | D |
| Review | Delete a comment | P1 | D |
| Review | Step through comments | P2 | D |
| Review | Comments are not printed | P2 | D |

### Review: Track Markup

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Track Markup on and off | P2 | M |
| Review | Markup overlay per reviewer | P2 | M |
| Review | Overlay colour overrides formatting | P2 | M |
| Review | Reviewing pane | P2 | M |
| Review | Show or hide overlays | P2 | M |
| Review | Step through markup | P2 | M |
| Review | Delete markup | P2 | M |

### Review: Ink

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Draw with a pen on the canvas | P2 | M |
| Review | Group strokes into ink shapes | P2 | M |
| Review | Ink shapes behave as shapes | P2 | M |
| Review | Pen colour and thickness | P2 | M |
| Review | Stroke eraser | P2 | M |
| Review | Pressure-sensitive ink | P2 | M |
| Review | Highlighter pen | P2 | M |
| Review | Draw with touch | P2 | M |
| Review | Convert ink to geometry | P2 | M |
| Review | Convert ink to text | P2 | M |

### Review: Presenting

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Presentation mode | P1 | P |
| Review | Move between pages while presenting | P1 | P |
| Review | Page menu while presenting | P2 | P |
| Review | Legacy Mode | P2 | M |
| Review | Slide snippets for PowerPoint | P2 | M |
| Review | Export snippets to a slide deck | P2 | M |

### Review: Accessibility

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Accessibility Checker | P1 | D |
| Review | Alt text on shapes and pictures | P1 | D |
| Review | Alt text on masters | P2 | P |
| Review | Alt text on pages | P2 | D |
| Review | Diagram Navigation pane | P1 | M |
| Review | Screen reader reads shapes in order | P1 | M |
| Review | Move between pages with a reader | P2 | M |
| Review | High contrast support | P2 | M |
| Review | Tagged PDF output | P2 | M |

### Review: Spelling and language

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Check spelling across a drawing | P1 | D |
| Review | Spelling actions | P1 | D |
| Review | Settings for the spelling check | P2 | D |
| Review | Check spelling as you type | P2 | P |
| Review | AutoCorrect | P2 | M |
| Review | Thesaurus | P2 | M |
| Review | Research pane | P2 | M |
| Review | Insights pane | P2 | M |
| Review | Translate text | P2 | M |
| Review | Language of shape text | P2 | D |
| Review | Language preferences | P2 | P |
| Review | Regional text options | P2 | P |
| Review | Horizontal in vertical text | P2 | M |
| Review | Reconvert East Asian text | P2 | M |

The [translations of the window](localization-parity.md) cover the ribbon, the mini toolbar, the right-click menu of the drawing, the Language and Proofing pages of Options and some dialogs. They do not change the language of shape text or translate document text, so those rows are scored without them.

### Backstage: Open, save and close

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open a drawing | P0 | D |
| Backstage | Recent drawings list | P1 | P |
| Backstage | Start screen | P1 | P |
| Backstage | Save a drawing | P0 | D |
| Backstage | Save As another name or location | P0 | D |
| Backstage | Save a Copy | P2 | M |
| Backstage | Save workspace with the file | P2 | M |
| Backstage | Default save format | P2 | M |
| Backstage | Close a drawing | P1 | M |
| Backstage | Exit the app | P1 | D |
| Backstage | Default working folders | P2 | M |
| Backstage | Warnings about bad XML in files | P2 | M |
| Backstage | Protected view and security bars | P2 | M |

### Backstage: Recovery

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | AutoRecover on an interval | P1 | P |
| Backstage | Keep the last version when closing unsaved | P1 | M |
| Backstage | Reopen after a crash | P1 | P |

### Backstage: Earlier versions

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open and edit older binary and XML formats | P1 | P |
| Backstage | Compatibility Mode | P2 | M |
| Backstage | Convert to the current format | P2 | M |
| Backstage | Save in the older format | P2 | M |
| Backstage | Compatibility Checker | P2 | M |

### Backstage: File information

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | File properties | P1 | P |
| Backstage | Preview picture in the file | P2 | M |
| Backstage | Reduce file size | P2 | M |
| Backstage | Remove personal information | P2 | M |
| Backstage | Remove external data from a file | P2 | M |
| Backstage | Info view notices | P2 | M |
| Backstage | Fix-it hub on the Open view | P2 | M |

### Backstage: Export

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Export a page or selection to a graphic | P1 | P |
| Backstage | Export to PDF | P1 | P |
| Backstage | PDF page range and options | P1 | M |
| Backstage | Export to XPS | P2 | M |
| Backstage | Export to PNG | P1 | P |
| Backstage | Export to JPG | P1 | M |
| Backstage | Export to TIFF | P2 | M |
| Backstage | Export to GIF | P2 | M |
| Backstage | Export to BMP | P2 | M |
| Backstage | Export to EMF or WMF | P2 | M |
| Backstage | Export to SVG | P1 | P |
| Backstage | Include or leave out the drawing's data in SVG | P2 | M |
| Backstage | Raster export resolution and size | P1 | P |
| Backstage | Raster export rotation and flip | P2 | M |
| Backstage | Raster export settings last for the session | P2 | M |
| Backstage | Save as a web page | P2 | P |
| Backstage | Web page navigation controls | P2 | P |
| Backstage | Web page output format | P2 | P |

DiaCraft also exports a `.pptx` presentation with a slide for each foreground page, the page as a picture on it. The inventory has no separate presentation-export row, so no row is scored for it. [Format evidence](file-format-parity.md)

### Backstage: CAD drawings

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open a DWG or DXF as a drawing | P2 | M |
| Backstage | Set a CAD drawing's scale on import | P2 | M |
| Backstage | Change a CAD drawing's scale | P2 | M |
| Backstage | CAD drawing locked on the page | P2 | M |
| Backstage | Crop a CAD drawing | P2 | M |
| Backstage | Show or hide CAD layers | P2 | M |
| Backstage | Change CAD layer colour and weight | P2 | M |
| Backstage | Convert a CAD drawing to shapes | P2 | M |
| Backstage | Convert many CAD drawings | P2 | M |
| Backstage | Save as DWG or DXF | P2 | M |

### Backstage: Other files and programs

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open a picture as a new drawing | P2 | P |
| Backstage | Paste a drawing into another document | P2 | M |
| Backstage | Link a drawing into another document | P2 | M |
| Backstage | Edit links to other files | P2 | M |

### Backstage: Settings

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | User name and initials | P2 | M |
| Backstage | Enable Automation Events | P2 | M |
| Backstage | Default units for text, angle and duration | P2 | M |
| Backstage | Freeform tool precision and smoothing | P2 | M |
| Backstage | Delete connectors with their shape | P2 | P |
| Backstage | More shape handles on hover | P2 | M |
| Backstage | Animated transitions | P2 | M |
| Backstage | Center selection on zoom | P2 | M |
| Backstage | Enter key in shape text | P2 | P |
| Backstage | Stencil name wrapping | P2 | M |
| Backstage | Window background colours | P2 | M |
| Backstage | Office theme for the app | P2 | P |

### Backstage: Ribbon and status bar

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Ribbon with tabs and groups | P0 | D |
| Backstage | Contextual tabs | P1 | M |
| Backstage | Collapse the ribbon | P1 | D |
| Backstage | Key Tips on the ribbon | P1 | P |
| Backstage | Customize the ribbon | P2 | M |
| Backstage | Quick Access Toolbar | P1 | P |
| Backstage | Search for a command | P1 | D |
| Backstage | Status bar | P1 | D |
| Backstage | High DPI display support | P1 | D |
| Backstage | Touch mode for the ribbon | P2 | M |
| Backstage | Back and forward after a link | P2 | M |

### Backstage: Account and help

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Sign in and switch accounts | P2 | M |
| Backstage | About the app | P2 | P |
| Backstage | Product updates | P2 | M |
| Backstage | Help pane | P1 | D |
| Backstage | Feedback command | P2 | D |
| Backstage | Training and what's new links | P2 | D |
| Backstage | Privacy settings | P2 | M |

### Cloud: Files in the cloud

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | Save a drawing to OneDrive or SharePoint | P2 | M |
| Cloud | Open a drawing from the cloud | P2 | M |
| Cloud | Add a cloud place | P2 | M |
| Cloud | Files others have shared | P2 | M |
| Cloud | View a prior version | P2 | M |
| Cloud | Restore a prior version | P2 | M |
| Cloud | Check a drawing out and in | P2 | M |
| Cloud | Server file states and cached copies | P2 | M |

### Cloud: Working with other people

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | Co-author a drawing | P2 | M |
| Cloud | See who else is in a drawing | P2 | M |
| Cloud | Merge changes on save | P2 | M |
| Cloud | Stop a document being co-authored | P2 | M |
| Cloud | Share with people | P2 | M |
| Cloud | Send a drawing by email | P2 | M |

### Cloud: Protection

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | Restrict access with Information Rights Management | P2 | M |

### Cloud: Other Microsoft services

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | A diagram in a Power BI report | P2 | M |
| Cloud | Diagrams in Microsoft Teams | P2 | M |
| Cloud | Embed a diagram in a web page | P2 | M |
| Cloud | A JavaScript API | P2 | M |
| Cloud | Move between the desktop and web apps | P2 | M |
| Cloud | Team document discovery through Delve | P2 | M |
| Cloud | Publish to a web viewer | P2 | M |
