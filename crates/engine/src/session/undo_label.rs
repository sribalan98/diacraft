//! What each step of the undo history is called (`docs/commands/app.md`).
//!
//! One row for each gesture whose name a command chooses. The first block holds the names the reference app was read to give them, written as it writes them, letter case included. The second
//! holds the names of the gestures it was not read for: DiaCraft's own, until a follow-up writes the reference's here, and nowhere else. A step whose name is not in
//! this table (Delete, Cut, Paste and the rest) is named by its command as it is. The names are fixed English words.
//!
//! A step is named after the edit has run (`crate::Session::edit_named`), so a result can choose the name: `by_list_change` is the one rule that does.

// ---- read from the reference --------------------------------------------------------------------------------------------------------------------------

/// A master dropped on the page that joins no list, and an AutoConnect that names a master.
pub(crate) const DROP_ON_PAGE: &str = "Drop On Page";
/// A shape dropped or moved so that it joins a classifier's list.
const INSERT_INTO_LIST: &str = "Insert into List";
/// An item moved out of its list.
const REMOVE_FROM_LIST: &str = "Remove from List";
/// One shape dragged, no list changed (and a program's move).
pub(crate) const MOVE_OBJECT: &str = "Move Object";
/// An arrow key on one selected shape.
pub(crate) const MOVE_OBJECTS: &str = "Move Objects";
/// A control handle dragged.
pub(crate) const MODIFY_CONTROL: &str = "Modify Control";
/// A connector's leg dragged.
pub(crate) const MANUAL_EDIT: &str = "Manual Edit";
/// Text typed into a shape and committed.
pub(crate) const SET_TEXT: &str = "Set Text";
/// The Text dialog's OK.
pub const CHARACTER_PROPERTIES: &str = "Character Properties";
/// Ctrl+D.
pub(crate) const DUPLICATE: &str = "Duplicate";
/// Home, Change Shape.
pub(crate) const CHANGE_SHAPE: &str = "Change Shape";
/// A quarter turn, as Ctrl+R and Ctrl+L make.
pub(crate) const ROTATE_SHAPE: &str = "Rotate Shape";
/// A flip.
pub(crate) const FLIP_SHAPE: &str = "Flip Shape";
/// The Shape Name dialog's OK, and `shape.rename`.
pub(crate) const SPECIAL_PROPERTIES: &str = "Special Properties";
/// Reverse Ends: the ends of a connector swapped.
pub(crate) const SWAP_ENDS: &str = "Swap Ends";
pub const BRING_TO_FRONT: &str = "Bring to Front";
pub const SEND_TO_BACK: &str = "Send to Back";
/// A shape's context command that runs a behaviour of its master.
pub(crate) const SHAPE_ACTION: &str = "Shape Action";
/// A value typed in the Shape Data window.
pub(crate) const SHAPE_DATA: &str = "Shape Data";
/// Shape data sets applied to shapes.
pub(crate) const APPLY_SET: &str = "Apply set";
/// A comment's text committed (a new comment with its text is one step, named so too).
pub(crate) const MODIFY_COMMENT_TEXT: &str = "Modify Comment Text";
/// Insert, Swimlane, and the Swimlane tile dropped on a lane.
pub(crate) const INSERT_SWIMLANE: &str = "Insert Swimlane";
/// The Hyperlinks dialog's OK.
pub const INSERT_HYPERLINKS: &str = "Insert Hyperlinks";
pub(crate) const INSERT_PICTURE: &str = "Insert Picture";
pub(crate) const HIDE_PICTURE: &str = "Hide Picture";
pub(crate) const SHOW_PICTURE: &str = "Show Picture";
pub(crate) const DELETE_PICTURE: &str = "Delete Picture";
/// Home, Shape Styles, Quick Styles, Allow Themes, cleared (and ticked again).
pub(crate) const ALLOW_THEMES: &str = "Allow Themes";
/// Home, Shape Styles, Quick Styles, Remove Theme.
pub(crate) const REMOVE_THEME: &str = "Remove Theme";
/// Design, Variants, More, Colors, Effects or Connectors, a choice for the page.
pub(crate) const APPLY_THEME_TO_PAGE: &str = "Apply Theme to Page";
/// Group on one member of a group.
pub const GROUP: &str = "Group";
/// No Data Graphic.
pub(crate) const REMOVE_DATA_GRAPHIC: &str = "Remove Data Graphic";
/// A tile of the Data Graphics gallery clicked with a field highlighted.
pub(crate) const APPLY_CALLOUT: &str = "Apply Callout for Recordset field";
/// Apply after Linking Data to Shapes turned on or off (the caption of the menu item).
pub(crate) const APPLY_AFTER_LINK: &str = "Apply after Linking Data to Shapes";
/// Data, Display Data, Insert Legend.
pub(crate) const INSERT_LEGEND: &str = "Insert Legend";
/// A guide dragged out of a ruler, or a guide point out of the corner where the rulers meet.
pub(crate) const ADD_GUIDE: &str = "Add Guide";
/// Delete of the selected guides, points and lines (the Undo caption of a point, of a line and of several together).
pub const DELETE: &str = "Delete";
/// A line guide dragged to another place (the Undo caption was Set Pin); a guide point's move is [`MOVE_OBJECTS`].
pub(crate) const SET_PIN: &str = "Set Pin";
/// Home, Arrange, Group, Ungroup, of a shape that has a data graphic: one whose only members are its graphic's is left as it is, and one that held members of its own is taken apart.
pub(crate) const UNGROUP: &str = "Ungroup";
/// A rectangle drawn with the Rectangle tool.
pub(crate) const ADD_RECTANGLE: &str = "Add Rectangle";
/// A line, an arc, or a pencil or freeform stroke drawn as one segment: a 1-D shape.
pub(crate) const ADD_ONE_D_SHAPE: &str = "Add 1-D Shape";
/// A path carried on from either end of a drawn shape, with every tool that goes on.
pub(crate) const ADD_SEGMENT: &str = "Add Segment";
/// A two-dimensional shape placed with Size & Position.
pub(crate) const SIZE_POSITION_TWO_D: &str = "Size & Position 2-D";
/// A page that is not a background added: the page tabs' plus, Shift+F11, Insert, New Page and Blank Page.
pub const NEW_PAGE: &str = "New Page";
/// A page tab's right click, Insert, then OK in Page Setup (the window's batch around `page.add`).
pub const INSERT_PAGE: &str = "Insert Page";
/// Insert, New Page, Duplicate This Page, and the page tab's Duplicate (`page.duplicate`).
pub(crate) const DUPLICATE_PAGE: &str = "Duplicate Page";

