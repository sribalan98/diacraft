# Target-app parity: DiaCraft vs the reference app

> **Last reviewed:** 2026-12-17

This page measures DiaCraft against its target, the desktop edition of the reference app. It gives one score for each area of
the feature list and links the pages that hold the detail.

## Headline

| Number | Value | Kind |
|---|---|---|
| Feature breadth | 60% weighted (P0 99%, P1 78%, P2 33%) over 978 rows | measured (`cargo xtask parity` over the checklist rows); each D, P or M score is an estimate that rests on its evidence |
| Ready for real work | 0% | estimated: a small diagram can be drawn, formatted, saved and opened again, but much of the reference app is missing |

## How it is measured

- **Target.** The target is the reference app's desktop edition. Its features and menu tree come from public documentation
  only, cited by address and date.
- **Clean room.** The reference app was never taken apart. What it does comes from public documentation and public sample
  files.
- **Files.** The files DiaCraft writes are tested by opening them in the reference app, in LibreOffice Draw and in draw.io.
- **Unverified claims.** A claim about how the reference app behaves stays marked unverified until research has observed it.
- **Evidence.** Evidence ranks strongest first: the reference app as research observed it, public sample files as an oracle,
  the published schema, independent readers such as LibreOffice, round-trip stability, and public reports.
- **Rows.** [`parity-checklist.md`](parity-checklist.md) scores every row of the feature inventories in `/`.
  [`parity-evidence.md`](parity-evidence.md) says what each done or partial row rests on.
- **Grades.** A row is graded by behaviour, not by whether a menu item exists. Scores err low.
- **Area scores.** The scores below are the checklist's summary, measured by `cargo xtask parity` on the date of the status
  line.

## Areas of the feature list

| Area | Score | What works | What is missing | Evidence |
|---|---|---|---|---|
| Document | 82% | Pages and page tabs, background pages, page setup, drawing scales, the grid, rulers, guides and snapping, layers, undo, several windows on one drawing, and printing with headers and footers. | Protect Document, a full print preview and print zoom, arranging windows, ruler position markers and watermark pages. | [Document rows](parity-checklist.md#document-pages-and-page-tabs) |
| Shapes | 83% | The Shapes window and its stencils, selecting, moving, sizing, turning, arranging and grouping shapes, the drawing tools, shape operations, text formatting, callouts, containers, hyperlinks and ScreenTips. | Keyboard focus on shapes, the text ruler, auto zoom on small text, cropping and adjusting pictures, inserted charts and objects, and a window for editing masters and stencils. Their commands exist. | [Shapes rows](parity-checklist.md#shapes-shapes-window-and-stencils) |
| Connectors | 63% | The Connector tool, AutoConnect, glue to points and to shapes, right-angle, straight and curved routes, routes around shapes, line jumps, text on a connector, Reverse Ends and paths edited by hand. | Connection points added and moved by hand, a connector that heals when its shape is deleted, layout of a selection, and the live picture of routes while a shape is dragged. | [Connectors rows](parity-checklist.md#connectors-drawing-connectors) |
| ShapeSheet | 53% | The ShapeSheet window of a shape, a page or the drawing. It shows formulas or values, edits cells, and inserts and deletes rows and sections. A command sets any cell. | Formula tracing, the Style Explorer, action tags, AutoComplete, a cell referenced by a click, and functions or cell names picked from a list. | [ShapeSheet rows](parity-checklist.md#shapesheet-opening-a-sheet) |
| Styling | 84% | Themes, variants, theme colours, theme effects and connector styles, Quick Styles, the Format Painter, gradient and pattern fills, line styles, shadows, and DiaCraft's own line ends and dash styles. | Named styles, the Color Palette dialog, a theme's background colour, and ready-made bevel and 3-D looks. | [Styling rows](parity-checklist.md#styling-themes) |
| Diagram kinds | 48% | Templates with their stencils and units, flowcharts with swimlanes, calendars, timelines and Gantt charts, org charts, floor and site plans, and DiaCraft's own UML, BPMN, C4, network, database and wireframe shapes. | PivotDiagrams, the education templates, mind-map arrangement, off-page references, a template's own ribbon tab, and much of the engineering and database behaviour. | [Diagram kinds rows](parity-checklist.md#diagram-kinds-starting-from-a-template) |
| Data | 63% | Shape Data and shape data sets, import of workbooks and text files, the External Data window, rows linked to shapes, refresh with its conflicts, and data graphics with bars, icon sets, callouts and Color by Value. | The Data Visualizer, database export, most shape reports, and live connections to database and server sources. | [Data rows](parity-checklist.md#data-shape-data) |
| Process | 41% | Diagram checks: rule sets, the Issues window, issues and rules ignored and restored, and issues kept with the drawing. | Subprocesses, workflow diagrams for server products, and process documents for a word processor. | [Process rows](parity-checklist.md#process-checking-a-diagram) |
| Automation | 12% | A command runs by its id. The command line, the MCP server and the control channel share the commands. A file's VBA project is kept on save. | Macros, add-ins, an object model and the developer tools. Running VBA is out of scope by policy. | [Automation rows](parity-checklist.md#automation-macros) |
| Review | 46% | Comments with replies and the Comments pane, the accessibility check, alt text, the spelling check with its settings, and Presentation Mode in part. | Track Markup, ink, the Diagram Navigation pane, shapes read in order by a screen reader, and some language tools. | [Review rows](parity-checklist.md#review-comments) |
| Backstage | 35% | Open, Save, Save As and Exit, the recent drawings, part of the file properties, picture and PDF export in part, the ribbon, the status bar, command search, KeyTips and help. | Close a drawing, AutoRecover, earlier versions, export options and JPEG, CAD drawings, contextual tabs and most settings. | [Backstage rows](parity-checklist.md#backstage-open-save-and-close) |
| Cloud | 0% | Nothing. | Files in the cloud, sharing and working together, cloud protection and the online services. | [Cloud rows](parity-checklist.md#cloud-files-in-the-cloud) |

## Beyond the feature list

| Area | State | Details |
|---|---|---|
| Window | The whole window is drawn: ribbon, Shapes window, drawing area, panes, File view and dialogs. Many controls work. The others are greyed. | [UI parity](ui-parity.md) |
| File formats | VSDX, OpenDocument, draw.io, Excalidraw and `.diacraft` files open and save. DOT, GraphML, BPMN, Mermaid and the older XML types open. The older binary types do not open. | [File format parity](file-format-parity.md) |
| Platforms | Desktop builds for Linux, macOS and Windows, and a browser version. | [Hardware parity](hardware-parity.md) |
| Languages | The window speaks English and seven other languages. The ribbon, the mini toolbar, the drawing's right-click menu and some dialogs are translated. The rest is English. | [Localization parity](localization-parity.md) |
| Agents | The command line and the MCP server run the window's commands through one registry. A real MCP client has run them. | [Command line](cli.md), [MCP server](mcp.md) |
