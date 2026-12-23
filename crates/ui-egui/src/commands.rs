//! The window's own commands: the ones that change what the window shows and not the document.
//!
//! The engine's registry holds the commands that change the document. These belong to the window (its zoom, its folded
//! panels, which tab is open, which page it shows), so they live here and are reached the same ways: a ribbon button, the
//! control channel's `engine.execute`, a test. `engine.commands` lists both kinds. Each has an id, a label, a parameter
//! doc and an enabled check, as the engine's have, and a key it does not list is an error.
//!
//! The ribbon enables a control only if the command it names is in one of the two registries ([`known`]) and is enabled
//! now ([`DiacraftApp::command_enabled`]); a test walks the ribbon to hold it to that.

pub mod shortcuts;

mod app_views;
mod data;
mod diagrams;
mod format_arrange;
mod help;
mod insert;
mod page_print;
mod panes;
mod review;
mod shapes_window;
mod sheet;
mod state;
mod tools;
mod viewing;

use diacraft_engine::{EngineError, Result, find_command, param_keys, shown};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::canvas::page_drawing::DEFAULT_PAGE_INCHES;
use crate::canvas::view::{self, TOP_FLOOR, View};
use crate::state::BackstagePage;

/// The window commands' enabled checks, one for each area of `commands/`: each answers for its own ids and gives `None` for the rest, and no two answer for one id.
/// An id that none answers for can always run.
const ENABLED_AREAS: &[EnabledCheck] = &[
    DiacraftApp::view_enabled,
    DiacraftApp::data_enabled,
    DiacraftApp::sheet_enabled,
    DiacraftApp::shapes_window_enabled,
    DiacraftApp::panes_enabled,
    DiacraftApp::help_enabled,
    DiacraftApp::format_arrange_enabled,
    DiacraftApp::page_print_enabled,
    DiacraftApp::app_views_enabled,
    DiacraftApp::insert_enabled,
    DiacraftApp::diagrams_enabled,
    DiacraftApp::tools_enabled,
    DiacraftApp::review_enabled,
];

/// The window commands' apply functions, one or more for each area of `commands/`: each runs its own ids and gives `None` for the rest, and no two run one id.
const APPLY_AREAS: &[ApplyCommand] = &[
    DiacraftApp::view_command,
    DiacraftApp::data_command,
    DiacraftApp::data_graphic_command,
    DiacraftApp::sheet_command,
    DiacraftApp::shapes_window_command,
    DiacraftApp::panes_command,
    DiacraftApp::help_area_command,
    DiacraftApp::format_command,
    DiacraftApp::arrange_command,
    DiacraftApp::operations_command,
    DiacraftApp::clipboard_command,
    DiacraftApp::page_print_command,
    DiacraftApp::app_views_command,
    DiacraftApp::preferences_command,
    DiacraftApp::insert_command,
    DiacraftApp::diagrams_command,
    DiacraftApp::tools_command,
    DiacraftApp::review_command,
];