// ---- not read yet: DiaCraft's own names -----------------------------------------------------------------------------------------------------

/// A drag of several shapes (and a program's move of several).
pub(crate) const MOVE_SEVERAL: &str = "Move shapes";
/// An arrow key on several shapes.
pub(crate) const MOVE_SEVERAL_BY_KEY: &str = "Move shapes";
/// A resize by a handle.
pub(crate) const RESIZE_SHAPE: &str = "Resize shape";
pub(crate) const RESIZE_SHAPES: &str = "Resize shapes";
/// A turn by the rotation handle, or to an angle, or by an angle that is no quarter turn.
pub(crate) const ROTATE_SHAPES: &str = "Rotate shapes";
/// `shape.distribute`, and the Distribute Shapes dialog's OK, with or without guides.
pub(crate) const DISTRIBUTE_SHAPES: &str = "Distribute Shapes";
/// Home, Arrange, Position, Distribute Horizontally, with or without guides.
pub const DISTRIBUTE_HORIZONTAL_SPACING: &str = "Distribute Horizontal Spacing";
/// Home, Arrange, Position, Distribute Vertically, with or without guides.
pub const DISTRIBUTE_VERTICAL_SPACING: &str = "Distribute Vertical Spacing";
/// Home, Arrange, Position, Array Shapes... (`shape.array`).
pub(crate) const ARRAY_SHAPES: &str = "Arraying Selection";
/// Home, Arrange, Position, Move Shapes... (`shape.move_by`), with or without a copy.
pub(crate) const MOVE_SHAPES_BY: &str = "Moving Selection";
pub(crate) const GROUP_SHAPES: &str = "Group";
pub(crate) const UNGROUP_SHAPES: &str = "Ungroup shapes";
pub(crate) const RECONNECT_CONNECTOR: &str = "Reconnect connector";
pub(crate) const RESET_CONNECTOR: &str = "Reset connector";
/// The ribbon's Fill, Line, and the Format Shape pane.
pub(crate) const FORMAT_SHAPES: &str = "Format shapes";
/// The ribbon's Font Size and Bold, and the Text dialog's Font and Paragraph tabs.
pub(crate) const FORMAT_TEXT: &str = "Format text";
/// The Size & Position window.
pub(crate) const SET_SIZE: &str = "Set size";
/// The Size & Position window, for a one-dimensional shape or shapes of both kinds.
pub(crate) const SET_POSITION: &str = "Set position";
/// Edit Points: a vertex dragged or nudged, added, deleted, a segment bent or straightened, an arc's eccentricity set.
pub(crate) const MOVE_VERTEX: &str = "Move Vertex";
pub(crate) const ADD_VERTEX: &str = "Add Vertex";
pub(crate) const DELETE_VERTEX: &str = "Delete Vertex";
pub(crate) const CHANGE_SEGMENT: &str = "Change Segment";
pub(crate) const CHANGE_ARC: &str = "Change Arc";
/// A formula entered in a ShapeSheet cell; a cell cleared is "Clear formula".
pub(crate) const ENTER_FORMULA: &str = "Set Formula or Name";
/// An AutoConnect that names no master: a copy, or a join of two shapes.
pub const AUTOCONNECT: &str = "AutoConnect";
pub(crate) const ADD_CONTAINER: &str = "Add container";
/// The Connector tool.
pub(crate) const ADD_CONNECTOR: &str = "Add connector";
pub const BRING_FORWARD: &str = "Bring forward";
pub const SEND_BACKWARD: &str = "Send backward";
/// The Org Chart's Card Styles gallery.
pub(crate) const CHANGE_ORG_CHART_STYLE: &str = "Change Org Chart Style";
/// The Shape Data Sets window's Add, Rename, Define and Delete: a set added any way is the step Define Shape Data, as one defined is, and a Delete is Data Set Delete. A Rename keeps DiaCraft's own name.
pub(crate) const ADD_SHAPE_DATA_SET: &str = "Define Shape Data";
pub(crate) const RENAME_SHAPE_DATA_SET: &str = "Rename Shape Data Set";
pub(crate) const DEFINE_SHAPE_DATA_SET: &str = "Define Shape Data";
pub(crate) const DELETE_SHAPE_DATA_SET: &str = "Data Set Delete";
/// Shapes dropped on another page's tab, or `shape.transfer_page`: moved there, or with Ctrl (`copy`) copied there.
pub(crate) const MOVE_TO_PAGE: &str = "Move Shapes to Page";
pub(crate) const COPY_TO_PAGE: &str = "Copy Shapes to Page";
/// The Rename Master command and the Delete Master command of a stencil's or the drawing's master list.
pub(crate) const RENAME_MASTER: &str = "Rename Master";
pub(crate) const DELETE_MASTER: &str = "Delete Master";
/// The Drawing Explorer's rename of a style: DiaCraft's own name.
pub(crate) const RENAME_STYLE: &str = "Rename Style";
/// The Update of a master window, and Master Properties.
pub(crate) const EDIT_MASTER: &str = "Edit Master";
pub(crate) const MASTER_PROPERTIES: &str = "Master Properties";
/// New Master and the masters a copy, a drag or a paste adds to a list of masters, Cut Master and Move Master.
pub(crate) const NEW_MASTER: &str = "New Master";
pub(crate) const ADD_MASTER: &str = "Add Master";
pub(crate) const CUT_MASTER: &str = "Cut";
pub(crate) const PASTE_MASTER: &str = "Paste";
pub(crate) const MOVE_MASTER: &str = "Move Master";
pub(crate) const ADD_TO_MY_SHAPES: &str = "Add to My Shapes";
/// The drawing's language set (`document.language`): DiaCraft's own name.
pub(crate) const SET_DOCUMENT_LANGUAGE: &str = "Set Document Language";
/// The Spelling command's Change, Change All, Delete and Delete All.
pub(crate) const CHANGE_SPELLING: &str = "Change Spelling";
pub(crate) const CHANGE_ALL_SPELLING: &str = "Change All";
pub(crate) const DELETE_REPEATED_WORD: &str = "Delete Repeated Word";
pub(crate) const DELETE_ALL_REPEATED: &str = "Delete All Repeated Words";
/// The language, or Do not check spelling, of text set in the Language window: DiaCraft's own name.
pub const SET_LANGUAGE: &str = "Set Language";

