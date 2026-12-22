# UI parity

> **Last reviewed:** 2026-10-31

This page compares DiaCraft's window, area by area, with the window of the reference app's desktop edition. A command that
exists is not enough: the window has to accept the same input and behave the same way. The layout and the names follow the
reference app; the look (colours, icons and sizes) is DiaCraft's own.

The reference app was never taken apart: what it does comes from public documentation and public sample files. The files
DiaCraft writes are tested by opening them in the reference app, in LibreOffice Draw and in draw.io.

**Headline:** no area of the window matches the reference app in full (estimated, from the rows below). A control is enabled
only when a registered command stands behind it, and a test holds the ribbon to that. Every other control is drawn and greyed,
and is never counted as parity.

## Window areas

| Area | What works | What is missing | Evidence |
|---|---|---|---|
| Start and layout | The window opens on a blank drawing with Basic Shapes, or on the file named on the command line. The areas sit as the reference app has them. | The scroll bars of the drawing area, and the tab row's own close button. | `integration-tests/crates/ui-egui/it/window/launch/start_views.rs` and `integration-tests/crates/ui-egui/it/window/launch/launch.rs` hold the first view; `integration-tests/crates/ui-egui/it/ribbon/ribbon.rs` holds the tabs and groups to the map. |
| Title bar | The Quick Access Toolbar with Save, Undo and Redo, the drawing's name, and the Search box (Alt+Q). Search finds commands, the recent drawings and help topics, and runs the row chosen. | The account, which is drawn and greyed. | `integration-tests/crates/ui-egui/it/help/help_search.rs` runs the search; `integration-tests/crates/ui-egui/it/commands/undo_labels.rs` holds the undo names. |
| Ribbon | Every tab and group of the map for a plain drawing, but four groups and six tabs. The contextual tabs for org charts, swimlanes, containers and the ShapeSheet show when they apply. Narrow windows fold groups into buttons. | The groups Flow, Insights, View Direction and the older Themes group. The tabs Add-ins, Stencil, Icon Editor, Picture Format, Data Visualizer Design and Ink Tools Pens. | `integration-tests/crates/ui-egui/it/ribbon/ribbon.rs`, `integration-tests/crates/ui-egui/it/ribbon/ribbon_captions.rs` and `integration-tests/crates/ui-egui/it/ribbon/fold_card.rs` check the tabs, the captions and the folded cards. |
| Home tab | Clipboard, Font, Paragraph, the tools (pointer, connector, text and drawing tools), Shape Styles, Arrange, and Editing (Find, Replace, Layers, Select, Change Shape). | Some greyed controls of the groups. | `integration-tests/crates/ui-egui/it/features/format/formatting.rs`, `integration-tests/crates/ui-egui/it/edit/draw/draw_tools.rs`, `integration-tests/crates/ui-egui/it/dialogs/find/find.rs` and `integration-tests/crates/ui-egui/it/ribbon/change_shape.rs` drive the tab. |
| Insert and Draw tabs | Pages, pictures, containers, callouts, text boxes, hyperlinks and ScreenTips. The Draw tab ends with DiaCraft's own Shape Operations group. | Charts, CAD drawings, objects and online pictures. | `integration-tests/crates/ui-egui/it/insert/insert_tab.rs`, `integration-tests/crates/ui-egui/it/canvas/pictures.rs` and `integration-tests/crates/ui-egui/it/features/operations/operations.rs` drive these tabs. |
| Design tab | Themes, variants, theme colours and effects, backgrounds, borders and titles, Page Setup, and Re-Layout Page with its options. | Some greyed controls of the groups. | `integration-tests/crates/ui-egui/it/ribbon/design.rs`, `integration-tests/crates/ui-egui/it/window/theme/theme.rs`, `integration-tests/crates/ui-egui/it/features/page_design/page_galleries.rs` and `integration-tests/crates/ui-egui/it/features/relayout/relayout.rs` drive the tab. |
| Data and Process tabs | Shape Data, data sets, import, the External Data window, Link Data, refresh, data graphics and their fields, and diagram checks with the Issues window. | The Data Visualizer and most shape reports. | `integration-tests/crates/ui-egui/it/dialogs/shape_data/shape_data.rs`, `integration-tests/crates/ui-egui/it/panes/external_data.rs`, `integration-tests/crates/ui-egui/it/features/data/link_data.rs`, `integration-tests/crates/ui-egui/it/features/data/data_graphic.rs` and `integration-tests/crates/ui-egui/it/panes/check_diagram.rs` drive these tabs. |
| Review tab | Comments, spelling, the proofing language, the accessibility check and Compare Drawings, which is DiaCraft's own. | Track Markup and ink. | `integration-tests/crates/ui-egui/it/features/comments/comments.rs`, `integration-tests/crates/ui-egui/it/features/proof/proof_dialog.rs`, `integration-tests/crates/ui-egui/it/window/i18n/lang_ui.rs`, `integration-tests/crates/ui-egui/it/panes/alt_text.rs` and `integration-tests/crates/ui-egui/it/features/compare/compare_drawings.rs` drive the tab. |
| View tab | The ruler, grid and guide switches, task panes, zoom and the Zoom dialog, Presentation Mode, and windows of one drawing: `New Window`, Switch Windows, Next Window and Close Window. | Arrange All and Cascade. | `integration-tests/crates/ui-egui/it/canvas/zoom.rs`, `integration-tests/crates/ui-egui/it/dialogs/ruler_grid/ruler_grid.rs`, `integration-tests/crates/ui-egui/it/canvas/presentation.rs` and `integration-tests/crates/ui-egui/it/canvas/drawing_views.rs` drive the tab. |
| Developer and Help tabs | The ShapeSheet window, the drawing tools, shape operations and Protection. The Help tab's Help, Contact Support, Feedback, Show Training, `What's New` and About. | Macros, add-ins and the other developer tools. | `integration-tests/crates/ui-egui/it/sheet/sheet_window.rs`, `integration-tests/crates/ui-egui/it/dialogs/protection/protection_dialog.rs` and `integration-tests/crates/ui-egui/it/help/help_tab.rs` drive these tabs. |
| Shapes window | More Shapes files the built-in stencils by category and folder. Search shapes searches every stencil. Tiles are dropped by the pointer or the keys. A master's menu copies its shape. | Stencil view modes, the stamp tool and online shape search. | See [Stencil gallery](#stencil-gallery). `integration-tests/crates/ui-egui/it/stencils/stencil_tree.rs`, `integration-tests/crates/ui-egui/it/stencils/shape_search.rs`, `integration-tests/crates/ui-egui/it/stencils/stencil_actions.rs` and `integration-tests/crates/ui-egui/it/stencils/embellishments.rs` drive the window. |
| Drawing area | The page is drawn on a worker thread at the screen's density, under the rulers and grid. Shapes are selected, moved, sized, turned, connected and labelled. Connector legs have handles. | Keyboard focus that moves from shape to shape with Tab. | `integration-tests/crates/ui-egui/it/canvas/canvas.rs`, `integration-tests/crates/ui-egui/it/edit/legs/connector_legs.rs`, `integration-tests/crates/ui-egui/it/edit/text/text_edit.rs` and `integration-tests/crates/ui-egui/it/canvas/render_worker_frame.rs` drive the drawing area. |
| Menus | The right-click menus of shapes, connectors, lanes, the page and the ribbon, with the mini toolbar above them. Shift+F10 and the Menu key open them. A submenu opens on the side with room. | None recorded. | `integration-tests/crates/ui-egui/it/edit/keyboard_menu/shape_menu.rs`, `integration-tests/crates/ui-egui/it/window/mini_toolbar/mini_toolbar.rs`, `integration-tests/crates/ui-egui/it/window/widgets/submenu_sides.rs` and `integration-tests/crates/ui-egui/it/window/widgets/tall_menus.rs` drive the menus. |
| Page tabs | Pages by name, background pages after a gap. Insert, rename, delete, reorder and duplicate pages. | None recorded. | `integration-tests/crates/ui-egui/it/window/page_tabs/pages.rs` and `integration-tests/crates/ui-egui/it/window/page_tabs/pages_background.rs` drive the tabs. |
| Status bar | Page number, width, height, length, angle, language, zoom, Switch Windows and Pan & Zoom. Customize Status Bar shows and hides its items. A notice and a mark for parts not shown stand there. | The macro button, which is greyed. | `integration-tests/crates/ui-egui/it/window/status_menu/status_menu.rs` and `integration-tests/crates/ui-egui/it/window/notice/status_notices.rs` drive the bar. |
| File view | Home with recent drawings, `New` with templates and sample drawings, Info, Open, Save, Save As, Export, Print, Options, Feedback and About. | Account, most sections of Options, and Close. | `integration-tests/crates/ui-egui/it/backstage/templates.rs`, `integration-tests/crates/ui-egui/it/backstage/recent.rs`, `integration-tests/crates/ui-egui/it/files/saving.rs`, `integration-tests/crates/ui-egui/it/files/export.rs` and `integration-tests/crates/ui-egui/it/backstage/print.rs` drive the view. |
| Task panes | A dock at the right holds Size & Position, Format Shape with Alt Text, Shape Data, Comments, Drawing Explorer, Pan & Zoom, Accessibility, the Data Graphic Fields and Help. A pane can float. | Some panes of the reference app. | `integration-tests/crates/ui-egui/it/panes/panes.rs`, `integration-tests/crates/ui-egui/it/window/inner_window/pane_float.rs`, `integration-tests/crates/ui-egui/it/panes/fill_line_pane.rs` and `integration-tests/crates/ui-egui/it/panes/explorer.rs` drive the dock. |
| Dialogs | Page Setup, Text, Snap & Glue, Zoom, Find and Replace, Layer Properties, Define Shape Data, Protection, Hyperlinks, Paste Special, Colors, Configure Layout, Options, Spelling and Language. | Dialogs of the missing features. | `integration-tests/crates/ui-egui/it/dialogs/page_setup/page_setup.rs`, `integration-tests/crates/ui-egui/it/dialogs/text/text_dialog.rs`, `integration-tests/crates/ui-egui/it/dialogs/snap/snap_dialog.rs`, `integration-tests/crates/ui-egui/it/dialogs/layers/layers.rs` and `integration-tests/crates/ui-egui/it/dialogs/paste_special/paste_special.rs` drive the dialogs. |
| ShapeSheet window | The sheet of a shape, a page or the drawing. It shows formulas or values, edits cells, and inserts and deletes rows and sections. | AutoComplete, a reference by a click, and functions or cell names from a list. | `integration-tests/crates/ui-egui/it/sheet/sheet_window.rs`, `integration-tests/crates/ui-egui/it/sheet/sheet_edit.rs` and `integration-tests/crates/ui-egui/it/sheet/sheet_rows.rs` drive the window. |
| Help | The Help pane (F1), a ScreenTip with Learn more on every control, the title bar's search and the Help tab. | None recorded. | `integration-tests/crates/ui-egui/it/help/help_pane.rs`, `integration-tests/crates/ui-egui/it/help/help_tips.rs`, `integration-tests/crates/ui-egui/it/help/help_f1.rs` and `integration-tests/crates/ui-egui/it/help/help_search.rs` drive the help. |
| Keys | KeyTips with Alt or F10 on Windows and Linux. The keys of the reference app, with Mac keys that the system does not reserve. | Keys typed on a Mac keyboard, which only tests have pressed. | `integration-tests/crates/ui-egui/it/ribbon/keytips.rs`, `integration-tests/crates/ui-egui/it/ribbon/keytips_platforms.rs` and `integration-tests/crates/ui-egui/it/edit/snapping/arrow_keys.rs` drive the keys. |
| Touch | A finger moves and zooms the page, taps and holds shapes, and adds shapes from the Shapes window. | A test on a touch device. | `integration-tests/crates/ui-egui/it/canvas/touch.rs` plays touch in tests only. |
| Programs | Every control is reachable through the control channel (`ui.elements`, `ui.click`). | None recorded. | `integration-tests/crates/ui-egui/it/host/control.rs` drives the window through the channel. |

## DiaCraft's own additions

These go beyond the reference app and are not counted as parity.

- **Reverse Ends** on a connector's right-click menu, in Rotate Shapes, and as Ctrl+Alt+R.
- **Shape Operations** at the end of the Draw tab.
- **Doubling and halving connection points** with Ctrl+Alt+K and Ctrl+Alt+Shift+K, and rows of the right-click menu and the ribbon.
- **Compare Drawings** in the Review tab, with a Compare pane.
- **Dragging shapes onto a page tab**, which transfers them to that page.

## Look

- Colours come through theme tokens, light by default, with a dark set.
- Interface text prefers a regular Inter face, then Noto Sans, Liberation Sans or DejaVu Sans. The bundled Ubuntu Light and Hack
  are the fallback.
- The window icon is DiaCraft's octopus. The File view's Home shows its cover.
- The desktop app's accessibility tree comes from egui through AccessKit. Its root is named by the window's title.

## Stencil gallery

The Shapes window follows the reference app's pane. From the top: the heading Shapes with a minimise arrow, the search box, More
Shapes, the open stencils and their tiles.

- **More Shapes** files the built-in stencils by category and folder, four levels deep. It marks each open stencil and stays
  open after a choice.
- **Search shapes** narrows the stencil on view by name. Enter or the magnifier searches every stencil, the closed ones too.
- **Tiles** are square cards of 72 points, three to a row at the starting width and six in the widest pane. A tile shows its
  name as a tooltip.
- **Empty states** cover an empty search, an empty Quick Shapes group and a pane with every stencil closed.