/// The window's commands, in the order they are listed.
pub const UI_COMMANDS: &[UiCommand] = &[
    UiCommand { id: "view.zoomIn", label: "Zoom In", menu: &["View"], shortcut: Some("Cmd+="), params: "none" },
    UiCommand { id: "view.zoomOut", label: "Zoom Out", menu: &["View"], shortcut: Some("Cmd+-"), params: "none" },
    UiCommand {
        id: "view.zoom",
        label: "Zoom",
        menu: &["View"],
        shortcut: None,
        params: "percent: number, the zoom in percent from 1 to the page's top, at least 1000. A number past either end stops there; x: number, a screen x to zoom about (optional); y: number, a screen y to zoom about (optional, with x)",
    },
    UiCommand { id: "view.fitPage", label: "Fit Page to Window", menu: &["View"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.find",
        label: "Find",
        menu: &["Home", "Editing", "Find"],
        shortcut: Some("Cmd+F"),
        params: "mode: text, find or replace, default find (or the mode the open dialog has): the dialog to open, a floating window that does not shade \
                 the drawing area. An open one changes to it and keeps what was typed; what: text, optional, for Find what; with: text, optional, for \
                 Replace with; scope: text, optional, selection, page or all; in: array of text, shape_data, shape_name or user_cell, optional. It is what \
                 the Find dialog looks in, and the Replace dialog replaces shape text; match_case: true or false, optional; whole_words: true or false, \
                 optional; action: text, optional, next, replace or replace_all. It does what the button of that name does. Find Next runs `edit.find` \
                 from the match the dialog is at, then shows its page and selects its shape. Replace runs `edit.replace` of that match and goes on. \
                 Replace All runs `edit.replace` for every match as one undo step. The answer's `find` says what it did; close: true to close the dialog",
    },
    UiCommand { id: "view.fitWidth", label: "Page Width", menu: &["View"], shortcut: None, params: "none" },
    UiCommand {
        id: "view.pageBreaks",
        label: "Page Breaks",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the box is toggled (View, Show, Page Breaks). It is the drawing's own setting: one `page_breaks.set`, which a save keeps and which is no undo step. On draws the lines where the page passes the printer paper",
    },
    UiCommand {
        id: "window.relayout",
        label: "Re-Layout Page",
        menu: &["Design", "Layout"],
        shortcut: None,
        params: "style: text, optional, flowchart, hierarchy, compact_tree, radial or circular; direction: text, optional, the direction of the style (page.relayout); alignment: text, optional, \
                 for a hierarchy; spacing: number, optional. It is in paper inches; connector_style: text, optional; appearance: text, optional; apply_routing: true or false, optional; \
                 enlarge_page: true or false, optional. It runs `page.relayout` for the shapes selected on the page on view, or for the whole page when none is, and what is selected stays selected",
    },
    UiCommand {
        id: "window.relayoutOptions",
        label: "More Layout Options",
        menu: &["Design", "Layout"],
        shortcut: None,
        params: "close: true to close the Configure Layout dialog without sending anything, and without it the dialog opens with what the page's layout cells say (Apply and OK run `page.relayout`)",
    },
    UiCommand { id: "window.autoSpace", label: "Auto Space", menu: &["Home", "Arrange", "Position"], shortcut: None, params: "none" },
    UiCommand { id: "window.autoAlign", label: "Auto Align", menu: &["Home", "Arrange", "Align"], shortcut: None, params: "none" },
    UiCommand { id: "window.autoAlignAndSpace", label: "Auto Align & Space", menu: &["Home", "Arrange", "Position"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.spacingOptions",
        label: "Spacing Options",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Spacing Options dialog without sending anything, and without it the dialog opens with the page's two spaces (OK runs `page.spacing`)",
    },
    UiCommand {
        id: "arrange.distribute",
        label: "Distribute Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "how: text, what is made even for three or more shapes selected. Across the page: space_across (the gaps between them), left, center or right. Down it: space_down, top, middle or bottom. The undo step is Distribute Horizontal Spacing for space_across, \
                 Distribute Vertical Spacing for space_down and Distribute Shapes for the others; guides: true or false, optional. True glues each shape to a guide of its own, so moving the first or last guide spaces the others again (`shape.distribute` with `guides`)",
    },
    UiCommand {
        id: "arrange.array_shapes",
        label: "Array Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Array Shapes dialog without sending anything, and without it the dialog opens on the shapes selected (OK runs `shape.array`)",
    },
    UiCommand {
        id: "arrange.move_shapes",
        label: "Move Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Move Shapes dialog without sending anything, and without it the dialog opens on the shapes selected (Apply and OK run `shape.move_by`)",
    },
    UiCommand {
        id: "window.distributeShapes",
        label: "More Distribute Options",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Distribute Shapes dialog without sending anything, and without it the dialog opens. It opens with Horizontal Space pressed, and one of its eight buttons is pressed at a time (OK runs `shape.distribute`, with `guides` when its box is ticked)",
    },
    UiCommand {
        id: "arrange.moveOffPageBreaks",
        label: "Move off Page Breaks",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "arrange.avoidPageBreaks",
        label: "Avoid Page Breaks",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "on: true or false, and without it the page's box is toggled (`page.avoid_page_breaks`)",
    },
    UiCommand {
        id: "arrange.rotate_diagram",
        label: "Rotate Diagram",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "how: text, rotate_right, rotate_left, flip_horizontal or flip_vertical: `shape.rotate_diagram` of the shapes selected, or of every joined set of the page when none is",
    },
    UiCommand {
        id: "window.shapeReports",
        label: "Shape Reports",
        menu: &["Review", "Reports"],
        shortcut: None,
        params: "close: pass true to close the Reports dialog, which changes nothing. Otherwise it opens on the first report or keeps the one chosen. Its \
                 Run opens the Run Report step for the report chosen. There OK with Table on the page calls `report.run` with place true on the page on \
                 view, OK with CSV file calls `report.export`, and Close changes nothing; report: text, optional. The id or the name of a report of \
                 `report.list` to choose in the dialog; run: pass true to open the Run Report step, without which the list of reports is shown",
    },
    UiCommand {
        id: "window.compareDrawings",
        label: "Compare Drawings",
        menu: &["Review", "Compare"],
        shortcut: None,
        params: "other: text, optional, the path of the other drawing. It is compared with the drawing on view at once, as OK of the dialog does, on a copy of \
                 the drawing and off the window's thread. The Compare pane opens, and without it the dialog opens; this_is: text, optional, newer (the default) \
                 or older, which of the two the drawing on view is (the dialog's Compare type); scope: text, optional, drawing (the default) or org. Org is \
                 Compare Organization Data: the dialog is titled so, and only the positions of an organization chart are compared; again: true to compare again \
                 with what the last comparison asked. It is Compare Again; results: text, optional, a path that ends in .csv. It compares again and writes the \
                 items there (Save Results, whose button asks the chooser for the path); choose: whole number, optional, the number from 0 of a line of the \
                 Compare pane to show. Its page is brought up and its shape selected; close: true to close the dialog and the pane, which changes nothing",
    },
    UiCommand {
        id: "window.quickImport",
        label: "Quick Import",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "close: true to close Quick Import, which changes nothing, and without it the box that takes a file opens. Done imports it with `data.import` and brings up the External \
                 Data window. When the build has `data.autolink`, Done links with it the rows to the shapes of the page on view whose text is a value of the data. It shows how far it got",
    },
    UiCommand {
        id: "window.dataSelector",
        label: "Custom Import",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "close: true to close the Data Selector, which changes nothing, and without it the Data Selector opens on its first page. Its \
                 pages choose a file, its worksheet or range or its delimiter, the columns, rows and key, and Finish sends one `data.import`",
    },
    UiCommand {
        id: "window.zoomDialog",
        label: "Zoom",
        menu: &["View", "Zoom"],
        shortcut: None,
        params: "close: pass true to close the Zoom dialog without changing the zoom. Otherwise it opens at the current zoom. (OK runs `view.zoom` for a listed percentage or a typed one, \
                 `view.fitWidth` for Page width and `view.fitPage` for Whole page, and Cancel changes nothing)",
    },
    UiCommand {
        id: "window.rulerGrid",
        label: "Ruler & Grid",
        menu: &["View", "Show"],
        shortcut: None,
        params: "close: true to close the Ruler & Grid dialog without sending anything, and without it the dialog opens on the page on \
                 view with what its cells say, per axis. OK sends one `page.ruler_grid` with the fields that were changed, and none \
                 when nothing was. A value out of range is refused in words with the dialog left open. Cancel and Escape send nothing",
    },
    UiCommand {
        id: "window.colorsDialog",
        label: "More Colors",
        menu: &["Home", "Shape Styles", "Fill"],
        shortcut: None,
        params: "target: text, the colour to choose, as the palette's key names it: fill, line, color (the text), stop_color, line_stop_color, fill_background, shadow_color, glow_colour, \
                 depth_colour, contour_colour or background_color (the ground of the page's background design). It may be theme_accent1 to theme_accent6, theme_dark, theme_light or \
                 theme_background, a colour of the open `New Theme Colors` dialog. It may be data_graphic_fill or data_graphic_text, the fill or text colour of the Color assignments row \
                 last used in the open Edit Item dialog. And without it the dialog is not opened; close: true to close the Colors dialog without changing anything. OK sends one \
                 `format.shape`, `format.text`, `format.gradient`, `format.shadow`, `format.glow`, `format.bevel` or `format.backgroundColor` with the colour as #rrggbb, a fixed colour \
                 that goes first in Recent Colors. For a colour of `New Theme Colors` or of Edit Item, OK only gives the colour to that dialog. Cancel and Escape change nothing",
    },
    UiCommand {
        id: "window.dataGraphicItem",
        label: "Edit Item",
        menu: &["Data", "Data Graphics", "Configure"],
        shortcut: None,
        params: "name: text, the data graphic the item is in (data_graphic.list names them), needed unless close is true; index: whole number, optional, \
                 the item to edit, counting from 1, with the Data field list greyed. Without it the dialog is titled `New Item` and its OK adds an item; \
                 close: true to close the dialog without changing anything. OK sends one `data_graphic.item`, and Cancel and Escape send nothing",
    },
    UiCommand {
        id: "window.newDataGraphic",
        label: "Create New Data Graphic",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "close: true to close the `New Data Graphic` dialog, changing nothing, and without it the dialog opens with no item, Far Right and Middle as the default \
                 position and both display options clear. `New Item` opens Edit Item to add an item to its list. OK and Apply send one `command.batch` named `New Data \
                 Graphic`, making the data graphic. With shapes selected, they ask whether to give it to them in the same undo step. Cancel and Escape send nothing",
    },
    UiCommand {
        id: "window.editDataGraphic",
        label: "Edit Data Graphic",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "name: text, optional, the data graphic of the drawing to open on, as Edit... in the gallery's tile menu does. Only selected shapes then means the selected shapes \
                 that have it; close: true to close the Edit Data Graphic dialog without changing anything, and without it the dialog opens. It opens on the data graphic of the \
                 first shape selected that has one, and is refused when no shape selected has one. OK and Apply send one `data_graphic.edit` with the whole list of items, the \
                 default position and the two display options. With Only selected shapes chosen, that is for the shapes selected when it opened. Cancel and Escape send nothing",
    },
    UiCommand {
        id: "window.themeColors",
        label: "Create New Theme Colors",
        menu: &["Design", "Variants", "Colors"],
        shortcut: None,
        params: "edit: text, optional, the name of a set of the drawing's custom theme colors to change in the Edit Theme Colors dialog. Without it the `New Theme Colors` \
                 dialog opens with a proposed name and the colours of the page on view, which must have a theme; close: true to close the dialog, changing nothing. Apply and OK \
                 make the set with `theme.colors_new` or change it with `theme.colors_edit`, and give it to the page on view if it has a theme. Cancel and Escape send nothing",
    },
    UiCommand {
        id: "view.pan",
        label: "Pan",
        menu: &["View"],
        shortcut: None,
        params: "dx: number, points to move the page to the right; dy: number, points to move it down",
    },
    UiCommand {
        id: "view.grid",
        label: "Grid",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the grid is toggled",
    },
    UiCommand {
        id: "view.rulers",
        label: "Ruler",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the rulers are toggled",
    },
    UiCommand {
        id: "view.guides",
        label: "Guides",
        menu: &["View", "Show"],
        shortcut: None,
        params: "on: true or false, and without it the guides are toggled",
    },
    UiCommand {
        id: "view.connectionPoints",
        label: "Connection Points",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "on: true or false, and without it the connection points are toggled. On, the connection points of the shapes in view \
                 are marked whatever the tool. Off, they are marked only while the Connector tool is on or a connector's end is dragged",
    },
    UiCommand {
        id: "view.autoConnect",
        label: "AutoConnect",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "on: true or false, and without it the box is toggled (View, Visual Aids, AutoConnect: the drawing's own setting, one `autoconnect.set` which a save keeps, and on means \
                 the pointer resting on a shape shows its four arrows). Refused while the program-wide setting is off",
    },
    UiCommand {
        id: "window.enableAutoConnect",
        label: "Enable AutoConnect",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is toggled (File, Options, Advanced, Enable AutoConnect: the program-wide setting, on at first and not saved, and off means no \
                 drawing shows arrows and the View box is greyed out)",
    },
    UiCommand {
        id: "window.snapGlue",
        label: "Snap & Glue",
        menu: &["View", "Visual Aids"],
        shortcut: None,
        params: "tab: text, General or Advanced: the Snap & Glue dialog opens on it with the document's settings (OK sends one `snap.set` with what was changed, the options and the six \
                 snap strengths); close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.layerProperties",
        label: "Layer Properties",
        menu: &["Home", "Editing", "Layers"],
        shortcut: None,
        params: "close: true to close the Layer Properties dialog without sending anything, and without it the dialog opens on the layers of the page \
                 on view. OK and Apply send one `command.batch` of `layer.delete`, `layer.set` and `layer.add` for what was changed, and Cancel nothing",
    },
    UiCommand {
        id: "window.defineShapeData",
        label: "Define Shape Data",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "set: text, optional, the name of a shape data set, to open the dialog on the set's fields and not a shape's. OK then sends one `shapedata.set_define`, \
                 and the Define... button of the Shape Data Sets window runs it so; close: true to close the Define Shape Data dialog without sending anything, and \
                 without it the dialog opens. It opens on the fields of the one shape selected, hidden ones too. OK sends one `shapedata.define` with the whole list, \
                 and Cancel nothing. The shape's right-click menu (Data, Define Shape Data) and the Shape Data window's own menu open it",
    },
    UiCommand {
        id: "window.dataField",
        label: "Choose Data Field",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "field: text, optional, the label of a data field of the page on view: it is highlighted in Data Graphic Fields, and the Data Graphics gallery, Position and Configure act on it. \
                 Without it no field is highlighted",
    },
    UiCommand {
        id: "window.dataGraphicPosition",
        label: "Position",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "horizontal: text, optional, far_left, left_edge, left, center, right, right_edge or far_right; \
                 vertical: text, optional, above, top_edge, top, middle, bottom, bottom_edge or below. \
                 Moves the data graphic items of the field highlighted in Data Graphic Fields, on the shapes selected, to the place or the pair of places given (the presets of the Position menu give both). \
                 Greyed with no shape selected, where `data_graphic.position` without `ids` still moves every shape of the page that shows the field",
    },
    UiCommand { id: "window.dataGraphicConfigure", label: "Configure", menu: &["Data", "Data Graphics"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.renameDataGraphic",
        label: "Rename Data Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing, not needed with close; \
                 close: true to close the dialog without renaming anything. Opens the Rename Data Graphic dialog, as Rename... in the gallery's tile menu does: its Name box holds the name, OK sends one \
                 `data_graphic.rename` and Cancel nothing",
    },
    UiCommand {
        id: "window.deleteDataGraphic",
        label: "Delete Data Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing, not needed with close; \
                 close: true to close the question without deleting anything. Asks Yes or No whether to delete a data graphic that shapes use, as Delete in the gallery's tile menu does. Yes sends one \
                 `data_graphic.delete` and No nothing. A data graphic no shape uses is deleted at once",
    },
    UiCommand {
        id: "window.dataGraphicSelect",
        label: "Select Shapes that use this Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing. It selects the shapes of the page on view that have it, and is refused where none has",
    },
    UiCommand {
        id: "window.addShapeDataSet",
        label: "Add Shape Data Set",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "close: true to close the Add Shape Data Set dialog without sending anything, and without it the dialog opens (OK sends one `shapedata.set_add`, and Cancel nothing). The Add... button of the \
                 Shape Data Sets window opens it",
    },
    UiCommand {
        id: "window.deleteShapeDataSet",
        label: "Delete Shape Data Set",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "name: text, the set to ask about, not needed with close; \
                 close: true to close the question without deleting anything. Asks Yes or No whether to delete the set, as the Delete button of the Shape Data Sets window does (Yes sends one \
                 `shapedata.set_delete`, No nothing)",
    },
    UiCommand {
        id: "window.askShapeData",
        label: "Ask for Shape Data",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "id: whole number, the shape (not needed with close); page: whole number, optional, the page's id (default: the page on view); close: true to close \
                 the card, sending nothing. It opens the card a drop asks: the shape's fields that have Ask on drop, each with an editor of its type. OK sends one \
                 `shapedata.set` of the values changed, and Cancel nothing. A shape with no field that asks opens nothing. The Shapes window runs it after each drop",
    },
    UiCommand {
        id: "window.linkData",
        label: "Link Data",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first set); close: true to close \
                 the wizard, sending nothing, and without it the Automatic Link wizard opens. Its first page asks which shapes, all of the page's or the ones \
                 selected. Its second asks which Data Column equals which Shape Field and whether to Replace existing links. Finish sends one `data.autolink`",
    },
    UiCommand { id: "window.refreshAll", label: "Refresh All", menu: &["Data", "External Data"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.refreshData",
        label: "Refresh Data",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it, which is selected in the list; close: true to close the \
                 box, which changes nothing, and without it the Refresh Data box opens. It lists each data set with when it was last refreshed and \
                 how its last refresh went. It has Refresh, Refresh All, Stop, Configure..., Show this dialog box on file open, Close and Help",
    },
    UiCommand {
        id: "window.configureRefresh",
        label: "Configure Refresh",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first data set); close: \
                 true to close the box without sending anything, and without it Configure Refresh opens. OK sends one `data.configure_refresh`. Change \
                 Data Source... first warns that replacing the source might break existing shape links, then opens the Data Selector on its file page",
    },
    UiCommand {
        id: "window.autolinkAfterRefresh",
        label: "Autolink After Refresh",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "on: true or false, optional, whether Autolink After Refresh is ticked, and without it the box is turned the other way. While it is ticked, the refreshes the window makes ask \
                 `data.refresh` to link the rows they add to shapes of the page on view. They link by the rules of the data set's last Link Data run, and the Automatic Link wizard opens when it has none",
    },
    UiCommand {
        id: "window.selectMatchingRow",
        label: "Select Matching Row",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set; shape: whole number, optional, the shape in conflict; page: whole number, optional, the id of the \
                 shape's page. Left out, the shape selected in the Refresh Conflicts pane, else the first shape whose row cannot be told from another; close: true to \
                 close the box, and without it the box opens. It lists the rows the shape could be linked to, and OK sends one `data.resolve` with action row",
    },
    UiCommand {
        id: "window.linkRow",
        label: "Link to Selected Shapes",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, a data set's id as data.sets lists it (not needed with close); row: whole number, \
                 a row's id as data.rows lists it (not needed with close); shapes: array of 1 to 5000 whole numbers, \
                 optional. The shapes to link to the row (default: the shapes selected); page: whole number, \
                 optional, the id of the shapes' page (default: the page on view); replace: true or false, optional, \
                 as data.link takes it. Left out, a shape that holds another row of the set is asked about where the \
                 set's link replace rule is prompt, and otherwise nothing is asked. In the question, Replace links \
                 the shapes and Cancel changes nothing; close: true to close the question without linking",
    },
    UiCommand { id: "window.unlinkFromRow", label: "Unlink from Row", menu: &["Data", "External Data"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.assignLayer",
        label: "Assign to Layer",
        menu: &["Home", "Editing", "Layers"],
        shortcut: None,
        params: "close: true to close the Assign to Layer dialog without sending anything, and without it the dialog opens for the shapes selected. Each layer is ticked, \
                 clear or mixed by how many of them are on it. OK sends one `command.batch` of `layer.add` and `layer.assign` for what was changed, and Cancel nothing",
    },
    UiCommand {
        id: "window.containerAdd",
        label: "Add Container",
        menu: &["Insert", "Diagram Parts", "Container"],
        shortcut: None,
        params: "style: text, optional, one of the ids container.styles lists (default strip). The container goes round the shapes selected \
                 and holds them. With none selected, an empty one is dropped in the middle of the view. The container it makes is selected",
    },
    UiCommand {
        id: "window.containerDo",
        label: "Container",
        menu: &["Container Format"],
        shortcut: None,
        params: "op: text, what to do to the containers selected (add_member: to the shapes selected): style, heading, margin, fit, auto_resize, \
                 lock, disband, select_contents or add_member; value: text, optional, what the operation takes. A style id (style), top or right \
                 or bottom or left or rotate (heading), none or narrow or medium or wide or inches (margin), none or expand or fit (auto_resize)",
    },
    UiCommand {
        id: "window.connectionPointsDo",
        label: "Double or Halve Connection Points",
        menu: &["Home", "Tools"],
        shortcut: None,
        params: "action: text, double or halve (the engine's `shape.connection_points`). Double adds a point in the middle of each portion of the edge and moves \
                 no existing point. Halve takes away the points of the last doubling and never an original point; target: text, optional, pointer, all or menu. \
                 Pointer, the default, is the edge under the pointer, else every edge of the shapes selected, as Ctrl+Alt+K and Ctrl+Alt+Shift+K do. All is \
                 every edge of the shapes selected, as the ribbon's rows do. Menu is the edge at the right click that opened the menu, else every edge, as the \
                 right-click rows do. It is refused in words when it would change nothing (the rows are greyed then), and the status bar says what changed",
    },
    UiCommand {
        id: "window.connectionMinGap",
        label: "Minimum Distance Between Doubled Connection Points",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "inches: number, paper inches from 0.01 to 2 (0.254 mm to 50.8 mm), the least distance between the points a doubling makes. An edge whose added points would be closer is not doubled. It is the \
                 program-wide setting, 3 mm at first, saved with the person's settings and no edit of the drawing. It is sent as `min_gap` with every doubling and read for every enabled state (File, Options, Advanced)",
    },
    UiCommand {
        id: "window.recentNumber",
        label: "Show This Number of Recent Documents",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "count: whole number from 0 to 50, how many recent drawings the File views show. Home shows the first ten at most, the Open view this many, and 0 none. The list keeps \
                 every entry, and the favourites show whatever the number. It is the program-wide setting, 50 at first, saved with the person's settings (File, Options, Advanced)",
    },
    #[cfg(not(target_arch = "wasm32"))]
    UiCommand {
        id: "window.recoveryInterval",
        label: "AutoRecover Interval",
        menu: &["File", "Options", "Save"],
        shortcut: None,
        params: "minutes: whole number from 0 to 120, how many minutes pass between the desktop program's recovery copies of a drawing with unsaved changes, and 0 writes none. The Save page's box takes 1 to 120 and its check box maps to 0. The person's setting, 10 at first, saved with the settings (File, Options, Save)",
    },
    #[cfg(not(target_arch = "wasm32"))]
    UiCommand { id: "window.recover", label: "Recover Drawings", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.swimlaneDo",
        label: "Swimlanes",
        menu: &["Cross-Functional Flowchart"],
        shortcut: None,
        params: "op: text, what to do to the lane, the phase or the structure selected, or to the page's first structure with none selected. It is insert (a swimlane before or after the lane selected, or at the end), separator \
                 (splits the phase selected, or the last), orientation or direction. Direction runs the structure from the left or the right (`swimlane.direction`, one undo step \"Change Direction\"). It may be rotate_label, \
                 earlier or later (the lane selected moves one place), or style, the Style gallery's look on the structure (`swimlane.style`, one undo step \"Apply Style\"); value: text, optional. It is before or after \
                 (insert), horizontal or vertical (orientation), left_to_right or right_to_left (direction) or one of the Style gallery's ids, such as no-fill-1 or side-fill-2 (style). The lane or phase it adds is selected",
    },
    UiCommand {
        id: "window.orgChartDo",
        label: "Org Chart",
        menu: &["Org Chart"],
        shortcut: None,
        params: "op: text, what the Org Chart tab does: layout, relayout, style, family, arrange, picture, picture_delete or picture_hide; value: text, optional, what the operation takes. One of the six layouts of \
                 orgchart.layout (layout), default or an id of orgchart.styles (style), an id of orgchart.change_family (family), or horizontal, vertical_right, vertical_left or inherit (arrange, to the position \
                 selected); path: text, optional, the picture file. It is for picture, to the position selected. Without it a person's click shows the file chooser, as Insert, Pictures does, and a program's call is refused in words. The page is the one on view",
    },
    UiCommand {
        id: "window.orgChartAutoLayout",
        label: "Apply Automatic Layouts to Shape Styles",
        menu: &["Org Chart", "Shapes", "Change Style"],
        shortcut: None,
        params: "on: true or false, and without it the mark is turned. Checked, a family chosen in Change Style is laid out again as a second undo step, Layout, after Apply Style, \
                 and cleared, every position keeps its centre. The mark is the window's own (provisional), checked when the window opens",
    },
    UiCommand {
        id: "window.ribbon",
        label: "Collapse the Ribbon",
        menu: &["Window"],
        shortcut: Some("Cmd+F1"),
        params: "collapsed: true or false, and without it the ribbon is toggled",
    },
    UiCommand {
        id: "window.shapes",
        label: "Shapes Window",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "shown: true or false, and without it the Shapes window is toggled",
    },
    UiCommand {
        id: "window.stencil",
        label: "Show a Stencil",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "stencil: text, the id or the name of a stencil in `stencil.list`: the Shapes window shows its masters",
    },
    UiCommand {
        id: "window.shapeFilter",
        label: "Filter this stencil",
        menu: &["Window", "Shapes"],
        shortcut: None,
        params: "query: text, case-insensitive substring of current stencil master names (scan at most 4096 input Unicode characters, CR/LF become spaces, other controls are removed, then cap at 128 Unicode characters)",
    },
    UiCommand {
        id: "shapes.search",
        label: "Search for Shapes",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "text: text, optional, the words to look for in the names and search words of the masters of every stencil (at most 128 characters, whole words, any case). The results show as the stencil `search`: one heading for each stencil with a match, the open stencils first and each run in the order of the names. Each shows its first four results in the order of theirs (`shapes.moreResults` shows them all). Blank text clears the search and shows the stencil shown before it. Without `text`, the words of the last search are searched again; mode: text, optional, `all` (the default, a master must have every word) or `any` (one word is enough)",
    },
    UiCommand {
        id: "shapes.moreResults",
        label: "More Results",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "stencil: text, the id of a stencil that has results in the search that is shown (a group of `stencil.search`): its heading shows all of them. Refused in words when no search is shown, the stencil has no result or all of its results are shown",
    },
    UiCommand {
        id: "shapes.openStencil",
        label: "Open Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "path: text, optional, the stencil file (.diacraft-stencil, .vssx or .vssm) to open (the stencil is then the one the Shapes window shows). Without it a person's click shows the file dialog, and a program's call is refused in words",
    },
    UiCommand {
        id: "shapes.closeStencil",
        label: "Close Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of an open stencil (see `stencil.list`), a built-in one or one opened from a file: it leaves the title list, and More Shapes opens a built-in one again",
    },
    UiCommand {
        id: "shapes.retryStencil",
        label: "Try Again",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of a built-in stencil whose file could not be loaded in the browser (the Shapes window shows why, under its title): the file is asked for once more, and the gallery shows Loading until it comes. Refused in words for a stencil that has not failed",
    },
    UiCommand {
        id: "shapes.moveStencil",
        label: "Move Stencil",
        menu: &["Home", "Shapes", "More Shapes"],
        shortcut: None,
        params: "id: text, the id of a stencil in the title list (not Quick Shapes or the search results); to: whole number, optional. The place it takes among the stencils, from 0; by: whole number, optional, how many places it moves, negative for up. Give to or by, one of them",
    },
    UiCommand { id: "shapes.insertSelected", label: "Insert Selected Shapes", menu: &["Home", "Shapes"], shortcut: None, params: "none" },
    UiCommand {
        id: "shapes.copy",
        label: "Copy Masters",
        menu: &["Home", "Shapes"],
        shortcut: None,
        params: "master: text, optional, the id of one master to copy, and without it the masters selected in the Shapes window are copied; stencil: text, optional, the id of the stencil of master as shape.drop takes it",
    },
    UiCommand {
        id: "window.paneFloat",
        label: "Float Window",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "pane: text, shapes (the Shapes window) or a pane as window.pane names it, size_position and so on or its title. The Help pane stays \
                 docked; floating: true to float it over the drawing, opening it if it is closed. False docks it, and without it a window that is \
                 docked floats and one that floats docks; x: number, optional. The distance in points from the left of the program window to the left \
                 of the floating window; y: number, optional. The distance in points from the top of the program window to its top; width: number, \
                 optional, its width in points; height: number, optional, its height in points. What is left out is where and as large as the window \
                 floated last, or as it is docked. The window is kept whole inside the program window and never smaller than its least size",
    },
    UiCommand {
        id: "window.shapesTips",
        label: "Show Shapes Window ScreenTips",
        menu: &["View", "Task Panes"],
        shortcut: None,
        params: "shown: true or false, and without it the tooltips of the Shapes window's tiles are turned on or off",
    },
    UiCommand {
        id: "window.screentipStyle",
        label: "ScreenTip Style",
        menu: &["File", "Options", "General"],
        shortcut: None,
        params: "style: descriptions, names or none. What the tips of the ribbon, the Quick Access Toolbar, menus and the File view show: the feature descriptions and Learn more (the default), the names and why a control is off, or no tip. One of the person's settings",
    },
    UiCommand {
        id: "window.otherTips",
        label: "Show Other ScreenTips",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "shown: true or false, and without it the setting is turned on or off. The tips that neither the ScreenTip style nor Show Shapes window ScreenTips governs: those of the status bar, the panes, the page tabs, the dialogs and the hover texts a drawing carries. One of the person's settings, on at first",
    },
    UiCommand {
        id: "window.tipKeys",
        label: "Show Shortcut Keys in ScreenTips",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "shown: true or false, and without it the setting is turned on or off: whether the title of a tip says its key in brackets. One of the person's settings, on at first",
    },
    UiCommand {
        id: "window.collapseSearch",
        label: "Collapse the Search Box by Default",
        menu: &["File", "Options", "General"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off: the title bar's search box shrinks to a magnifier. One of the person's settings, off at first",
    },
    UiCommand {
        id: "window.language",
        label: "Set Proofing Language",
        menu: &["Review", "Language"],
        shortcut: None,
        params: "close: true to close the Language window without changing anything, and without it the window opens (Review, Language, and a click on the status bar's \
                 language). It opens on the characters selected in the open text box, else on the shapes selected, else on the drawing. Its OK sends `format.text` with \
                 the language and Do not check spelling that were changed, or `document.language` for the drawing, one undo step. A program sends those commands itself",
    },
    UiCommand { id: "window.spelling", label: "Spelling", menu: &["Review", "Proofing"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.spellingAct",
        label: "Spelling Window Button",
        menu: &["Review", "Proofing"],
        shortcut: None,
        params: "action: text, ignore, ignore_all, add, change, change_all, delete, delete_all or cancel: the button pressed. It is refused in words when it \
                 cannot be done at the word shown; to: text, optional, what Change and Change All put in place of the word (default the text of Change to)",
    },
    UiCommand { id: "window.proofingOptions", label: "Proofing Options", menu: &["File", "Options", "Proofing"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.customDictionaries",
        label: "Custom Dictionaries",
        menu: &["File", "Options", "Proofing"],
        shortcut: None,
        params: "close: true to close the Custom Dictionaries window, and without it the window opens (File, Options, Proofing, Custom Dictionaries), refused while Suggest from main \
                 dictionary only is on. Its buttons send dictionary.new, dictionary.attach, dictionary.add_word, dictionary.remove_word, dictionary.clear, dictionary.set_default, \
                 dictionary.set_language and dictionary.detach",
    },
    UiCommand { id: "window.languagePreferences", label: "Language Preferences", menu: &["Review", "Language"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.displayLanguage",
        label: "Display Language",
        menu: &["File", "Options", "Language"],
        shortcut: None,
        params: "code: text, auto (the system's preferred languages) or the code of an offered language (en, de, fr and the others Options lists), in any case. The window shows it from the next frame, \
                 with no restart, and keeps it with the person's settings, auto at first. Another code is refused in words, and no dialog opens (File, Options, Language)",
    },
    UiCommand {
        id: "window.regionalFormat",
        label: "Regional Format",
        menu: &["File", "Options", "Language"],
        shortcut: None,
        params: "format: system or language. How the dates of print headers and footers are written: system by the system's regional settings, language by those of the language of the window. \
                 One of the person's settings, system at first (File, Options, Language)",
    },
    UiCommand {
        id: "window.newScreenOnLaunch",
        label: "Show New Screen on Launch",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is turned on or off. One of the person's settings, off at first, and it takes effect at the next start (File, Options, Advanced)",
    },
    UiCommand {
        id: "window.statusBar",
        label: "Customize Status Bar",
        menu: &["Window"],
        shortcut: None,
        params: "item: text, an item of the Customize Status Bar menu by its name or its key. The keys are page_number, width, height, length, angle, language, permissions, macro_recording, upload_status, zoom_to_fit, pan_zoom_window, switch_windows, view_shortcuts, zoom_slider or zoom; shown: true or false, and without it the item is turned. It is one of the person's settings, and nothing of the drawing",
    },
    UiCommand {
        id: "window.tab",
        label: "Open a Ribbon Tab",
        menu: &["Window"],
        shortcut: None,
        params: "tab: text, the label of the tab (Home, Insert, ...)",
    },
    UiCommand { id: "window.theme", label: "Theme", menu: &["Window"], shortcut: None, params: "theme: text, light or dark" },
    UiCommand {
        id: "window.backstage",
        label: "File View",
        menu: &["File"],
        shortcut: None,
        params: "page: text, `Home`, `New`, `Open` (not in the browser version), `Info` or `Print` to open the File view on it, or `close` to leave it",
    },
    UiCommand {
        id: "window.customProperties",
        label: "Custom Properties...",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the Custom Properties dialog without sending anything, and without it the dialog opens on the drawing's custom properties (OK sends one \
                 `document.set_properties` with the rows changed, and Cancel nothing)",
    },
    UiCommand {
        id: "window.openView",
        label: "Open",
        menu: &["File"],
        shortcut: Some("Cmd+O"),
        // The File view opens on its Open page with the Recent place chosen and the first recent drawing focused; Ctrl+F12 runs file.open's dialog. Not in the browser
        // version, which has no Open page: there Ctrl+O is the page's file chooser.
        params: "none",
    },
    UiCommand {
        id: "window.recent",
        label: "Recent Drawings",
        menu: &["File", "Open"],
        shortcut: None,
        params: "action: text, list, open or remove. `list` answers the recent drawings, most recent first, as drawings (each with path, name, at and favorite) and count. \
                 Through the control channel with --automation-read-root, it answers only those inside the read roots. `open` opens the drawing at path as file.open does, \
                 with no question about unsaved changes and nothing put on the list. Only what a person opens in the window is listed. `remove` takes path off the list of \
                 recent drawings and the favourites, and leaves the file where it is; path: text, the drawing's path as the list keeps it, for open and remove",
    },
    UiCommand {
        id: "window.templateDetail",
        label: "Template Detail",
        menu: &["File", "New"],
        shortcut: None,
        params: "template: text, optional, the id of a template in template.list. The File view opens on `New` with the detail of that template in place \
                 of the gallery, the page a press on its tile shows. Create makes the drawing and Close goes back; close: true to go back to the gallery",
    },
    UiCommand {
        id: "window.sampleDetail",
        label: "Sample Detail",
        menu: &["File", "New"],
        shortcut: None,
        params: "sample: text, optional, the id of a sample in sample.list: the File view opens on `New`, Sample Diagrams, with the \
                 information pane of that sample (Open makes the drawing and Close goes back); close: true to close the information pane",
    },
    UiCommand {
        id: "print.set",
        label: "Print Settings",
        menu: &["File", "Print"],
        shortcut: None,
        params: "printer: text, the name of a printer in the window state's print.printers. Or `pdf` to save what would be printed as a file; copies: whole \
                 number, 1 to 999; collate: true or false; two_sided: text, default, off, long or short; color: text, color or grayscale; pages: text, what \
                 to print. It is all (Print All Pages), current (Print Current Page), view (Current View, the part of the page on view the drawing area \
                 shows), selection or custom. Selection is Print Selection, the shapes selected on the page on view, refused with nothing selected. Custom \
                 is Custom Print, the pages from `from` to `to`; from: whole number, Custom Print's first page, counted from 1 among the pages that print. \
                 Giving it chooses Custom Print; to: whole number, Custom Print's last page, at most the number of pages that print. Giving it chooses \
                 Custom Print; sheet: whole number, the sheet to show in the preview, from 1; zoom: number of percent from 25 to 400, or the text `fit`",
    },
    UiCommand {
        id: "print.start",
        label: "Print",
        menu: &["File", "Print"],
        shortcut: None,
        params: "path: text, the file to write when the destination is a PDF a program names it, and the window opens no dialog for it. Leave it out when the destination is a printer",
    },
    UiCommand {
        id: "window.headerFooter",
        label: "Edit Header & Footer",
        menu: &["File", "Print"],
        shortcut: None,
        params: "close: true to close the Edit Header & Footer dialog without sending anything, and without it the dialog opens on the drawing's print header and footer (OK sends \
                 one `file.set_print_header_footer` with what was changed, and Cancel nothing)",
    },
    UiCommand {
        id: "window.developer",
        label: "Show the Developer Tab",
        menu: &["Window"],
        shortcut: None,
        params: "on: true or false, and without it the tab is toggled",
    },
    UiCommand {
        id: "window.developerMode",
        label: "Run in Developer Mode",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting turns the other way. One of the person's settings, off at first and kept with them, and in no drawing. It is not the Developer tab, which `window.developer` shows",
    },
    UiCommand {
        id: "window.keyTips",
        label: "KeyTips",
        menu: &["Window"],
        shortcut: None,
        params: "show: true or false, optional. True shows the first level of the ribbon's KeyTips as the key that shows them does (over the File view, that view's boxes). False hides the boxes of whatever level shows, with the menu or folded group's card they are in. Without it they turn the other way. On a Mac desktop that holds only once window.macKeyTips chose a key, and not with a dialog or Presentation Mode over the window",
    },
    UiCommand {
        id: "window.macKeyTips",
        label: "Show KeyTips With",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "key: off, option or shift_option. What shows the ribbon's KeyTips on a Mac: nothing (the default), a tap of Option, or a tap of Shift with Option. One of the person's settings, in the desktop version on a Mac only",
    },
    UiCommand {
        id: "window.shapesheet",
        label: "Show ShapeSheet",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "of: text, shape or page or document or style or master, and without it the sheet of the first shape \
                 selected, or of the page on view when none is; id: whole number. The shape (of shape), or the shape of \
                 the master (of master); page: whole number. The page of the shape, or the page itself (of page), \
                 default the page on view; style: whole number, the style (of style); master: whole number, the master \
                 (of master). Its page sheet opens unless id names a shape of it. It opens the sheet in a tab of the \
                 sheet area, or brings forward the tab that shows that sheet already, and gives the sheet the focus",
    },
    UiCommand {
        id: "window.sheetTab",
        label: "Show a ShapeSheet Tab",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "tab: whole number from 0, or text, the title of the tab: the tab comes on top",
    },
    UiCommand {
        id: "window.sheetClose",
        label: "Close a ShapeSheet Tab",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "tab: whole number from 0, or text, the title of the tab, and without it the tab on top: the tab closes, and the sheet area goes with the last one",
    },
    UiCommand {
        id: "window.sheetDock",
        label: "Dock the ShapeSheet",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "at: text, below or beside or fill: where the sheet area sits (beside is shown below while the middle band is narrower than 640 points)",
    },
    UiCommand {
        id: "window.sheetView",
        label: "Formulas and Values",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "formulas: true or false, whether a cell box shows its formula; values: true or false, whether it shows its value (both are on at first, and at least one stays on)",
    },
    UiCommand {
        id: "window.sheetSections",
        label: "Show Sections",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "shown: array of text, the names of the sections to show, as the sheet names them (Shape Transform, Geometry1, User), the others being hidden, and without it every section shows",
    },
    UiCommand {
        id: "window.sheetCollapse",
        label: "Fold or Open a Section",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "section: text, the name of a section of the sheet on top, in any letter case; open: true or false, and without it the section is folded or opened the other way",
    },
    UiCommand {
        id: "window.sheetSelect",
        label: "Select a Cell of the ShapeSheet",
        menu: &["ShapeSheet Design", "View"],
        shortcut: None,
        params: "cell: text, the reference of a cell as `sheet.read` gives it in `ref` (Width, Geometry1.X2, \
                 Prop.Cost.Value). With section, it is the name of a cell of it; section: text, the name of a section \
                 of the sheet on top; row: whole number or text. It is a row of the section as `sheet.read` gives it \
                 (a number, or a name), and with no cell the whole row is selected. The selection is brought on view",
    },
    UiCommand {
        id: "window.sheetEdit",
        label: "Edit a ShapeSheet Cell",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "text: text, the formula to type in the selected cell. It begins an edit there, or replaces the text of the open edit; commit: \
                 true, the edit is committed as the formula bar's accept does it. That is one sheet.set_cell, and the selection stays; cancel: \
                 true, the edit is given up and nothing is sent. With none of them an edit begins on the formula's own text. What the engine \
                 answered is in the answer's sheet.last: a refused text is an answer, with its words and the fault marked, and the edit stays open",
    },
    UiCommand {
        id: "window.sheetInsertRow",
        label: "Insert a ShapeSheet Row",
        menu: &["ShapeSheet Design", "Rows"],
        shortcut: None,
        params: "at: text, after or before, optional: where the row goes beside the selected row, after it (the default, the ribbon's Insert) or before it (the \
                 right-click menu's Insert Row). With a header or a cell of the section's own selected, the row goes at the end. It sends one sheet.add_row for the \
                 selected cell's or row's section (one undo step), selects the added row and says what it did in the footer. A refusal shows there and in sheet.last",
    },
    UiCommand { id: "window.sheetDeleteRow", label: "Delete a ShapeSheet Row", menu: &["ShapeSheet Design", "Rows"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.sheetInsertSection",
        label: "Insert a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Sections"],
        shortcut: None,
        params: "sections: array of text, optional, the labels of the sections to insert as sheet.sections lists them in can_add (Scratch, Shape Data, Geometry, \
                 Ellipse, Infinite Line). They are inserted with no card by one command.batch of sheet.add_section (one undo step). Without it the Insert Section card \
                 opens, whose OK sends the same batch for the boxes ticked and whose Cancel sends nothing; close: true to close the card without sending anything",
    },
    UiCommand {
        id: "window.sheetDeleteSection",
        label: "Delete a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Sections"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "window.sheetEditFormula",
        label: "Edit a ShapeSheet Formula",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "text: text, optional, the formula to put in the Edit Formula card, which opens on the selected cell when it is not open; commit: true to \
                 commit what the card holds as OK does. That is one sheet.set_cell with force, and a refused text keeps the card open with the fault marked \
                 and the engine's words; close: true to close the card as Cancel does. With none of them the card opens on the selected cell's formula",
    },
    UiCommand {
        id: "window.sheetAddRow",
        label: "Add a Row to a ShapeSheet Section",
        menu: &["ShapeSheet Design", "Editing"],
        shortcut: None,
        params: "section: text, Prop or Hyperlink or Actions (or their labels Shape Data and Hyperlinks). A row is added at the end of that section of the sheet \
                 on top, as the Editing group's Shape Data, Link and Shape Action do. The section is made first, with its one row, when the sheet has none",
    },
    UiCommand { id: "window.insertPage", label: "Insert Page", menu: &["Page"], shortcut: None, params: "none" },
    UiCommand { id: "page.select", label: "Go to Page", menu: &["Page"], shortcut: None, params: "id: whole number, the id of the page to show" },
    UiCommand { id: "tool.pointer", label: "Pointer Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+1"), params: "none" },
    UiCommand { id: "tool.connector", label: "Connector Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+3"), params: "none" },
    UiCommand {
        id: "window.pane",
        label: "Task Pane",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, size_position, format_shape, pan_zoom, drawing_explorer, shape_data, shape_data_sets, comments, accessibility, issues, help, compare, data_graphic_fields, external_data or refresh_conflicts (or the pane's title, Size & Position and \
                 so on). It is the pane at the right of the drawing area. external_data is the External Data window, which is shown where it docks, as window.externalData shows it; shown: true to open it, false to close it, and without it the pane is toggled",
    },
    UiCommand {
        id: "window.externalData",
        label: "External Data Window",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "shown: true to show the External Data window, false to close it, and without it and without dock the window is toggled; dock: text, optional, bottom (below the \
                 drawing, the default) or right (a pane of the right dock). It moves the window there, open or closed as it is, and a window that opens docks where it was put last",
    },
    UiCommand {
        id: "window.externalDataArrange",
        label: "Arrange External Data",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "column: text, optional, the identity of a column of the data set as data.sets lists it, to arrange the rows by it, and left out or null for Original Order, the data set's own order. \
                 Choosing the column the rows are arranged by turns them the other way, and arranging is not a step of Undo; \
                 set: whole number, optional, the id of the data set (default: the tab in front)",
    },
    UiCommand {
        id: "window.showLinkedRow",
        label: "Show Linked Row",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "id: whole number, optional, a shape linked to a row of a data set (default: the one shape selected); page: whole \
                 number, optional, the id of the shape's page (default: the page on view); set: whole number, optional. The id of \
                 the data set whose row to go to (default: the first one in tab order that the shape is linked to). It shows the \
                 External Data window with the row's data set tab in front, and selects that row alone and scrolls it into view",
    },
    UiCommand {
        id: "window.columnSettings",
        label: "Column Settings...",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). Opens the Column Settings dialog of that data set, its first column highlighted; \
                 close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.externalDataSelect",
        label: "Select External Data Rows",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "rows: array of whole numbers, optional, the ids of rows of the data set as data.rows lists them, to \
                 select alone, and a missing row is refused. Unless the focus row is among them, the first one is the \
                 focus row. Give rows or all and not both. Selecting is no undo step; all: true, optional, selects every \
                 row of the data set; set: whole number, optional, the id of the data set (default: the tab in front)",
    },
    UiCommand {
        id: "window.showLinkedShapes",
        label: "Linked Shapes",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front); row: whole number, optional, the \
                 id of a row of it (default: the focus row of the tab); shape: whole number, optional. A shape the row is linked \
                 to, shown on its page, which comes to the front, and selected alone. Left out, every shape the row is linked to \
                 on the page on view is selected, which is More... of the row menu's Linked Shapes; page: whole number, optional. \
                 The id of the shape's page (default: the page that holds the link, and with no shape the page on view)",
    },
    UiCommand {
        id: "window.renameDataSet",
        label: "Rename Data Source",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). Shows the External Data window and opens an editor in the data set's tab, holding its name. \
                 Enter sends one data.set with rename, Escape keeps the old name, and an empty name and the name of another data set are refused; \
                 close: true to close the editor without sending anything",
    },
    UiCommand {
        id: "window.sourceProperties",
        label: "Source Properties...",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). It opens Source Properties, \
                 which says what kind of source the data set was read from, where it is, when it was last read, how many rows it \
                 holds and how many are linked. It also sets the data set's display name and its rule for linking a row to a \
                 shape that holds another of its rows (OK sends one undo step); close: true to close the dialog, sending nothing",
    },
    UiCommand {
        id: "window.help",
        label: "Help",
        menu: &["Help"],
        shortcut: Some("F1"),
        params: "topic: text, optional, the id of the topic to open. An unknown id opens the help home with a line saying so, and without it, with nothing else, the help home opens; \
                 anchor: text, optional, a heading of the topic; search: text, optional. Words to search the topics for; back: true to go back one place of the pane's history; \
                 forward: true to go forward one; close: true to close the Help pane. It opens the Help pane at the right of the drawing area, and answers what the pane shows",
    },
    UiCommand {
        id: "window.contextHelp",
        label: "Help on This",
        menu: &["Help"],
        shortcut: None,
        params: "place: text, optional, a place of the help map to open the help of (ribbon:Control, group:Group, tab:Tab, dialog:id, dialog:id/tab, pane:word, backstage:Page, \
                 window:area or cmd:command). Without it, the place F1 would take: the dialog on view, else the control, else the pane or area with the keyboard or the pointer, \
                 else the help home. It opens the Help pane, a dialog staying open, and answers what the pane shows with the place it took as `context`",
    },
    UiCommand {
        id: "window.masterHelp",
        label: "Help on a Master",
        menu: &["Help"],
        shortcut: None,
        params: "master: text, what shape.drop takes as the master; stencil: text, optional, the id of its stencil as shape.drop takes it. It opens the Help pane on the topic of stencils and \
                 masters, the Help of a master's menu in the Shapes window. For a master that names a help file of its own the pane says that DiaCraft does not open it, and the \
                 answer gives the name as `masterHelp`",
    },
    UiCommand {
        id: "window.search",
        label: "Search",
        menu: &["Help"],
        shortcut: Some("Alt+Q"),
        params: "query: text, optional, the words to put in the title bar's Search box, at most 255 characters. A longer text is cut, and without it the box keeps what it holds; run: whole number, \
                 optional, the row of the list to run, counted from 0, as Enter on it would. A row that asks a person for a file is not run; close: true to close the list and empty the box, and \
                 without it the list is opened. The answer lists the rows as the box shows them, each with its kind (command, menu, help or drawing), label, place, id, enabled, reason and key",
    },
    UiCommand {
        id: "window.altText",
        label: "Edit Alt Text",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "of: text, optional, shape (the default) or page. A shape opens the Format Shape pane at its Alt Text section, with the Title box ready for \
                 typing. A page opens Page Setup on its Alt Text tab. The shape's right-click menu and the Accessibility pane's Add Alt Text fix run it; id: \
                 whole number, optional, the shape when of is shape, shown and selected on its page. The default is the shapes selected, and with none the \
                 command is refused; page: whole number, optional, the page's id (default: the page on view for a page, the page holding the shape for a shape)",
    },
    UiCommand {
        id: "window.showFinding",
        label: "Show Accessibility Finding",
        menu: &["Review", "Accessibility"],
        shortcut: None,
        params: "rule: text, the id of the finding's rule as review.check_accessibility gives it (alt_text_missing_on_shape \
                 and the others). The finding's page is shown, its shape selected and the Accessibility pane opened; page: \
                 whole number, the id of the finding's page; shape: whole number, optional, the id of the finding's shape. \
                 A finding of a page has none; row: optional, the row of a hyperlink finding as the check gives it",
    },
    UiCommand { id: "window.checkDiagram", label: "Check Diagram", menu: &["Process", "Diagram Validation"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.showIssue",
        label: "Show Issue",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "issue: whole number, the id of the issue as process.issues lists it. The issue's page is shown, its shape selected (an issue of a page selects none) and the Issues pane opened with the issue marked",
    },
    UiCommand {
        id: "window.ignoreIssue",
        label: "Ignore This Issue",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "rule: true or false, whether the issue selected in the Issues pane or its rule is meant; on: true to ignore, false to stop ignoring. It is refused in words when no issue is selected or the issue is in the state the choice leads to",
    },
    UiCommand {
        id: "window.showIgnoredIssues",
        label: "Show Ignored Issues",
        menu: &["Process", "Diagram Validation"],
        shortcut: None,
        params: "on: true or false, optional, whether the ignored issues are listed, and without it the other way than it is (process.show_ignored)",
    },
    UiCommand {
        id: "window.newComment",
        label: "New Comment",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "id: whole number, optional, the shape the comment is for (default: the shape selected when one is, else the page); page: whole number, optional, the id of the page (default: the page on view). \
                 Opens the Comments pane with a box for the comment, and the comment is made by `comment.add` when it is posted",
    },
    UiCommand {
        id: "window.editText",
        label: "Edit Text",
        menu: &["Home", "Tools"],
        shortcut: None,
        params: "id: whole number, optional, a shape of the page on view, which is selected (default: the one shape selected). It opens the shape's \
                 text for editing in the drawing, as F2 and a double click do: all its characters selected, the edit ended by Escape, Ctrl+Enter or a \
                 click away. One `shape.set_text` is sent when the text changed, and a group whose IsTextEditTarget is FALSE opens the member on top \
                 of it. It is refused in words with nothing or several shapes selected and no id, for a guide, and for locked text (LockTextEdit)",
    },
    UiCommand {
        id: "window.showComment",
        label: "Show Comment",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "comment: whole number, the comment to show: its page is shown, its shape selected, its card opened in the Comments pane",
    },
    UiCommand {
        id: "window.stepComment",
        label: "Step Through Comments",
        menu: &["Review", "Comments"],
        shortcut: None,
        params: "forward: true for the next comment, false for the previous one, from the comment that is open (`comment.next` and `comment.previous` say how they are ordered)",
    },
    UiCommand {
        id: "window.paneDock",
        label: "Dock a Pane",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, the pane to put in a space (it is opened if it is not open); with: text, optional, another pane that is open. The \
                 pane shares its space, with tabs along the bottom, and without it the pane takes a space of its own at the bottom of the stack",
    },
    UiCommand {
        id: "window.paneTab",
        label: "Show a Pane's Tab",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, an open pane that shares a space with others: its tab comes to the top of the space",
    },
    UiCommand {
        id: "window.paneMove",
        label: "Move a Pane's Space",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "pane: text, an open pane; up: true to move its space one place up the stack, false to move it one place down",
    },
    UiCommand {
        id: "window.explorerBranch",
        label: "Fold or Unfold a Branch of Drawing Explorer",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "branch: text, foreground_pages, background_pages, styles, masters, fill_patterns, line_patterns or line_ends (or its title). Or page, \
                 shapes (a page's or a group's Shapes folder), layers (a page's Layers folder) or group; page: whole number, optional, the id of the \
                 page, needed for page, shapes, layers and group; shape: whole number, optional. The id of the group, needed for group, and for shapes \
                 it names the group's folder and not the page's; open: true to unfold it, false to fold it, and without it the branch is toggled",
    },
    UiCommand {
        id: "window.explorerPick",
        label: "Select a Shape of Drawing Explorer",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "id: whole number, the shape; page: whole number, optional, the id of its page (default: the page on view). The page is shown and the shape selected alone and brought into view. A member of a group is selected inside it, and a shape that cannot be selected is told in words",
    },
    UiCommand {
        id: "window.explorerRename",
        label: "Rename in Drawing Explorer",
        menu: &["View", "Show", "Task Panes"],
        shortcut: None,
        params: "of: text, page, shape, layer, style or master; id: whole number, its id (a layer's number); page: whole number, optional, the page of a shape or a layer (default: the page on view). Opens the name box of the row, which F2 does. A folder, a pattern and a built-in style keep their names",
    },
    UiCommand { id: "tool.area_select", label: "Area Select", menu: &["Home", "Editing", "Select"], shortcut: None, params: "none" },
    UiCommand { id: "tool.lasso_select", label: "Lasso Select", menu: &["Home", "Editing", "Select"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.selectByType",
        label: "Select by Type",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "close: true to close the dialog without selecting, and without it the Select by Type dialog opens. It lists the seven types, the two roles and the layers of the \
                 page on view, each ticked or not. OK is quiet until something is ticked, then sends one `edit.selectByType` with what is ticked. Cancel and Escape select nothing",
    },
    UiCommand {
        id: "window.protection",
        label: "Protection",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "close: true to close the dialog without writing, and without it the Protection dialog opens on the shapes selected. Under Protect, it has the boxes Width, \
                 Height, Aspect ratio, X position, Y position, Rotation, Begin point, End point, Text and Format. Then come From selection, From deletion, From group formatting, \
                 From replacement, From theme colors, From theme effects, From theme fonts, From theme connectors and From theme index. Each is ticked, clear or mixed as the \
                 shapes' locks say (`shape.protection`), with All and None. OK sends one `shape.protect` with the boxes that changed, Cancel and Escape write nothing",
    },
    UiCommand {
        id: "window.behavior",
        label: "Behavior",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "close: true to close the dialog without writing, and without it the Behavior dialog opens on the shapes selected, on its Behavior tab. It has Interaction style (greyed), Selection highlighting, \
                 Resize behavior, Connector splitting, Miscellaneous and Group behavior. Each box is ticked, clear or mixed as the shapes' cells say (`shape.behavior`), and greyed when it fits none of the shapes. OK \
                 sends the boxes that changed to the shapes they fit in one `shape.set_behavior`, or one `command.batch` of them, named Shape behavior. Cancel and Escape write nothing. The Double-Click tab is greyed",
    },
    UiCommand {
        id: "edit.selectByType",
        label: "Select by Type",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "types: array of words, optional, any of shape, group, guide, ole, metafile, bitmap and ink. The shapes of any \
                 of these types are selected; roles: array of words, optional, connector and container; layers: array of layer \
                 names or numbers, optional (the numbers being the IX of the page's layers). The shapes of the page on view that \
                 the engine's `select.by_type` takes for them are selected, with no dialog, and at least one list must be given",
    },
    UiCommand {
        id: "edit.selectRegion",
        label: "Select in a Region",
        menu: &["Home", "Editing", "Select"],
        shortcut: None,
        params: "polygon: array of [x, y] pairs, inches from the page's left and bottom edges. The region's last point joins the \
                 first; rect: array of four numbers [x0, y0, x1, y1] in inches, instead of polygon; partial: true or false, optional \
                 (default: the window's option, `window.selectPartially`). True also selects the shapes the region touches, not only \
                 those wholly inside it; add: true to keep what is selected and add the shapes after it. The shapes of the page on \
                 view that the engine's `select.by_region` takes are selected, as a net or a loop with the pointer does",
    },
    UiCommand {
        id: "window.selectPartially",
        label: "Select shapes partially within area",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "on: true or false, and without it the setting is toggled (File, Options, Advanced, Select shapes partially within area). It is the \
                 program-wide setting, off at first and not saved. On means that a net, Area Select and Lasso Select also select the shapes they touch",
    },
    // The Insert tab.
    UiCommand {
        id: "window.insertPicture",
        label: "Pictures",
        menu: &["Insert", "Illustrations"],
        shortcut: None,
        params: "path: text, optional, the picture file (PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, SVG or SVGZ). `insert.picture` puts it on the page on view, \
                 with no dialog, and it becomes the selection. Without it a person's click shows the desktop's file chooser, and the file chosen is inserted the same way. A program's call without it is refused in words",
    },
    UiCommand {
        id: "window.dropFiles",
        label: "Drop Files",
        menu: &["File"],
        shortcut: None,
        params: "paths: array of text, the files dropped, at most 8 taken, each read under the automation roots as file.open reads it; x: number, optional, the window point of the drop \
                 from the left in logical pixels, with y. By the browser's rule, a picture's middle goes under that point, held to the page; y: number, optional, from the top. With no \
                 point, as the desktop's drop: the middle of the part of the page the window shows. A drawing among them opens (with no dialog) and a picture (PNG, JPEG, GIF, BMP, TIFF, \
                 EMF, WMF, SVG or SVGZ) is placed on the page in view with an undo step of its own. It answers {placed: [{path, page, id}], opened: [path], refused: [{path, says}]}",
    },
    UiCommand {
        id: "window.callout",
        label: "Callout",
        menu: &["Insert", "Diagram Parts"],
        shortcut: None,
        params: "style: text, optional, the id of a tile of callout.styles (default: the first). It adds a callout of that style for each shape selected on the page on view, \
                 tied to it. With no shape selected, it adds one tied to nothing at the middle of the drawing area (`callout.insert`). The callouts made become the selection",
    },
    UiCommand {
        id: "window.calloutFields",
        label: "Configure Callout",
        menu: &["Insert", "Diagram Parts"],
        shortcut: None,
        params: "id: whole number, optional, a data callout of the page on view (default: the one shape selected). It opens the Configure Callout \
                 dialog, which lists the Shape Data of the shape the callout is tied to with a box each. OK sends one `callout.fields`, Cancel and \
                 Escape change nothing. When the callout is tied to no shape, it says why there is nothing to ask; close: true to close the dialog",
    },
    UiCommand {
        id: "window.hyperlinks",
        label: "Link",
        menu: &["Insert", "Links"],
        shortcut: Some("Cmd+K"),
        params: "close: true to close the Hyperlinks dialog, sending nothing, and without it the dialog opens for the shapes selected. For one shape it opens on its hyperlinks, and \
                 OK sends one `hyperlink.set` with the list. For several it opens on one empty row, and OK sends one `hyperlink.add`. That adds the rows to every shape and keeps \
                 the links each has, passing over a shape on a locked layer with a notice. Cancel sends nothing. A program gives links to shapes with `hyperlink.add` and no dialog",
    },
    UiCommand {
        id: "window.screenTip",
        label: "ScreenTip",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true closes the ScreenTip dialog without changing a shape. Otherwise opens it for the one shape selected. OK sends shape.set_screen_tip. A program can set that cell without a dialog.",
    },
    UiCommand {
        id: "window.followLink",
        label: "Follow Hyperlink",
        menu: &["Insert", "Links"],
        shortcut: None,
        params: "id: whole number, the shape whose link is followed. `hyperlink.follow` says where it goes, and a link of this drawing shows its page \
                 (and selects its shape). A web, FTP or mail address is answered with opened false and a note and is not opened, because only a person's \
                 click opens one. A program started with --automation-open-links has it opened under the same rules and is answered opened true",
    },
    UiCommand {
        id: "window.field",
        label: "Field",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true to close the Field dialog without sending anything, and without it the dialog opens. It opens for the open text box, the \
                 field going where the caret is, or for the one shape selected, the field going at the end of its text. OK sends one `text.insert_field`",
    },
    UiCommand {
        id: "window.symbols",
        label: "More Symbols",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true to close the Symbol dialog without inserting, and without it the dialog opens for the text box that is open or the one shape selected (Insert sends `text.insert`, or \
                 `shape.set_text` over the characters selected in the box)",
    },
    UiCommand {
        id: "window.symbol",
        label: "Symbol",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "text: text, the characters to put in, with no dialog, where the caret of the open text box is (over the characters selected in it) or at the end of the text of the one shape selected",
    },
    UiCommand { id: "tool.text", label: "Text Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+2"), params: "none" },
    UiCommand { id: "tool.vertical_text", label: "Vertical Text Box Tool", menu: &["Insert", "Text"], shortcut: None, params: "none" },
    UiCommand { id: "tool.text_block", label: "Text Block Tool", menu: &["Home", "Tools"], shortcut: Some("Cmd+Shift+4"), params: "none" },
    // The six drawing tools: Home, Tools, Drawing Tools, with the keys.
    UiCommand { id: "tool.rectangle", label: "Rectangle Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+8"), params: "none" },
    UiCommand { id: "tool.ellipse", label: "Ellipse Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+9"), params: "none" },
    UiCommand { id: "tool.line", label: "Line Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+6"), params: "none" },
    UiCommand { id: "tool.freeform", label: "Freeform Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+5"), params: "none" },
    UiCommand { id: "tool.arc", label: "Arc Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+7"), params: "none" },
    UiCommand { id: "tool.pencil", label: "Pencil Tool", menu: &["Home", "Tools", "Drawing Tools"], shortcut: Some("Cmd+4"), params: "none" },
    UiCommand { id: "draw.closeShape", label: "Close Shape", menu: &["Draw", "Create"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.freeformSmoothing",
        label: "Freeform Smoothing",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "smoothing: number, 0 to 10, how much a stroke of the Freeform tool is smoothed before its curve is fitted. It is the \
                 window's own setting, 5 at first and not saved, and only read when it is left out; percent: number, 0 to 100, the \
                 former name and scale of the same setting, still taken as an alias. Give either `smoothing` or `percent`, not both",
    },
    UiCommand {
        id: "format.rotateText",
        label: "Rotate Text",
        menu: &["Home", "Paragraph"],
        shortcut: None,
        params: "by: number, degrees on the page, counterclockwise: the text block of every shape selected is turned by this much about its pin (90 is the Rotate Text button)",
    },
    UiCommand {
        id: "window.pageSetup",
        label: "Page Setup",
        menu: &["Design", "Page Setup"],
        shortcut: None,
        params: "tab: text, Print Setup, Page Size, Drawing Scale, Page Properties, Layout and Routing or Alt Text. The Page Setup dialog opens on it for the page on view, and changes nothing until its \
                 OK; page: whole number, optional. The id of the page to set up instead of the page on view, or with `new` the page whose setup the added page takes; new: text, optional, background or \
                 foreground. The dialog is for a page of that type that is still to be made, named Background-N for a background page or Page-N for a foreground page, for the first N no page has. The name \
                 stays when the Type is switched. Its OK adds the page with what the dialog holds, in one undo step, where Cancel adds nothing; close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.textDialog",
        label: "Text",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "tab: text, Font, Character, Paragraph, Text Block, Tabs or Bullets. The Text dialog opens on it for the shapes selected, or for the characters selected \
                 in the open text box. OK sends one `text.format` with what was changed, and Cancel nothing; close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.reorderPages",
        label: "Reorder Pages",
        menu: &["Page"],
        shortcut: Some("Cmd+Alt+P"),
        params: "close: true to close the Reorder Pages dialog, and without it the dialog opens",
    },
    UiCommand {
        id: "window.copyPagePicture",
        label: "Copy Page as Picture",
        menu: &["Page"],
        shortcut: None,
        params: "page: whole number, optional, the id of the page to copy (the page on view when left out, a background page and a page with no shapes too). The whole page on its paper, with its backgrounds behind it, goes on the system clipboard as pictures alone, whatever is selected, and the shapes do not go. The drawing does not change and the call is no undo step",
    },
    UiCommand {
        id: "edit.select",
        label: "Select Shapes",
        menu: &["Home", "Editing"],
        shortcut: None,
        params: "ids: array of whole numbers, the shapes of the page shown to select (an empty array clears the selection)",
    },
    UiCommand { id: "edit.selectAll", label: "Select All", menu: &["Home", "Editing"], shortcut: Some("Cmd+A"), params: "none" },
    UiCommand {
        id: "format.shape",
        label: "Format Selected Shapes",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "fill: text, optional, the fill as a colour #RRGGBB or none. With nothing selected, every key sets what \
                 the next shapes drawn take, as document.next_format does, one undo step; line: text, optional, the line \
                 as a colour #RRGGBB or none; weight: number, optional. The thickness of the line in points on the paper; \
                 pattern: whole number, optional, the line pattern from 0 (no line) to 23; begin_arrow: whole number, \
                 optional. The line end at the start of the line from 0 to 45; end_arrow: whole number, optional, the \
                 line end at the end of the line from 0 to 45; begin_arrow_size: whole number, optional. How big the line \
                 end at the start is, from 0 (very small) to 6 (colossal), 2 being medium; end_arrow_size: whole number, \
                 optional. How big the line end at the end is, from 0 (very small) to 6 (colossal), 2 being medium; \
                 begin_marker: text, optional. One of DiaCraft's line ends at the start of the line by its id \
                 (shape.line_styles lists them), not with begin_arrow; end_marker: text, optional. One of DiaCraft's line \
                 ends at the end of the line by its id, not with end_arrow; dash_style: text, optional, one of DiaCraft's \
                 dash styles by its id, not with pattern; rounding: number, optional. The radius that rounds the corners \
                 in inches; fill_transparency: number, optional, how see-through the fill is, from 0 to 100 percent; \
                 line_transparency: number, optional. How see-through the line is, from 0 to 100 percent; fill_pattern: \
                 whole number, optional, the fill pattern from 1 (solid) to 24 (hatches and stipples); fill_background: \
                 text, optional. The colour between the marks of a pattern as #RRGGBB; fill_pattern_master: text, \
                 optional, the id of a fill pattern master of a built-in stencil, which the Pattern fill list offers \
                 while its stencil is open; line_pattern_master: text, optional. The id of a line pattern master of a \
                 built-in stencil, which the Dash type list offers while its stencil is open; line_cap: text, optional, \
                 round, flat or square; compound: text, optional, single, double, thick_thin, thin_thick or triple",
    },
    UiCommand {
        id: "format.gradient",
        label: "Gradient Fill",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "target: text, optional, fill (the default) or line: which gradient is set; on: boolean, optional, \
                 false to turn the gradient off, and anything else given turns it on; kind: text, optional. It is \
                 linear, radial, rectangular or path, with origin; origin: text, optional. Where a radial or \
                 rectangular gradient starts: center, top_left, top_right, bottom_left or bottom_right, and for a \
                 radial one also top or bottom; direction: whole number, optional, from 0 to 13. The layout and its \
                 origin as FillGradientDir holds them; angle: number, optional. Degrees clockwise from the right as \
                 seen on the page, for a linear gradient; rotate_with_shape: boolean, optional. Whether a fill's \
                 gradient turns with the shape; stops: array, optional, from 2 to 10 objects {position: from 0 to 1, \
                 color: #RRGGBB, transparency: from 0 to 100 percent}. They replace the stops the shape has; stop: \
                 whole number, optional. The stop edited by stop_color, stop_position, stop_transparency or remove_stop \
                 (the one the Format Shape pane has selected when it is left out); stop_color: text, optional. The \
                 colour of that stop as #RRGGBB; line_stop_color: text, optional, the same for the line's gradient; \
                 stop_position: number, optional. Its place from 0 to 1; stop_transparency: number, optional. Its \
                 transparency from 0 to 100 percent; add_stop: boolean, optional, true to add a stop in the widest gap, \
                 in the colour between its neighbours; remove_stop: boolean, optional, true to take that stop away",
    },
    UiCommand {
        id: "format.shadow",
        label: "Shadow",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "on: boolean, optional, false to take the shadow away, and anything else given turns it on; preset: \
                 text, optional, none, bottom_right, bottom, bottom_left, right, center, left, top_right, top or \
                 top_left; color: text, optional. The colour of the shadow as #RRGGBB; shadow_color: text, optional, \
                 the same (what the palette of the Format Shape pane sends); transparency: number, optional, from 0 \
                 to 100 percent; size: number, optional. In percent of the shape, from 0 to 200; blur: number, \
                 optional, in points on the paper, from 0 to 100; angle: number, optional, degrees clockwise from the \
                 right as seen on the page; distance: number, optional. In points on the paper, from 0 to 1000",
    },
    UiCommand {
        id: "format.reflection",
        label: "Reflection",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the reflection away: shape.reflection of the shapes selected, \
                 whose other keys these are; transparency: number, optional, from 0 to 100 percent; size: number, \
                 optional. How much of the shape the copy shows, from 0 to 100 percent; blur: number, optional. In \
                 points on the paper, from 0 to 100; distance: number, optional, the gap below the shape in points on \
                 the paper, from 0 to 100",
    },
    UiCommand {
        id: "format.glow",
        label: "Glow",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the glow away: shape.glow of the shapes selected, whose other \
                 keys these are; colour: text, optional. The colour of the glow as #RRGGBB; glow_colour: text, \
                 optional, the same (what the palette of the Format Shape pane sends); size: number, optional. In \
                 points on the paper, from 0 (none) to 150; transparency: number, optional, from 0 to 100 percent",
    },
    UiCommand {
        id: "format.softEdges",
        label: "Soft Edges",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the soft edges away: shape.soft_edges of the shapes selected, whose other keys these are; \
                 size: number, optional, in points on the paper, from 0 (none) to 100",
    },
    UiCommand {
        id: "format.bevel",
        label: "Bevel",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "top: text, optional, none or a bevel's name: shape.bevel of the shapes selected, whose keys these \
                 are and which says what each takes; top_width: number, optional, in points; top_height: number, \
                 optional, in points; bottom: text, optional. As top, for the bottom bevel; bottom_width: number, \
                 optional, in points; bottom_height: number, optional, in points; depth_colour: text, optional. The \
                 colour of the sides as #RRGGBB; depth_size: number, optional, in points; contour_colour: text, \
                 optional, the colour of the outline as #RRGGBB; contour_size: number, optional, in points; material: \
                 text, optional. A material's name; lighting: text, optional, a lighting's name; lighting_angle: \
                 number, optional, in degrees; reset: boolean, optional, true to set 3-D Format back first",
    },
    UiCommand {
        id: "format.rotation3d",
        label: "3-D Rotation",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the 3-D rotation away: shape.rotation_3d of the shapes \
                 selected, whose other keys these are; x: number, optional, the turn about the vertical axis in \
                 degrees; y: number, optional. The turn about the horizontal axis in degrees; z: number, optional, \
                 the turn about the view axis in degrees; perspective: number, optional, the field of view in degrees \
                 from 0 to 120; keep_text_flat: boolean, optional. True to leave the text out of the turn; \
                 distance_from_ground: number, optional, in points; reset: boolean, optional, true to set 3-D \
                 Rotation back first",
    },
    UiCommand {
        id: "format.backgroundColor",
        label: "Background Color",
        menu: &["Design", "Backgrounds"],
        shortcut: None,
        params: "background_color: text, the colour of the ground of the background design the page on view shows. It is #RRGGBB, a colour \
                 of the theme of the page the design is drawn on as theme:accent1 (with a shade as theme:accent1:40), or default for the \
                 design's own ink. Design, Backgrounds, Background Color sends it as page.design_background_color for the page on view",
    },
    UiCommand {
        id: "format.paper",
        label: "Add Paper",
        menu: &["Design", "Hand-Drawn"],
        shortcut: None,
        params: "on: true or false, optional. True puts the Sketch Paper design behind the page on view as page.design_background does, and false \
                 takes it off. Without it the page turns the other way from how it is: the row that reads Add Paper or Remove Paper sends no parameter",
    },
    UiCommand {
        id: "format.quickStyle",
        label: "Quick Styles",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "row: whole number, optional, from 1 to 6. The row of the Theme Styles in the gallery, with column; \
                 column: whole number, optional, from 1 to 7. The column of the Theme Styles, with row; variant: \
                 whole number, optional, from 0 to 3: one of the four Variant Styles instead",
    },
    UiCommand {
        id: "format.allowThemes",
        label: "Allow Themes",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "allow: true or false, optional: shape.allow_themes of the shapes selected on the page on view. False clears Allow Themes (the shapes keep the \
                 theme they show and a later theme leaves them), and true ticks it again. Left out, the check item's press: the other way from how the box reads",
    },
    UiCommand { id: "format.removeTheme", label: "Remove Theme", menu: &["Home", "Shape Styles"], shortcut: None, params: "none" },
    UiCommand {
        id: "format.options",
        label: "Format Options",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "tab: text, optional, Fill & Line (the default), Effects or Alt Text (Size & Properties opens it too). The Format Shape pane opens on it for the shapes selected (Fill Options, Line Options, More Lines and More Arrows are \
                 this); section: text, optional, a section to open and bring into view, the others staying as they are. It is Fill or Line of the Fill & Line tab (the tab is Fill & Line when none is named, and Fill Options and Line Options \
                 are this). Or it is Shadow, Reflection, Glow, Soft Edges, 3-D Format or 3-D Rotation of the Effects tab (the tab is Effects when none is named, and the options items of the six sub-menus of the Effects menu are this)",
    },
    UiCommand {
        id: "format.painter",
        label: "Format Painter",
        menu: &["Home", "Clipboard"],
        shortcut: Some("Cmd+Shift+P"),
        params: "on: true to pick up the formatting of the shape selected. With two shapes selected or more, the first is the one copied and the others are painted at once. False \
                 puts the painter down, and without it the painter is toggled; keep: true to keep the painter on after it paints, until Escape (a double click on the button); to: \
                 array of whole numbers, optional. The shapes of the page shown to paint with what the painter holds, as a click on each would (the painter must be on)",
    },
    UiCommand {
        id: "format.text",
        label: "Format Selected Text",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "font: text, optional, the name of the face. With nothing selected, every key sets what the next \
                 shapes drawn take, as document.next_format does, one undo step; size: number, optional, the size in \
                 points; bold: boolean, optional; italic: boolean, optional; underline: boolean, optional; strike: \
                 boolean, optional; color: text, optional. The colour of the text as #RRGGBB; align: text, optional, \
                 left, center, right, justify or distributed; valign: text, optional, top, middle or bottom; bullet: \
                 whole number, optional. 0 for no bullet and 1 to 7 for the marks of the table; indent: text, \
                 optional, increase or decrease. A quarter inch to the next multiple; case: text, optional, normal, \
                 all_caps, initial_caps or small_caps; direction: text, optional, ltr or rtl. The reading direction \
                 of the paragraphs; vertical: boolean, optional, true to run the text down the block and false \
                 across; position: text, optional, normal, superscript or subscript; language: text, optional. A \
                 language tag such as en-US, or x-none for no language; no_proofing: boolean, optional. True for Do \
                 not check spelling and false to clear it (of the shapes, not of the characters, so a selection is \
                 needed); transparency: number, optional, from 0 to 100 percent; scale: number, optional. The width \
                 of the characters from 1 to 600 percent; spacing: number, optional, the space between letters in \
                 points, from -1584 (condensed) to 1584 (expanded); ind_left: number, optional. The indent before the \
                 text in inches on the paper; ind_right: number, optional, the indent after the text in inches on the \
                 paper; ind_first: number, optional. The indent of the first line in inches on the paper, negative to \
                 hang; space_before: number, optional, the space before a paragraph in points; space_after: number, \
                 optional. The space after a paragraph in points; line_spacing: number, optional, the space between \
                 lines as a percentage of the size, not with line_height; line_height: number, optional. An exact \
                 space between lines in points; bullet_chars: text, optional, the characters of a custom bullet; \
                 bullet_size: number, optional. The size of the bullet as a percentage, not with bullet_points; \
                 bullet_points: number, optional, the size of the bullet in points; text_position: number, optional. \
                 Where the text after a bullet starts in inches on the paper; tabs: array, optional, the tab stops of \
                 the whole text as objects of position (inches) and alignment (left, center, right or decimal); \
                 tabs_add: array, optional. Not with tabs, stops each shape gains beside its own, as objects as tabs \
                 takes them; tabs_slots: object, optional, not with tabs or tabs_add, the dialog's change of its stop \
                 list. It holds from, the stops it opened with, and to, the stops at OK, each as tabs takes it. Each \
                 shape takes to's stop in each slot that changed and keeps its own in the others; default_tab: \
                 number, optional, the distance between the default tab stops in inches on the paper; margin_left: \
                 number, optional. The left margin of the text block in points; margin_right: number, optional, the \
                 right margin in points; margin_top: number, optional, the top margin in points; margin_bottom: \
                 number, optional, the bottom margin in points; label: text, optional. The name of the undo step (the \
                 Text dialog's OK sends Character Properties)",
    },
    UiCommand {
        id: "format.toggle",
        label: "Bold, Italic, Underline, Strikethrough, Bullets, Vertical Text, Caps",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "what: text, bold, italic, underline, strike, bullets, vertical, all_caps or small_caps. It is turned off when every shape selected has it and on otherwise (bullets is the first bullet or none, and the two caps are their case or normal). With nothing selected, it is turned off when the next shape drawn has it and on otherwise, for the next shapes",
    },
    UiCommand {
        id: "format.size",
        label: "Increase or Decrease Font Size",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "step: text, up or down: the next size of the list above or below the size of the shape selected first, or with nothing selected of the next shape drawn, for the next shapes",
    },
    UiCommand {
        id: "arrange.rotate",
        label: "Rotate Selected Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "by: number, degrees counterclockwise: 90 is Rotate Left and -90 is Rotate Right",
    },
    UiCommand {
        id: "arrange.flip",
        label: "Flip Selected Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "axis: text, horizontal (left to right) or vertical (top to bottom)",
    },
    UiCommand { id: "arrange.reverseEnds", label: "Reverse Ends of Selected Connectors", menu: &["Home", "Tools"], shortcut: None, params: "none" },
    UiCommand {
        id: "arrange.order",
        label: "Change the Drawing Order of Selected Shapes",
        menu: &["Home", "Arrange"],
        shortcut: None,
        params: "to: text, front, back, forward or backward",
    },
    UiCommand {
        id: "arrange.align",
        label: "Align Selected Shapes",
        menu: &["Home", "Arrange"],
        shortcut: None,
        params: "how: text, left, center, right, top, middle or bottom: the shapes selected after the first move to the first",
    },
    UiCommand { id: "clipboard.copy", label: "Copy", menu: &["Home", "Clipboard"], shortcut: None, params: "none" },
    UiCommand {
        id: "clipboard.copyDrawio",
        label: diacraft_engine::cmd::COPY_DRAWIO_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "clipboard.copyExcalidraw",
        label: diacraft_engine::cmd::COPY_EXCALIDRAW_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "clipboard.copyPageExcalidraw",
        label: diacraft_engine::cmd::COPY_PAGE_EXCALIDRAW_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand { id: "clipboard.cut", label: "Cut", menu: &["Home", "Clipboard"], shortcut: None, params: "none" },
    UiCommand {
        id: "clipboard.paste",
        label: "Paste",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "x: number, optional, the paper inch of the page where the middle of the copies goes; y: number, optional, the same up the page. Give both or neither: with neither the copies land a step of 3% of the page width right and down, or, after a click of the person on empty paper with nothing selected, at the click",
    },
    UiCommand {
        id: "window.pasteSpecial",
        label: "Paste Special",
        menu: &["Home", "Clipboard", "Paste"],
        shortcut: Some("Cmd+Alt+V"),
        params: "format: text, optional, one of shapes, svg, emf, wmf, png, bitmap, bmp, tiff, jpeg, gif, html, rtf, excalidraw, text or files. That format alone is \
                 read from the system clipboard and pasted as one undo step with no dialog (with the dialog open it is the dialog's OK); x: number, optional. The \
                 paper inch of the page where the paste goes; y: number, optional, the same up the page (give both or neither); close: true to close the dialog and \
                 paste nothing. Without format and close it opens the Paste Special dialog, which lists the formats the system clipboard holds that DiaCraft reads",
    },
    UiCommand {
        id: "window.pasteAsHyperlink",
        label: "Paste as Hyperlink",
        menu: &["Home", "Clipboard", "Paste"],
        shortcut: None,
        params: "x: number, optional, the paper inch of the page where the middle of the shape it makes goes; y: number, optional, the same up the page. Give both \
                 or neither: with neither it goes where a pasted text goes. It reads the system clipboard. DiaCraft shapes copied from a saved drawing become a text \
                 shape showing the drawing's file name, with one hyperlink to that file. Plain text that is one web, FTP, mail or file address becomes a text shape \
                 showing it, with one hyperlink to it. It is one undo step (edit.paste_hyperlink), and the shape made is selected. Anything else is refused in words",
    },
    UiCommand {
        id: "clipboard.duplicate",
        label: "Duplicate",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "dx: number, optional, inches to the right of the originals, 0.25 by default; dy: number, optional, inches up from the originals, -0.25 by default",
    },
    UiCommand {
        id: "arrange.changeShape",
        label: "Change Shape",
        menu: &["Home", "Editing"],
        shortcut: None,
        params: "master: text, the id or the name of the master the selected shapes are changed to (`shape.change`); stencil: text, optional, the id of the stencil it is in (the built-in stencils are searched when it is left out)",
    },
    UiCommand { id: "arrange.group", label: "Group", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand { id: "arrange.ungroup", label: "Ungroup", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand {
        id: "arrange.convert_to_group",
        label: "Convert to Group",
        menu: &["Home", "Arrange", "Group"],
        shortcut: None,
        params: "break_master: true or false, optional (default false), true converts a shape made from a master and breaks its link to it, and without it a person is asked first while a program is refused in words",
    },
    UiCommand { id: "arrange.add_to_group", label: "Add to Group", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand { id: "arrange.remove_from_group", label: "Remove from Group", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand {
        id: "operations.union",
        label: "Union the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.combine",
        label: "Combine the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.fragment",
        label: "Fragment the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.intersect",
        label: "Intersect the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.subtract",
        label: "Subtract the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.join",
        label: "Join the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.trim",
        label: "Trim the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.offset",
        label: "Offset the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "distance: number above 0, at least 0.0001, in the cells' own units like the engine's (`shape.offset`). \
                 For each path of each shape selected, it makes two shapes, one on each side, and the originals stay",
    },
    UiCommand {
        id: "operations.offsetDialog",
        label: "Offset",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "close: true to close the Offset dialog without changing anything, and without it the dialog opens on the distance of 0.25 inch (6 mm \
                 on a metric page). OK runs `operations.offset` with the distance typed in the page's measurement unit, and Cancel changes nothing",
    },
    UiCommand {
        id: "operations.fitCurve",
        label: "Fit Curve the Selected Shapes",
        menu: &["Draw", "Shape Operations", "Operations"],
        shortcut: None,
        params: "tolerance: number of 0 or more, in the cells' own units like the engine's (`shape.fit_curve`); flags: whole number, optional, 0 or a sum of 1 (periodic splines), \
                 2 (circular arcs) and 4 (break at abrupt changes). Each shape selected stays the same shape, and its paths are made of fewer segments within the tolerance",
    },
    UiCommand {
        id: "operations.updateAlignmentBox",
        label: "Update Alignment Box",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.fitCurveDialog",
        label: "Fit Curve",
        menu: &["Draw", "Shape Operations", "Operations"],
        shortcut: None,
        params: "close: true to close the Fit Curve dialog without changing anything, and without it the dialog opens on a tolerance of a hundredth of an inch (a quarter of a millimetre on \
                 a metric page) with no box ticked. OK runs `operations.fitCurve` with the tolerance typed in the page's measurement unit and the flags the boxes say. Cancel changes nothing",
    },
    UiCommand {
        id: "window.options",
        label: "Options",
        menu: &["File"],
        shortcut: None,
        params: "tab: text, General, Proofing, Save (desktop), Language, Customize Ribbon or Advanced. The Options dialog opens on it with what the window holds. The General page shows the choice of ScreenTip style and the box Collapse the Search box by default. The Proofing page shows the spelling boxes, and the Save page the AutoRecover row: a check box and a box of minutes. \
                 The Language page shows the display language, the editing languages and the regional format, and the Customize Ribbon page the Developer tab's box. The Advanced page shows the boxes Select shapes partially within area, Minimum distance between doubled connection points, Show Shapes window ScreenTips, Show other ScreenTips and Show shortcut keys in ScreenTips. It also shows the box Show this number of Recent Documents, the box `Show New screen on launch`, on a Mac desktop the choice Show KeyTips with, and the box Run in developer mode. OK sends `proofing.options`, `window.recoveryInterval` (desktop), `window.displayLanguage`, `language.editing`, `window.regionalFormat`, \
                 `window.screentipStyle`, `window.collapseSearch`, `window.developer`, `window.selectPartially`, `window.connectionMinGap`, `window.macKeyTips` (on a Mac desktop), `window.recentNumber`, `window.shapesTips`, `window.otherTips`, `window.tipKeys`, `window.newScreenOnLaunch` and `window.developerMode` for what was changed; close: true to close the dialog without changing anything",
    },
    UiCommand {
        id: "app.about",
        label: "About DiaCraft",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the panel at once, and without it the panel opens. It is the octopus cover over the whole popup, with the version, the git release, the year and the licence with a link to \
                 each of its two pages. It has a link to the third-party licences, which runs `app.licenses`. It has no timer, and goes on a click outside the links or on Escape, as the splash at the start does",
    },
    UiCommand {
        id: "app.licenses",
        label: "Third-Party Licences",
        menu: &["File"],
        shortcut: None,
        params: "close: true to close the window at once, and without it the window opens. It shows THIRD-PARTY-LICENSES.txt, the libraries DiaCraft is built from and the licences they are \
                 under, in a list. The list scrolls with the wheel, the bar, Page Up, Page Down, Home, End and the arrow keys. The window needs no drawing and goes on Escape or its Close button",
    },
    UiCommand {
        id: "app.feedback",
        label: "Feedback",
        menu: &["Help"],
        shortcut: None,
        params: "open: true or false, optional (default true). It makes the address for filing an issue on DiaCraft's public repository, with the version, the system and the \
                 language filled in and a heading for the person's words. It opens it in the browser and answers url and opened. DiaCraft sends nothing: the person reads and \
                 edits the page. With false it answers the address and opens nothing. A program's call opens nothing unless DiaCraft was started with --automation-open-links",
    },
    UiCommand { id: "app.ownWindow", label: "Open in Its Own Window", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.fullScreen",
        label: "Full Screen",
        menu: &["View", "Views"],
        shortcut: None,
        params: "on: true or false, optional: true goes to full screen with the keyboard locked (a click is what lets the browser do it), false leaves it, and without it the window turns the other way from how it is",
    },
    UiCommand { id: "app.closeWindow", label: "Close Window", menu: &["File"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.presentation",
        label: "Presentation Mode",
        menu: &["View", "Views"],
        shortcut: Some("F5"),
        params: "on: true or false, optional. With true, the drawing's pages show one at a time in full screen with nothing but the page, starting on the page on view. When a background page is on view, it starts on the first page that is not a background. With false it ends and gives back the window as it was, and without it the mode turns the other way from how it is",
    },
    UiCommand { id: "window.newView", label: "New Window", menu: &["View", "Window"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.showView",
        label: "Switch Windows",
        menu: &["View", "Window"],
        shortcut: None,
        params: "view: whole number, the id of a window that `views` of the window's state lists, which comes to the front on its page with its zoom and its selection",
    },
    UiCommand { id: "window.nextView", label: "Next Window", menu: &["View", "Window"], shortcut: Some("Cmd+F6"), params: "none" },
    UiCommand { id: "window.previousView", label: "Previous Window", menu: &["View", "Window"], shortcut: Some("Cmd+Shift+F6"), params: "none" },
    UiCommand {
        id: "window.closeView",
        label: "Close Window",
        menu: &["View", "Window"],
        shortcut: None,
        params: "view: whole number, optional, the id of the window to close, and without it the window in front. Only the window closes and the drawing stays open, and the drawing's only window cannot be closed",
    },
];

/// The dialogs that may always close.
const CLOSABLE: &[&str] = &[
    "window.templateDetail",
    "window.sampleDetail",
    "window.textDialog",
    "window.pageSetup",
    "window.headerFooter",
    "window.reorderPages",
    "window.snapGlue",
    "window.layerProperties",
    "window.customProperties",
    "window.assignLayer",
    "window.defineShapeData",
    "window.addShapeDataSet",
    "window.deleteShapeDataSet",
    "window.deleteDataGraphic",
    "window.renameDataGraphic",
    "window.askShapeData",
    "window.linkData",
    "window.linkRow",
    "window.refreshData",
    "window.configureRefresh",
    "window.selectMatchingRow",
    "window.columnSettings",
    "window.renameDataSet",
    "window.sourceProperties",
    "window.options",
    "window.language",
    "window.customDictionaries",
    "window.zoomDialog",
    "window.shapeReports",
    "window.compareDrawings",
    "window.quickImport",
    "window.dataSelector",
    "window.pasteSpecial",
    "window.rulerGrid",
    "operations.offsetDialog",
    "operations.fitCurveDialog",
    "window.colorsDialog",
    "window.themeColors",
    "window.dataGraphicItem",
    "window.newDataGraphic",
    "window.editDataGraphic",
    "window.relayoutOptions",
    "window.spacingOptions",
    "window.distributeShapes",
    "arrange.array_shapes",
    "arrange.move_shapes",
    "window.find",
    "window.hyperlinks",
    "window.screenTip",
    "window.field",
    "window.symbols",
    "window.sheetInsertSection",
    "window.sheetEditFormula",
    "window.protection",
    "window.behavior",
    "window.help",
    "window.search",
    "app.about",
    "app.licenses",
];
/// `format.*` send what was typed themselves, because they need the characters selected in the box before it closes (`format.rs`).
const ENDS_TEXT_EDIT: &[&str] = &[
    "page.select",
    "window.insertPage",
    "edit.select",
    "edit.selectAll",
    "window.editText",
    "edit.selectByType",
    "edit.selectRegion",
    "window.selectByType",
    "window.protection",
    "window.behavior",
    "window.themeColors",
    "window.dataGraphicItem",
    "window.newDataGraphic",
    "window.editDataGraphic",
    "window.insertPicture",
    "window.callout",
    "window.calloutFields",
    "window.relayout",
    "window.autoSpace",
    "window.autoAlign",
    "window.autoAlignAndSpace",
    "arrange.moveOffPageBreaks",
    "arrange.avoidPageBreaks",
    "arrange.rotate_diagram",
    "window.followLink",
    "window.presentation",
    "window.backstage",
    "window.customProperties",
    "window.openView",
    "window.pageSetup",
    "window.altText",
    "window.linkData",
    "window.linkRow",
    "window.unlinkFromRow",
    "window.showFinding",
    "window.checkDiagram",
    "window.showIssue",
    "window.ignoreIssue",
    "window.showIgnoredIssues",
    "window.reorderPages",
    "window.snapGlue",
    "window.layerProperties",
    "window.assignLayer",
    "window.defineShapeData",
    "window.addShapeDataSet",
    "window.deleteShapeDataSet",
    "window.deleteDataGraphic",
    "window.renameDataGraphic",
    "window.askShapeData",
    "window.columnSettings",
    "window.showLinkedShapes",
    "window.renameDataSet",
    "window.sourceProperties",
    "window.dataGraphicPosition",
    "window.dataGraphicConfigure",
    "window.containerAdd",
    "window.containerDo",
    "window.connectionPointsDo",
    "window.swimlaneDo",
    "window.orgChartDo",
    "window.zoomDialog",
    "window.rulerGrid",
    "window.find",
    "window.quickImport",
    "window.dataSelector",
    "format.rotateText",
    "format.painter",
    "window.tab",
    "arrange.rotate",
    "arrange.flip",
    "arrange.reverseEnds",
    "arrange.order",
    "arrange.align",
    "arrange.distribute",
    "arrange.array_shapes",
    "arrange.move_shapes",
    "arrange.changeShape",
    "arrange.group",
    "arrange.ungroup",
    "arrange.convert_to_group",
    "arrange.add_to_group",
    "arrange.remove_from_group",
    "clipboard.copy",
    "clipboard.copyDrawio",
    "clipboard.copyExcalidraw",
    "clipboard.copyPageExcalidraw",
    "clipboard.cut",
    "clipboard.paste",
    "window.pasteSpecial",
    "window.pasteAsHyperlink",
    "clipboard.duplicate",
    "operations.union",
    "operations.combine",
    "operations.fragment",
    "operations.intersect",
    "operations.subtract",
    "operations.join",
    "operations.trim",
    "operations.offset",
    "operations.fitCurve",
    "operations.updateAlignmentBox",
];

/// The most row ids `window.externalDataSelect` takes in one list.
const MAX_SELECTED_ROWS: usize = 100_000;

/// A command of the window.
pub struct UiCommand {
    pub id: &'static str,
    pub label: &'static str,
    pub menu: &'static [&'static str],
    pub shortcut: Option<&'static str>,
    /// What it takes, in the engine's format (`none`, or `name: description` entries joined by `;`).
    pub params: &'static str,
}

/// One area's enabled check of the window command `id`: `None` for an id of another area.
type EnabledCheck = fn(&DiacraftApp, &str) -> Option<std::result::Result<(), String>>;

/// One area's run of the window command `id` with its parameters: `None` for an id of another area.
type ApplyCommand = fn(&mut DiacraftApp, &str, &Map<String, Value>) -> Result<Option<Value>>;

impl DiacraftApp {
    /// Runs the window command `id` if there is one. `None`: it is not a window command, so the engine has it.
    pub(crate) fn run_window_command(&mut self, id: &str, params: &Value) -> Option<Result<Value>> {
        let spec = find_ui_command(id)?;
        Some(self.run_ui_spec(spec, params))
    }

    fn run_ui_spec(&mut self, spec: &UiCommand, params: &Value) -> Result<Value> {
        let map = match params {
            Value::Null => Map::new(),
            Value::Object(m) => m.clone(),
            _ => return Err(bad(spec.id, "parameters must be a JSON object")),
        };
        let keys = param_keys(spec.params).map_err(|e| EngineError::Internal { cmd: spec.id.to_owned(), msg: e })?;
        if let Some(unknown) = map.keys().find(|k| !keys.contains(&k.as_str())) {
            let known =
                if keys.is_empty() { "the command takes no parameters".to_owned() } else { format!("the command takes: {}", keys.join(", ")) };
            return Err(bad(spec.id, format!("unknown parameter `{}`; {known}", shown(unknown, 64))));
        }
        // A dialog can always be closed.
        let closing = matches!(map.get("close"), Some(Value::Bool(true))) && CLOSABLE.contains(&spec.id);
        let names_own_target = state::names_its_own_target(spec.id, &map);
        // Copy and Cut while a text box is open belong to the box: it copies or cuts the characters selected in it, and refuses in words while it holds a caret.
        let of_the_text_box = matches!(spec.id, "clipboard.copy" | "clipboard.cut") && self.ui.edit.editing_text();
        // The Org Chart tab's family is chosen on a page with no position too: it is asked about as `orgchart.change_family` is, not as the chart's commands are.
        let family = spec.id == "window.orgChartDo" && optional_text(spec.id, &map, "op")? == Some("family");
        if family {
            self.command_enabled("orgchart.change_family").map_err(|reason| EngineError::Disabled { cmd: spec.id.to_owned(), reason })?;
        } else if !closing && !names_own_target && !of_the_text_box {
            self.window_command_enabled(spec.id).map_err(|reason| EngineError::Disabled { cmd: spec.id.to_owned(), reason })?;
        }
        self.apply_window_command(spec.id, &map)
    }

    /// Whether Group can run now (Group renders live for one rectangle, two rectangles and one member, and greyed for a whole group): a
    /// drawing is open and the shapes selected are in one list. One shape alone is grouped too, unless it is a group; a member alone is taken out of its
    /// group into a new one.
    fn group_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        match self.ui.edit.selection() {
            [] => Err("nothing is selected".to_owned()),
            [only] => self.group_alone_refusal(*only).map_or(Ok(()), |why| Err(why.to_owned())),
            _ if !self.selection_in_one_list() => Err("the shapes are in different groups: a group is made of shapes in one list".to_owned()),
            _ => Ok(()),
        }
    }

    /// Whether Convert to Group can run now (live for one rectangle, two rectangles and one member, and greyed for a whole group): a drawing
    /// is open and shapes are selected, and not a group alone. What the command does not convert it refuses in its words.
    fn convert_to_group_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else if let [only] = self.ui.edit.selection()
            && self.group_alone_refusal(*only).is_some()
        {
            Err("a group is not converted to a group: select an SVG, EMF or WMF picture or a plain shape".to_owned())
        } else {
            Ok(())
        }
    }

    /// Add to Group wants a group selected with the shapes to put in it (the first selected, when several groups are), and Remove from Group a member selected (a second click on a shape of a selected group).
    fn group_members_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else if id == "arrange.add_to_group"
            && let Err(why) = self.selection_to_add_or_why()
        {
            Err(why.to_owned())
        } else if id == "arrange.remove_from_group" && self.selected_members().is_empty() {
            Err("no shape selected is a member of a group".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether Copy, Cut or a copy for another editor (`id`) can run now. **While a text box is open, Copy and Cut act on the characters selected in it** and wait for
    /// some, and the copies for other editors leave the box alone. With no box, Copy with nothing selected takes the page on view, when it has a shape,
    /// Cut and Copy as Excalidraw take only what is selected, and Copy Page as Excalidraw asks only for a page that shows a shape, its own or a background's.
    fn copy_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.editing_text() {
            if matches!(id, "clipboard.copyDrawio" | "clipboard.copyExcalidraw" | "clipboard.copyPageExcalidraw") {
                Err("a text box is open: its text is copied and cut by its own keys".to_owned())
            } else if self.text_selected_in_the_box() {
                Ok(())
            } else {
                Err("no text is selected in the open text box".to_owned())
            }
        } else if id == "clipboard.copyPageExcalidraw" {
            if self.page_has_shapes(true) { Ok(()) } else { Err("the page has no shapes to copy".to_owned()) }
        } else if self.ui.edit.selection().is_empty() && (matches!(id, "clipboard.cut" | "clipboard.copyExcalidraw") || !self.page_has_shapes(false))
        {
            Err("nothing is selected".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether the command `id` belongs to the open text box — Copy and Cut, which copy or cut the characters selected in it, or refuse in words
    /// while it holds a caret — and so leaves the box open.
    pub(crate) fn acts_on_the_box_text(&self, id: &str) -> bool {
        // Ignore, Ignore All and Add to Dictionary change no drawing: the rows of the text's menu run them with the box left open.
        matches!(id, "clipboard.copy" | "clipboard.cut" | "spelling.ignore" | "spelling.ignore_all" | "dictionary.add_word")
            && self.ui.edit.editing_text()
    }

    /// Whether the window command `id` can run now, and if not why.
    pub(crate) fn window_command_enabled(&self, id: &str) -> std::result::Result<(), String> {
        // The shape operations ask the engine, once for each drawing, revision, page and selection (`operations.rs`).
        if let Some(op) = crate::features::operations::op_of_enabled_command(id) {
            return self.shape_op_verdict(op);
        }
        ENABLED_AREAS.iter().find_map(|area| area(self, id)).unwrap_or(Ok(()))
    }

    /// Refuses where there is no drawing.
    fn drawing_verdict(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() { Err("no document open".to_owned()) } else { Ok(()) }
    }

    /// Refuses where there is no drawing, or no shape is selected.
    fn selection_verdict(&self) -> std::result::Result<(), String> {
        self.drawing_verdict()?;
        if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// Whether the command `id`, the window's or the engine's, can run now, and if not why.
    pub fn command_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if find_ui_command(id).is_some() {
            return self.window_command_enabled(id);
        }
        // A variant is a variant of the page's theme, which only the window knows the page of (`ribbon/design.rs`).
        if matches!(id, "theme.variant" | "theme.effects" | "theme.connectors" | "theme.embellishment")
            && let Some(why) = self.variant_refusal()
        {
            return Err(why);
        }
        match find_command(id) {
            // Delete acts on the selection, which only the window knows.
            Some(_) if id == "shape.delete" && self.ui.edit.selection().is_empty() && self.ui.edit.guides().is_empty() => {
                Err("nothing is selected".to_owned())
            }
            // Export from the window needs the app's Save dialog to name the file, as Open does, and one at a time.
            Some(_) if id == "file.export" && !self.export_dialog_available() => {
                Err(self.file_dialog_busy().unwrap_or_else(|| "there is no file dialog to name the picture with now".to_owned()))
            }
            Some(spec) => self.engine_verdict(spec),
            None => Err(format!("unknown command `{}`", shown(id, 64))),
        }
    }

    /// Whether `window.externalDataArrange`, `window.showLinkedRow`, `window.columnSettings`, `window.externalDataSelect`, `window.showLinkedShapes`, `window.renameDataSet` or
    /// `window.sourceProperties` can run.
    fn external_data_row_verdict(&self, id: &str) -> std::result::Result<(), String> {
        if id == "window.showLinkedRow" {
            self.linked_rows_of(None, None).map(drop)
        } else {
            self.external_data_front().map(|_| ()).ok_or_else(|| "the drawing holds no data set".to_owned())
        }
    }

    /// `window.externalDataArrange {column?, set?}`, `window.showLinkedRow {id?, page?, set?}`, `window.columnSettings {set?, close?}`, `window.externalDataSelect {set?, rows?, all?}`,
    /// `window.showLinkedShapes {set?, row?, shape?, page?}`, `window.renameDataSet {set?, close?}` and `window.sourceProperties {set?, close?}`.
    fn external_data_row_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        match id {
            "window.showLinkedRow" => {
                self.show_linked_row(optional_whole(id, p, "id")?, optional_whole(id, p, "page")?, optional_whole(id, p, "set")?)
            }
            "window.externalDataSelect" => {
                self.external_data_select(optional_whole(id, p, "set")?, optional_wholes(id, p, "rows", MAX_SELECTED_ROWS)?, flag(id, p, "all")?)
            }
            "window.showLinkedShapes" => self.show_linked_shapes(
                optional_whole(id, p, "set")?,
                optional_whole(id, p, "row")?,
                optional_whole(id, p, "shape")?,
                optional_whole(id, p, "page")?,
            ),
            "window.renameDataSet" if flag(id, p, "close")? == Some(true) => {
                self.close_rename();
                Ok(())
            }
            "window.renameDataSet" => self.open_rename(optional_whole(id, p, "set")?),
            "window.sourceProperties" if flag(id, p, "close")? == Some(true) => {
                self.close_source_properties();
                Ok(())
            }
            "window.sourceProperties" => self.open_source_properties(optional_whole(id, p, "set")?),
            "window.columnSettings" if flag(id, p, "close")? == Some(true) => {
                self.close_column_settings();
                Ok(())
            }
            "window.columnSettings" => self.open_column_settings(optional_whole(id, p, "set")?),
            _ => self.external_data_arrange(optional_whole(id, p, "set")?, optional_text(id, p, "column")?),
        }
    }

    /// View, Show's launcher (`window.rulerGrid {close?}`): opens the Ruler & Grid dialog, or closes it.
    fn ruler_grid_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_ruler_grid();
            Ok(())
        } else {
            self.open_ruler_grid()
        }
    }

    /// Review, Reports, Shape Reports (`window.shapeReports {report?, close?}`): opens the Reports dialog, on the report named if one is, or closes it.
    fn shape_reports_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_reports_dialog();
            return Ok(());
        }
        let report = optional_text(id, p, "report")?;
        let run = flag(id, p, "run")?.unwrap_or(false);
        self.open_reports_dialog(report).map_err(|words| bad(id, words))?;
        if run {
            self.open_run_step();
        }
        Ok(())
    }

    /// `window.behavior`: opens the Behavior dialog on the selection, or closes it when `close` is true.
    fn window_behavior(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_behavior();
            Ok(())
        } else {
            self.open_behavior()
        }
    }

    /// Runs the window command `id` through the area that has it (`commands/`), and answers with what the area says.
    fn apply_window_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Value> {
        for area in APPLY_AREAS {
            if let Some(answer) = area(self, id, p)? {
                return Ok(answer);
            }
        }
        Err(EngineError::UnknownCommand(shown(id, 64)))
    }

    /// The window state a window command answers with.
    pub fn window_state(&self) -> Value {
        let mut state = Map::new();
        state.extend(state::document_state(self));
        state.extend(state::page_and_view_state(self));
        state.extend(state::ribbon_and_tabs_state(self));
        state.extend(state::dialogs_open_state(self));
        state.extend(state::panes_state(self));
        state.extend(state::clipboard_state(self));
        state.extend(state::print_state(self));
        state.extend(state::help_state(self));
        let mut state = Value::Object(state);
        if let Some(map) = state.as_object_mut() {
            // The shapes a move lock holds in the drag in progress, each with how far its ghost goes (`DragPreview::locked`).
            if let (Some(drag), Some(preview)) = (map.get_mut("drag").and_then(Value::as_object_mut), self.drag_preview()) {
                drag.insert(
                    "locked".to_owned(),
                    json!(preview.locked.iter().map(|(id, by)| json!({"id": id, "by": [by.0, by.1]})).collect::<Vec<_>>()),
                );
                // Where a dragged guide point would land, else null.
                drag.insert("guidePoint".to_owned(), json!(preview.guide_point.map(|p| json!({"x": p.0, "y": p.1}))));
            }
        }
        state
    }

    /// `window.pageSetup`: opens the Page Setup dialog on a tab, or closes it.
    fn page_setup_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "window.pageSetup";
        if flag(ID, p, "close")?.unwrap_or(false) {
            self.close_page_setup();
            return Ok(());
        }
        let name = text(ID, p, "tab")?;
        let tab = crate::dialogs::page_setup::DialogTab::from_name(name).ok_or_else(|| {
            let names: Vec<&str> = crate::dialogs::page_setup::DialogTab::ALL.iter().map(|t| t.name()).collect();
            bad(ID, format!("no tab `{}`; the tabs are: {}", shown(name, 32), names.join(", ")))
        })?;
        let page = match number(ID, p, "page")? {
            None => None,
            Some(n) => Some(
                u32::try_from(n as i64)
                    .ok()
                    .filter(|id| n >= 0.0 && n.fract() == 0.0 && self.session().document().is_some_and(|d| d.page(*id).is_some()))
                    .ok_or_else(|| bad(ID, "no page has that id"))?,
            ),
        };
        // A page not made yet: Insert, New Page, Background Page... sends `new: background`.
        match optional_text(ID, p, "new")? {
            None => self.open_page_setup(tab, page),
            Some(word) => {
                let kind = crate::dialogs::page_setup::NewPage::from_word(word)
                    .ok_or_else(|| bad(ID, format!("`new` is `{}`; it takes background or foreground", shown(word, 32))))?;
                self.open_new_page_setup(tab, page, kind)
            }
        }
    }

    /// `edit.selectRegion`: selects what `select.by_region` takes for the page on view, with the window's option unless `partial` is given, after what was selected when `add` is true.
    fn select_region_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "edit.selectRegion";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let add = flag(ID, p, "add")?.unwrap_or(false);
        let mut params = Map::new();
        for key in ["polygon", "rect", "partial"] {
            if let Some(value) = p.get(key) {
                params.insert(key.to_owned(), value.clone());
            }
        }
        let base = if add && self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection().to_vec() } else { Vec::new() };
        self.select_in_region(page, Value::Object(params), base)
    }

    fn select_by_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        const ID: &str = "edit.select";
        let Some(Value::Array(list)) = p.get("ids") else { return Err(bad(ID, "`ids` must be an array of whole numbers")) };
        let mut ids = Vec::with_capacity(list.len().min(65_536));
        for value in list.iter().take(65_536) {
            let id = value.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(ID, "`ids` must hold whole numbers"))?;
            ids.push(id);
        }
        self.select(&ids);
        Ok(())
    }

    fn open_tab(&mut self, label: &str) -> Result<()> {
        let names = crate::ribbon::spec::tab_names(self.tab_context());
        match names.iter().find(|n| n.eq_ignore_ascii_case(label)) {
            Some(&crate::ribbon::spec::FILE_TAB) => self.ui.backstage = Some(BackstagePage::Home),
            Some(name) => {
                self.ui.tab = (*name).to_owned();
                self.ui.ribbon_collapsed = false;
            }
            None => return Err(bad("window.tab", format!("no tab `{}`; the tabs are: {}", shown(label, 32), names.join(", ")))),
        }
        Ok(())
    }

    /// The tabs that show now.
    pub fn tab_context(&self) -> crate::ribbon::spec::TabContext {
        crate::ribbon::spec::TabContext {
            developer: self.ui.developer_tab,
            org_chart: self.org_chart_present(),
            container: self.container_selected(),
            swimlane: self.swimlane_present(),
            sheet: self.sheet_tab_shown(),
        }
    }

    /// Whether `window.insertPage` can run: a drawing is open and it has a page to make the new one like.
    fn insert_page_enabled(&self) -> std::result::Result<(), String> {
        let Some(doc) = self.session().document() else { return Err("no document open".to_owned()) };
        let page = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| doc.first_foreground_page().map(|p| p.id));
        if page.is_some() { Ok(()) } else { Err("the drawing has no page".to_owned()) }
    }

    /// `window.insertPage`: adds a foreground page at the end, like the page on view in its setup, and shows it. From a
    /// background page on view the new page has no background page. The selection plays no part (`add_page_like_and_show`, which Insert's New Page and Blank Page share).
    fn insert_page_at_end(&mut self) -> Result<()> {
        const ID: &str = "window.insertPage";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        self.add_page_like_and_show(page)?;
        Ok(())
    }

    fn select_page(&mut self, id: f64) -> Result<()> {
        let wanted = u32::try_from(id as i64).ok().filter(|_| id >= 0.0 && id.fract() == 0.0);
        let Some(doc) = self.session().document() else { return Err(bad("page.select", "no document open")) };
        match wanted.filter(|w| doc.page(*w).is_some()) {
            Some(page) => {
                self.ui.page = Some(page);
                Ok(())
            }
            None => Err(bad("page.select", "no page has that id")),
        }
    }

    /// The page the drawing area shows: the one chosen if the document still has it, else the first.
    pub fn current_page(&mut self) -> Option<u32> {
        let doc = self.session().document()?;
        let chosen = self.ui.page.filter(|p| doc.page(*p).is_some());
        // The first tab: the first foreground page, or the first page there is when every page is a background.
        let page = chosen.or_else(|| crate::window::page_tabs::tab_order(doc).first().map(|(id, _)| *id));
        self.ui.page = page;
        page
    }

    /// The size of the current page in inches.
    pub fn current_page_size(&mut self) -> (f64, f64) {
        let Some(page) = self.current_page() else { return DEFAULT_PAGE_INCHES };
        self.page_settings_now(page).map_or(DEFAULT_PAGE_INCHES, |s| s.size)
    }

    pub(crate) fn view_area(&self) -> egui::Rect {
        self.ui.canvas_rect.unwrap_or_else(fallback_area)
    }

    /// Changes the current page's view with `f`, which is given the view and the drawing area. A page with no view yet
    /// starts from Fit.
    pub(crate) fn with_view(&mut self, f: impl FnOnce(&mut View, egui::Rect)) {
        let Some(page) = self.current_page() else { return };
        let area = self.view_area();
        let size = self.current_page_size();
        let view = self.ui.views.entry(page).or_insert_with(|| View::fit_page(area, size));
        f(view, area);
    }

    /// The zoom of the current page, as a fraction.
    pub fn zoom(&self) -> f64 {
        self.ui.page.and_then(|p| self.ui.views.get(&p)).map_or(1.0, |v| v.zoom)
    }

    /// Zooms the current page to `zoom` about `anchor`, else the middle of the drawing area; the view holds it to 1% and the page's top (`View::zoom_about`).
    pub(crate) fn zoom_to(&mut self, zoom: f64, anchor: Option<egui::Pos2>) {
        self.with_view(|v, area| v.zoom_about(area, anchor.unwrap_or(area.center()), zoom));
    }

    /// The zoom keys (`view.zoomIn`, `view.zoomOut`): the next preset at least a quarter away, about the middle of the drawing area.
    fn zoom_step(&mut self, up: bool) {
        let (zoom, top) = self.ui.page.and_then(|p| self.ui.views.get(&p)).map_or((1.0, TOP_FLOOR), |v| (v.zoom, v.top));
        self.zoom_to(view::key_step(zoom, up, top), None);
    }

    /// Fit Page and Page Width, keeping the page's top the view had.
    pub(crate) fn fit(&mut self, width: bool) {
        let size = self.current_page_size();
        self.with_view(|v, area| {
            let top = v.top;
            *v = if width { View::fit_width(area, size) } else { View::fit_page(area, size) };
            v.top = v.top.max(top);
        });
    }
}