// ---- the rule that lets a result choose ----------------------------------------------------------------------------------------------------------------

/// The classifier lists each of some shapes was an item of, before a step and after it (`draw::container::classifier_lists_held`), the shapes in the same order both times.
pub(crate) type ListsHeld = Vec<Vec<u32>>;

/// The name a change of the lists gives a step: [`INSERT_INTO_LIST`] when one of the shapes is in a list it was not in before, else [`REMOVE_FROM_LIST`] when one left a list it was in, else
/// `None`, which keeps the command's own name. `was` and `now` are the lists of the same shapes in the same order; a shape the step made held none before.
pub(crate) fn by_list_change(was: &ListsHeld, now: &ListsHeld) -> Option<&'static str> {
    let none: Vec<u32> = Vec::new();
    let held = |lists: &ListsHeld, at: usize| lists.get(at).unwrap_or(&none).iter().copied().collect::<std::collections::HashSet<u32>>();
    let mut left = false;
    for at in 0..now.len().max(was.len()) {
        let (before, after) = (held(was, at), held(now, at));
        if after.iter().any(|list| !before.contains(list)) {
            return Some(INSERT_INTO_LIST);
        }
        left |= before.iter().any(|list| !after.contains(list));
    }
    left.then_some(REMOVE_FROM_LIST)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/undo_label/tests.rs"]
mod tests;