/// The window command with this id.
pub fn find_ui_command(id: &str) -> Option<&'static UiCommand> {
    UI_COMMANDS.iter().find(|c| c.id == id)
}

/// Whether `id` names a command in either registry.
pub fn known(id: &str) -> bool {
    find_command(id).is_some() || find_ui_command(id).is_some()
}

/// Whether an Undo of the step the command `id` makes opens again the text editor the command closed (`edit/typing/reopen.rs`): Duplicate, as the reference application
/// does. Another command that ends a text edit and makes one step can join here.
pub(crate) fn reopens_editor_on_undo(id: &str) -> bool {
    id == "clipboard.duplicate"
}

/// Whether running the command `id` first ends a text edit that is open and sends what was typed: every engine
/// command that changes something (a query does not: a program that polls `document.inspect` must not close a person's text box), and the
/// window's commands that change the page or the shapes selected, or leave the drawing area for the File view. Zoom, panels, the theme and
/// the tool leave the box open, and so do Copy and Cut while a box is open ([`DiacraftApp::acts_on_the_box_text`]).
pub(crate) fn ends_text_edit(id: &str) -> bool {
    match find_command(id) {
        Some(spec) => spec.journal,
        None => ENDS_TEXT_EDIT.contains(&id),
    }
}

pub(crate) fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

pub(crate) fn number(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<f64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().filter(|n| n.is_finite()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a finite number"))),
    }
}

/// A place or a size in points, that may be left out: a finite number, held to a hundred thousand points either way.
fn points(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<f32>> {
    Ok(number(cmd, p, key)?.map(|v| v.clamp(-100_000.0, 100_000.0) as f32))
}

pub(crate) fn flag(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// A whole number, of either sign, that may be left out.
fn signed(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<i64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_i64().map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

fn text<'a>(cmd: &str, p: &'a Map<String, Value>, key: &str) -> Result<&'a str> {
    match p.get(key) {
        Some(Value::String(s)) => Ok(s),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
        None => Err(bad(cmd, format!("missing `{key}`"))),
    }
}

/// A whole number that may be left out.
pub(crate) fn optional_whole(cmd: &str, p: &Map<String, Value>, key: &str) -> Result<Option<u32>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number"))),
    }
}

/// A list of at most `most` whole numbers that may be left out.
fn optional_wholes(cmd: &str, p: &Map<String, Value>, key: &str, most: usize) -> Result<Option<Vec<u32>>> {
    let wrong = || bad(cmd, format!("`{key}` must be a list of whole numbers"));
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) if items.len() <= most => {
            items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)).collect::<Result<Vec<u32>>>().map(Some)
        }
        Some(Value::Array(_)) => Err(bad(cmd, format!("`{key}` holds at most {most} numbers"))),
        Some(_) => Err(wrong()),
    }
}

pub(crate) fn optional_text<'a>(cmd: &str, p: &'a Map<String, Value>, key: &str) -> Result<Option<&'a str>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text"))),
    }
}

/// The rectangle the zoom and fit commands work in before the window has drawn a frame to say how big the drawing area is.
fn fallback_area() -> egui::Rect {
    egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 600.0))
}

fn backstage_page(cmd: &str, page: &str) -> Result<Option<BackstagePage>> {
    if page.eq_ignore_ascii_case("close") {
        return Ok(None);
    }
    BackstagePage::from_name(page)
        .map(Some)
        .ok_or_else(|| bad(cmd, format!("no File view page `{}`; the pages are Home, New, Open, Info, Print, or close", shown(page, 32))))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/commands/tests.rs"]
mod tests;
