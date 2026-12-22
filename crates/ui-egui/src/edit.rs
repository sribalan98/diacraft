//! Drawing with the mouse and keyboard: the Pointer Tool and the Connector tool on the drawing area, the selection and its handles, the
//! Shapes window's tiles dropped on the page, text edited in place.
//!
//! **Every change is a command** (`docs/commands/README.md`), one undo step each, so Undo and Ctrl+Z cover all of it; the selection lives
//! here and not in the document. **A drag is drawn at once and committed on release**: while the button is down the window paints a light
//! preview over the last picture and sends nothing, and the preview stays where the shapes now are until the render worker's new picture
//! arrives, so nothing jumps back. **What the pointer meets comes from the model** (`scene`), not the picture. The parts: `drags` (a drag
//! and where it lands), `handles` (the pin, control handles, callouts, the text block), `connectors`, `drawing` (the drawing tools, Edit
//! Points, tiles), `typing` (text in place), `overlay` (what is painted over the picture), `keyboard`, and `geom` and `cx` for geometry.

pub mod geom;
pub mod scene;

pub(crate) mod connectors;
mod cx;
pub(crate) mod drags;
pub(crate) mod drawing;
mod handles;
pub(crate) mod keyboard;
mod overlay;
mod phases;
mod tool;
pub(crate) mod typing;

pub use self::connectors::autoconnect;
pub use self::connectors::conn_edges::MAX_WINDOW_SHAPES;
pub use self::drags::snapping;
pub use self::drawing::list_place;
pub use self::handles::block::ShownBlock;
pub use self::overlay::paint::MAX_POINTS_MARKED;
pub use self::typing::text::{plain_text, shape_text};
pub use cx::Cx;
pub use tool::Tool;

pub(crate) use self::drawing::tiles::TileDrag;
pub(crate) use drags::finger::TapDo;
pub(crate) use typing::text_menu::text_area_id;

use egui::{Pos2, Ui};
use serde_json::{Value, json};

use diacraft_units::Unit;

pub(crate) use self::connectors::conn_edges::min_gap_range;
pub(crate) use self::drawing::draw::tool_of_command;
use self::geom::P;
use self::scene::{Item, Scene};
pub(crate) use self::typing::text::is_storable;
use crate::app::DiacraftApp;

/// How far, in points, the pointer must move with the button down before a press becomes a drag.
pub(crate) const DRAG_START: f32 = 4.0;
/// How near, in points, the pointer must be to a line to hit it.
pub(crate) const HIT_REACH: f32 = 5.0;
/// How near, in points, to a handle or the end of a connector to take hold of it.
pub(crate) const HANDLE_REACH: f32 = 8.0;
/// How near, in points, to a connection point to be glued to it.
pub(crate) const POINT_REACH: f32 = 10.0;
/// The least a side of a shape can be made by dragging a handle, in inches.
pub(crate) const LEAST_SIZE: f64 = 0.1;
/// How long a preview of a finished edit is kept waiting for the picture that shows it. After this the picture is trusted to be late and
/// the preview goes.
const PREVIEW_PATIENCE: std::time::Duration = std::time::Duration::from_millis(1500);

/// The primary button and the pointer in one frame.
struct Pointer {
    /// Where the pointer last was, anywhere in the window.
    latest: Option<Pos2>,
    /// Where it is when it is over the drawing area and nothing is over that.
    over: Option<Pos2>,
    pressed: bool,
    down: bool,
    released: bool,
    mods: egui::Modifiers,
}

/// A finished edit whose result the picture on the screen does not show yet: the outlines are painted where the shapes now are.
struct After {
    page: u32,
    revision: u64,
    paths: Vec<Vec<P>>,
    /// When the edit finished, by the window's clock.
    since: std::time::Duration,
}

/// A click of the Pointer Tool on empty paper: where a Paste with nothing selected goes.
#[derive(Clone, Copy)]
pub(crate) struct ClickPlace {
    /// The page the click was on.
    pub page: u32,
    /// The drawing it was in (`Session::document_serial`): another drawing's pages have the same ids.
    pub document: u64,
    /// Where, in paper inches from the page's lower left.
    pub at: P,
}

/// What the window remembers of drawing: the tool, the selection, the gesture in progress, the text being edited.
#[derive(Default)]
pub(crate) struct EditState {
    pub tool: Tool,
    /// The Format Painter, while it is on: the look it picked up and whether it stays on (`painter.rs`). A mode of the drawing area beside the tools: choosing a tool puts it down.
    pub(crate) painter: Option<crate::painter::Painter>,
    /// The selected shapes of [`EditState::selection_page`], **the one chosen first leading** (what Align and the shape operations take as the first shape,
    /// `operations.rs`): a click or a press selects one shape alone, a Shift-click or a Ctrl-click adds a shape at the end, a rubber band lists the shapes it
    /// takes in the page's order (back to front) and a Shift-rubber-band adds them after what was selected.
    selection: Vec<u32>,
    selection_page: Option<u32>,
    scene: Option<Scene>,
    gesture: Option<drags::gesture::Gesture>,
    tile: Option<TileDrag>,
    text: Option<typing::text::TextEditing>,
    /// The editors that steps of the history closed, for an Undo to open again (`reopen.rs`).
    closed_editors: typing::reopen::ClosedEditors,
    /// What the text editor draws with, and what it drew (`text_view.rs`).
    text_canvas: typing::text_view::TextCanvas,
    after: Option<After>,
    /// Where the pointer was over the page (inches) in the last frame, for the highlight of the connection point under it.
    hover: Option<P>,
    /// Where the last right click on the page was, or where the keyboard's menu opened (`keyboard_menu.rs`), in inches: what Paste in the context menu pastes at.
    context: Option<P>,
    /// Where the last press on the drawing area was, in inches: where the keyboard's menu opens with nothing selected (`keyboard_menu.rs`).
    last_press: Option<P>,
    /// The click on empty paper a Paste with nothing selected goes to (`clipboard.rs`).
    pub(crate) click: Option<ClickPlace>,
    /// The shape under the last right click on the page, by `ID`, if one was, or the one the keyboard's menu is about (Show ShapeSheet in the context menu opens its sheet).
    context_hit: Option<u32>,
    /// The menu Shift+F10 or the Menu key asked for, while it is open (`keyboard_menu.rs`).
    key_menu: Option<keyboard::keyboard_menu::KeyMenu>,
    /// The drawing's popup shows the menu of the open text (`text_menu.rs`).
    text_menu: bool,
    /// A right click on the open text asked for its menu in this frame, which the mini toolbar opens with.
    pub(crate) text_asked: bool,
    told_unread: bool,
    /// Where the text block of the shape selected is, for the Text Block tool: read again when the drawing, the page or the shape changes.
    block: Option<handles::block::BlockView>,
    /// The guides selected, by `ID`, none or one or several (Select by Type › Guides takes every guide of the page). Selecting shapes with the pointer or
    /// the keyboard drops them and selecting a guide drops the shapes; only Select by Type with Shapes and Guides ticked sets both.
    guides: Vec<u32>,
    /// A guide being dragged out of a ruler, and where the pointer is on the page while it is over the drawing area.
    ruler: Option<drags::guides::RulerDrag>,
    ruler_pointer: Option<P>,
    /// The segments and shapes the pointer came near while a drawing tool is on or the end of a line is dragged, for their extension lines (`extend.rs`).
    extend: drags::extend::Extend,
    /// AutoConnect: the shape the pointer rests on and the flyout open (`autoconnect.rs`).
    pub(crate) auto: connectors::autoconnect::AutoState,
    /// The places the pointer went through in this frame, as egui gave them (a stroke of the Pencil or the Freeform tool is made of them, `draw.rs`).
    trail: Vec<Pos2>,
    /// The drawing tool last used: the own part of the Drawing Tools split button shows and runs it (Home, Tools).
    pub(crate) last_pen: Option<diacraft_engine::draw::pen::Tool>,
    /// Whether Vertical Text Box was the row last chosen in the menu of the Insert tab's Text Box button, whose own part is that row. The
    /// window's, not the drawing's: no cell holds it and choosing takes no undo step.
    pub(crate) vertical_text_box: bool,
    /// The route of the one connector selected, for the handles on its legs (`legs.rs`).
    legs: Option<connectors::legs::Legs>,
    /// The end of the leader of the one callout selected, for its yellow handle (`callout.rs`).
    tip: Option<handles::callout::Tip>,
    /// The control handles of the one shape selected (`controls.rs`).
    controls: Option<handles::controls::Handles>,
    /// The marks the Pencil shows on the one shape selected, the vertex selected and the handles of an arc (`points.rs`).
    points: drawing::points::Points,
    /// The pin of the selection: whether it shows, and where the pin of several shapes is (`pin.rs`).
    pin: handles::pin::PinState,
    /// The drawing, page and shape the end of a leader was last asked for (`callout.rs`), found or not, so that a shape that is no callout is not asked about again until something changes.
    tip_asked: Option<(u64, u64, u32, u32)>,
    /// The page as the engine's snap reads it (its guides, its grid, its settings), kept while the document and the page stay as they are.
    snap_page: Option<drags::snapping::SnapCache>,
    /// What makes the index of a page's shapes and the targets of a drag ready off the window's thread, and how many answers it has given: a landing worked out
    /// before an answer is worked out again after it.
    reader: crate::canvas::snap_reader::SnapReader,
    /// Whether the reader was given by the caller (`DiacraftApp::with_snap_reader`) and not the window's own.
    reader_given: bool,
    reads_done: u64,
    /// Where the tile being dragged would land, and what it was worked out for, so that a frame with the pointer still asks nothing.
    tile_landing: Option<drawing::tiles::TileLanding>,
    /// Where the ghost of the tile being dragged was drawn in the last frame, on the screen.
    tile_ghost: Option<egui::Rect>,
    /// What dropping the master of the tile being dragged would make, worked out once for the drag (`tiles.rs`).
    tile_shape: Option<drawing::tiles::TileShapeKept>,
    /// The `snap` of the answer of the last command a drag sent with it: what it snapped to and the shapes it held to guides (`held`).
    last_snap: Option<Value>,
    /// The document's Snap & Glue settings, with the drawing's generation and the revision they were read at: what the Dynamic Grid box shows
    /// and the window's own glue reads every frame, read once for each revision of a drawing (`snapping.rs`, `snap_settings_now`).
    settings: std::cell::Cell<Option<((u64, u64), diacraft_engine::snap::SnapSettings)>>,
}

/// Where the drag in progress would land, for `ui.inspect` and the tests: what the preview shows and the release sends.
#[derive(Clone, Debug, PartialEq)]
pub struct DragPreview {
    /// A move: how far the pointer takes the shapes, in paper inches: the distance the release sends (`shape.move` holds each shape by its own move locks, and says why).
    pub delta: Option<(f64, f64)>,
    /// A move: the shapes a move lock holds, each with how far it goes (paper inches), in the order of their `ID`s: where its ghost is. A shape no lock holds goes `delta`.
    pub locked: Vec<(u32, (f64, f64))>,
    /// A resize: where the shape's box goes (lower left, then width and height, paper inches).
    pub sized: Option<diacraft_engine::snap::BoxAt>,
    /// A turn by the rotation handle: the angle the shape comes to, in degrees from just over -180 up to 180.
    pub turned: Option<f64>,
    /// The Text tool's drag: the corner the press landed at and the corner the pointer's lands at, paper inches: the box `text.box` is sent when the edit ends.
    pub corners: Option<(P, P)>,
    /// A guide's drag, or one out of a ruler: where the guide goes, along its axis.
    pub guide_at: Option<f64>,
    /// A guide point's drag, or one out of the rulers' corner: where the point goes.
    pub guide_point: Option<P>,
    /// A guide's drag: the shapes held to it, which go with it.
    pub held: Vec<u32>,
    /// A join or a reshape: where the end dragged goes, and the shape and connection point it is glued to there, if one is.
    pub end: Option<(f64, f64)>,
    pub end_glued: Option<(u32, u32)>,
    /// A join or a reshape: the connector or line whose path the end would be glued to at `end`, a connection point added there, when it is let go on one with no
    /// connection point within reach.
    pub end_on: Option<u32>,
    /// A leg dragged by hand (`legs.rs`): the line it lands on, in paper inches (its height for a level leg, its place along x for an upright one).
    pub leg_to: Option<f64>,
    /// What the snap pulled the drag to, and what lies where it lands: the engine's marks, which the preview draws.
    pub marks: Vec<drags::snapping::Mark>,
    /// Whether the release sends `snap`.
    pub snap: bool,
}

impl EditState {
    /// Forgets everything about the old drawing: another one replaced it. The reader of pages is kept: what it is working on is of the old drawing, and its answer finds no
    /// page it is for.
    pub fn reset(&mut self) {
        let (tool, reader, given, pen, vertical) =
            (self.tool, std::mem::take(&mut self.reader), self.reader_given, self.last_pen, self.vertical_text_box);
        // The text editor's renderer holds the faces: it stays, and what it drew of the drawing goes.
        let mut text_canvas = std::mem::take(&mut self.text_canvas);
        text_canvas.forget();
        *self = EditState::default();
        (self.tool, self.reader, self.reader_given, self.last_pen, self.text_canvas) = (tool, reader, given, pen, text_canvas);
        self.vertical_text_box = vertical;
    }

    /// Moves what belongs to the window and not to one view into `to`, the state of the view that comes to the front: the tool, the Format Painter, the drawing tool last
    /// used, the choice of the vertical text box, the reader of pages, the text editor's renderer and the editors an Undo opens again. What is left in `self` is the state of
    /// the view that goes to the back, with those parts empty. Every other part of the state is each view's own.
    pub(crate) fn hand_over(&mut self, to: &mut EditState) {
        to.tool = self.tool;
        to.painter = self.painter.take();
        to.last_pen = self.last_pen;
        to.vertical_text_box = self.vertical_text_box;
        to.reader = std::mem::take(&mut self.reader);
        to.reader_given = self.reader_given;
        to.reads_done = self.reads_done;
        to.text_canvas = std::mem::take(&mut self.text_canvas);
        to.closed_editors = std::mem::take(&mut self.closed_editors);
    }

    /// Calls off a drag under way, as Escape does: a tile carried over the drawing, the gesture of the pointer and a guide pulled out of a ruler.
    pub(crate) fn call_off_drag(&mut self) {
        self.auto.close_flyout();
        self.tile = None;
        self.tile_landing = None;
        self.tile_ghost = None;
        self.tile_shape = None;
        self.gesture = None;
        self.ruler = None;
    }

    /// The selected shapes' `ID`s.
    pub fn selection(&self) -> &[u32] {
        &self.selection
    }

    /// The page the selected shapes are on (what the shape operations are asked about). `None` before anything was selected.
    pub(crate) fn selection_page(&self) -> Option<u32> {
        self.selection_page
    }

    /// The scene last made of a page, if one has been.
    pub(crate) fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    /// Where the right click that opened the context menu was, in inches of the page.
    pub(crate) fn context_at(&self) -> Option<(f64, f64)> {
        self.context
    }

    /// The shape under the right click that opened the context menu, if one was (the menu's Show ShapeSheet opens its sheet, or the page's when none was): what a click there
    /// selects, or the shape selected under it, a member a second click selected included. Its own items head the menu (`shape_actions.rs`).
    pub(crate) fn context_hit(&self) -> Option<u32> {
        self.context_hit
    }

    /// What a delete or a cut of the shapes `named` of page `page` leaves selected, from its `answer`: the shapes it removed ([`removed_by`]) leave the selection, and when that
    /// empties it, the shapes the answer says to select after are selected ([`selected_by`]). A selection the person changed while a cut waited for the system clipboard, which
    /// holds nothing removed, is left as it is.
    pub(crate) fn after_removal(&mut self, page: u32, answer: &Value, named: &[u32]) {
        let gone = removed_by(answer, named);
        let dropped = self.selection_page == Some(page) && self.selection.iter().any(|id| gone.contains(id));
        self.drop_from_selection(page, &gone);
        if dropped
            && self.selection.is_empty()
            && let Some(then) = selected_by(answer)
        {
            self.selection = then;
        }
    }

    /// Takes the shapes `gone` of page `page`, which are no longer there, out of the selection.
    fn drop_from_selection(&mut self, page: u32, gone: &std::collections::HashSet<u32>) {
        if self.selection_page != Some(page) || !self.selection.iter().any(|id| gone.contains(id)) {
            return;
        }
        self.selection.retain(|id| !gone.contains(id));
        if self.selection.is_empty() {
            self.clear_selection_after_cut();
        }
    }

    /// Whether anything is selected: a shape, or a guide.
    pub(crate) fn anything_selected(&self) -> bool {
        !self.selection.is_empty() || !self.guides.is_empty()
    }

    /// Forgets the selection and the drag: the shapes were cut.
    pub(crate) fn clear_selection_after_cut(&mut self) {
        self.selection.clear();
        self.gesture = None;
        self.after = None;
    }

    /// Whether a text box is open over a shape.
    pub fn editing_text(&self) -> bool {
        self.text.is_some()
    }

    /// Whether a drag is in progress.
    pub fn dragging(&self) -> bool {
        self.gesture.as_ref().is_some_and(|g| g.active) || self.tile.is_some() || self.ruler.is_some()
    }

    /// The guide selected, when exactly one is.
    pub fn guide(&self) -> Option<u32> {
        match self.guides.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    }

    /// The guides selected, in the order they were taken.
    pub fn guides(&self) -> &[u32] {
        &self.guides
    }

    /// Lets go of a gesture, a tile or a guide being dragged: the drawing area is not drawn any more (Presentation Mode).
    pub(crate) fn forget_drags(&mut self) {
        self.gesture = None;
        self.tile = None;
        self.forget_ruler_drag();
    }

    /// Drops a guide being dragged out of a ruler: the rulers are hidden.
    pub(crate) fn forget_ruler_drag(&mut self) {
        self.ruler = None;
        self.ruler_pointer = None;
    }

    /// The `snap` the last drag's command answered with (`null` when it was sent without), if a drag has sent one.
    pub fn last_snap(&self) -> Option<&Value> {
        self.last_snap.as_ref()
    }
}

impl DiacraftApp {
    /// The selected shapes of the page on view.
    pub fn selection(&self) -> &[u32] {
        self.ui.edit.selection()
    }

    /// The guides selected on the page on view, in the order they were taken: none, one or several.
    pub fn selected_guide_ids(&self) -> &[u32] {
        self.ui.edit.guides()
    }

    /// The `snap` the last drag's command answered with: what the engine snapped it to, and in `held` the shapes it holds to guides.
    pub fn last_snap(&self) -> Option<&Value> {
        self.ui.edit.last_snap()
    }

    /// Whether the shapes selected are all in one list (the page's, or one group's members): what `shape.group` takes. Shapes the scene does not
    /// know are left to the command to refuse.
    pub(crate) fn selection_in_one_list(&self) -> bool {
        let Some(scene) = &self.ui.edit.scene else { return true };
        let mut parents = self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).map(|item| item.parent);
        let Some(first) = parents.next() else { return true };
        parents.all(|parent| parent == first)
    }

    /// The group and the shapes Add to Group is given for the selection ("select a shape and the group together"): with exactly
    /// one group among the shapes selected, that group; with several, the first group in selection order, which then takes every other shape selected, the other groups too,
    /// whether a loose shape was selected before it or not. Every other shape is beside the group, in its list. `None` for any other selection.
    pub(crate) fn selection_to_add(&self) -> Option<(u32, Vec<u32>)> {
        self.selection_to_add_or_why().ok()
    }

    /// [`Self::selection_to_add`], and the words that say why the row is grey when it is.
    pub(crate) fn selection_to_add_or_why(&self) -> std::result::Result<(u32, Vec<u32>), &'static str> {
        const ONE_GROUP: &str = "select one group and the shapes to add to it";
        let scene = self.ui.edit.scene.as_ref().ok_or(ONE_GROUP)?;
        let selected: Vec<&scene::Item> = self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).collect();
        let mut groups = selected.iter().filter(|item| item.kind == scene::Kind::Group);
        let group = match (groups.next(), groups.next()) {
            (Some(group), None) => *group,
            (None, _) => return Err(ONE_GROUP),
            // Several groups: the first group in selection order takes the rest, whether or not a loose shape was selected before it.
            (Some(group), Some(_)) => *group,
        };
        let others: Vec<u32> = selected.iter().filter(|item| item.id != group.id && item.parent == group.parent).map(|item| item.id).collect();
        if others.is_empty() || others.len() + 1 != selected.len() {
            return Err(ONE_GROUP);
        }
        Ok((group.id, others))
    }

    /// The shapes selected that are members of a group: what Remove from Group takes out.
    pub(crate) fn selected_members(&self) -> Vec<u32> {
        let Some(scene) = &self.ui.edit.scene else { return Vec::new() };
        self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).filter(|item| item.parent.is_some()).map(|item| item.id).collect()
    }

    /// Whether every shape selected is a connector, and one is: the shapes a connector's right-click menu is for (`ribbon/spec.rs`, `CONNECTOR_MENU`).
    pub(crate) fn selection_is_connectors(&self) -> bool {
        let Some(scene) = &self.ui.edit.scene else { return false };
        let selected = &self.ui.edit.selection;
        !selected.is_empty() && selected.iter().all(|id| scene.get(*id).is_some_and(|item| item.kind == scene::Kind::Connector))
    }

    /// What kinds of shape are selected: `(connectors, others)`, whether the selection holds a connector and whether it holds any other shape. The Change Shape gallery lists the masters
    /// that fit (a connector is changed only to a connector, and any other shape only to a master that is not one). With no scene to ask, both: the engine refuses what does not fit.
    pub(crate) fn selection_kinds(&self) -> (bool, bool) {
        let Some(scene) = &self.ui.edit.scene else { return (true, true) };
        let mut kinds = (false, false);
        for item in self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)) {
            if item.kind == scene::Kind::Connector {
                kinds.0 = true;
            } else {
                kinds.1 = true;
            }
        }
        if kinds == (false, false) { (true, true) } else { kinds }
    }

    /// Why `shape.group` does not take the shape `id` alone (Group and Convert to Group render greyed for a whole group): it
    /// is a group. `None` for any other shape, and with no scene to ask, which leaves the command to refuse. A guide is never among the shapes selected.
    pub(crate) fn group_alone_refusal(&self, id: u32) -> Option<&'static str> {
        let item = self.ui.edit.scene.as_ref()?.get(id)?;
        (item.kind == scene::Kind::Group).then_some("a group is not grouped by itself: select another shape with it")
    }

    /// Whether any shape selected is a group (what `shape.ungroup` takes apart). With no scene to ask it says yes and leaves the command to refuse.
    pub(crate) fn selection_has_group(&self) -> bool {
        let Some(scene) = &self.ui.edit.scene else { return true };
        self.ui.edit.selection.iter().filter_map(|id| scene.get(*id)).any(|item| item.kind == scene::Kind::Group)
    }

    /// The corners, in inches on the page, of the shape `id` on the page the scene holds: for what shows a shape (Find Next brings the match into view).
    pub(crate) fn scene_corners(&self, id: u32) -> Option<[geom::P; 4]> {
        self.ui.edit.scene.as_ref()?.get(id).map(|item| item.corners)
    }

    /// Selects `ids` on the page on view; an `ID` the page does not have is ignored.
    pub fn select(&mut self, ids: &[u32]) {
        let Some(page) = self.current_page() else { return };
        self.ensure_scene(page);
        let known: Vec<u32> = match &self.ui.edit.scene {
            Some(scene) => ids.iter().copied().filter(|id| scene.get(*id).is_some()).collect(),
            None => Vec::new(),
        };
        self.set_selection(page, dedup(known));
    }

    /// Selects shape `id` of `page` alone though the scene holds no item for it: a member of a group whose Selection is Group only, which a pointer is not offered and the Drawing
    /// Explorer reaches. The selection is pruned when the page's scene is next built.
    pub(crate) fn select_unseen(&mut self, page: u32, id: u32) {
        self.set_selection(page, vec![id]);
    }

    fn set_selection(&mut self, page: u32, ids: Vec<u32>) {
        self.ui.edit.selection = ids;
        self.ui.edit.selection_page = Some(page);
        self.ui.edit.guides.clear();
    }

    /// Where the drag in progress would land if the button came up now: the move, the resize or the guide the preview shows (`None` when no such drag
    /// is on).
    pub fn drag_preview(&self) -> Option<DragPreview> {
        let edit = &self.ui.edit;
        let none = DragPreview {
            delta: None,
            locked: Vec::new(),
            sized: None,
            turned: None,
            corners: None,
            guide_at: None,
            guide_point: None,
            held: Vec::new(),
            end: None,
            end_glued: None,
            end_on: None,
            leg_to: None,
            marks: Vec::new(),
            snap: false,
        };
        match edit.ruler {
            Some(drags::guides::RulerDrag::Line { at, .. }) => return Some(DragPreview { guide_at: at, ..none }),
            Some(drags::guides::RulerDrag::Point { at }) => return Some(DragPreview { guide_point: at, ..none }),
            None => {}
        }
        let g = edit.gesture.as_ref().filter(|g| g.active && g.landing.worked_out())?;
        let l = &g.landing;
        let delta = matches!(g.mode, drags::gesture::Mode::Move { .. }).then_some(l.delta);
        let held = match &g.mode {
            drags::gesture::Mode::Guide { held, .. } | drags::gesture::Mode::GuidePoint { held, .. } => held.clone(),
            _ => Vec::new(),
        };
        let (end, end_glued, end_on) = match l.end {
            Some(drags::gesture::Target::Free(p)) => (Some(p), None, None),
            Some(drags::gesture::Target::Point { id, index, at }) => (Some(at), Some((id, index)), None),
            // A place on a connector or a line: the end is drawn where it would be glued, with no connection point of its own yet.
            Some(drags::gesture::Target::Along { id, at }) => (Some(at), None, Some(id)),
            _ => (None, None, None),
        };
        Some(DragPreview {
            delta,
            locked: g.locked_moves(l.delta),
            sized: l.sized,
            turned: l.turn.map(|t| t.to),
            corners: l.corners,
            guide_at: l.guide_at,
            guide_point: l.guide_point,
            held,
            end,
            end_glued,
            end_on,
            leg_to: l.leg.map(|leg| leg.to),
            marks: l.marks.clone(),
            snap: l.snap,
        })
    }

    /// What the status bar says of the one selected shape: its width, height and angle, or of a 1-D shape its length and
    /// angle, the size it is being dragged to while a handle is. `None` with nothing selected, or several shapes.
    pub fn selection_summary(&self) -> Option<String> {
        if let Some(words) = self.guide_summary() {
            return Some(words);
        }
        // Shapes and guides selected together say no size.
        if !self.ui.edit.guides.is_empty() {
            return None;
        }
        // A pin dragged: where it lands.
        if let Some(words) = self.pin_words() {
            return Some(words);
        }
        let item = self.single()?;
        let moving = self.ui.edit.gesture.as_ref().filter(|g| g.active);
        let (lo, hi) = match moving {
            Some(g) => match &g.mode {
                drags::gesture::Mode::Resize { handle, basis, .. } => {
                    // The size along the shape's own axes, and the frame starts at (0, 0), so the size is the corner to corner distance.
                    let (lo, hi) = g.new_frame(*handle, *basis);
                    ((0.0, 0.0), (hi.0 - lo.0, hi.1 - lo.1))
                }
                _ => item.frame,
            },
            None => item.frame,
        };
        // While the rotation handle is dragged the status bar shows the angle the shape would be turned to.
        let angle = match moving.map(|g| &g.mode) {
            Some(drags::gesture::Mode::Rotate { pin, grab, start, .. }) => {
                let cx = self.cx_of(self.ui.page?)?;
                moving.map_or(item.degrees, |g| g.turn_to(&cx, *pin, *grab, *start))
            }
            _ => item.degrees,
        };
        let degrees = if angle.abs() < 0.05 { 0.0 } else { angle.rem_euclid(360.0) };
        let angle = angle_text(degrees);
        if let Some(length) = self.selected_length() {
            return Some(format!("Length: {length}   Angle: {angle}"));
        }
        let (width, height) = (self.size_words(hi.0 - lo.0), self.size_words(hi.1 - lo.1));
        Some(format!("Width: {width}   Height: {height}   Angle: {angle}"))
    }

    /// The distance between the ends of the one selected shape, as the status bar writes it, when that shape is one-dimensional.
    pub(crate) fn selected_length(&self) -> Option<String> {
        let (begin, end) = self.single()?.ends?;
        Some(self.size_words((end.0 - begin.0).hypot(end.1 - begin.1)))
    }

    /// A length of `paper` inches on the page shown, as the status bar writes it: in the page's measurement units, feet and
    /// inches in decimal feet as the snap labels count them, at the drawing's scale as Size & Position counts them, with up to three
    /// decimals and no trailing zeros, inches written "in".
    fn size_words(&self, paper: f64) -> String {
        let settings = self.ui.page.and_then(|page| self.page_settings_now(page)).unwrap_or_default();
        let unit = match settings.ruler_unit {
            Unit::FeetInches => Unit::Foot,
            unit => unit,
        };
        let name = match unit {
            Unit::Inch | Unit::InchFine => "in".to_owned(),
            _ => diacraft_engine::lengths::short_name(unit),
        };
        let value = three_decimal(unit.from_internal(paper / settings.drawing_scale));
        if name.is_empty() { value } else { format!("{value} {name}") }
    }

    /// The tool in use.
    pub fn tool(&self) -> Tool {
        self.ui.edit.tool
    }

    /// Changes the tool. A drag in progress is dropped.
    pub fn set_tool(&mut self, tool: Tool) {
        // A tool is a mode, and so is the Format Painter: choosing a tool puts the painter down (`painter.rs`).
        self.ui.edit.painter = None;
        if self.ui.edit.tool != tool {
            self.ui.edit.tool = tool;
            self.ui.edit.gesture = None;
            self.ui.edit.extend = drags::extend::Extend::default();
        }
        if let Tool::Draw(pen) = tool {
            self.ui.edit.last_pen = Some(pen);
        }
    }

    /// Whether the control `command` is the tool in use (so its button is drawn pressed).
    pub(crate) fn is_current_tool(&self, command: Option<&str>) -> bool {
        match command {
            Some("tool.pointer") => self.ui.edit.tool == Tool::Pointer,
            Some("tool.connector") => self.ui.edit.tool == Tool::Connector,
            Some("tool.text") => self.ui.edit.tool == Tool::Text,
            Some("tool.vertical_text") => self.ui.edit.tool == Tool::VerticalText,
            Some("tool.text_block") => self.ui.edit.tool == Tool::TextBlock,
            Some("tool.area_select") => self.ui.edit.tool == Tool::AreaSelect,
            Some("tool.lasso_select") => self.ui.edit.tool == Tool::Lasso,
            Some("format.painter") => self.ui.edit.painter.is_some(),
            Some(id) => tool_of_command(id).is_some_and(|pen| self.ui.edit.tool == Tool::Draw(pen)),
            None => false,
        }
    }

    /// Forgets the selection, the gesture and the text box: a new drawing, a file, or another page.
    pub(crate) fn edit_reset(&mut self) {
        self.ui.edit.reset();
    }

    /// Makes the scene of `page` at the session's revision if the one held is older, and drops from the selection what is no longer there.
    /// → whether the page has a scene.
    pub(crate) fn ensure_scene(&mut self, page: u32) -> bool {
        let revision = self.session.revision();
        let fresh = self.ui.edit.scene.as_ref().is_some_and(|s| s.page == page && s.revision == revision);
        if !fresh {
            // The scene held is the last one built of the drawing: the shapes the change did not write are copied from it, and not read again.
            let before = self.ui.edit.scene.take();
            self.ui.edit.scene = self.session.document().and_then(|doc| Scene::build_after(before.as_ref(), doc, page, revision));
            self.prune_selection(page);
        }
        self.ui.edit.scene.is_some()
    }

    /// What an Undo says was selected for the step it took back (`selected` and `page`: a Delete or a Cut). The window shows that page and selects those shapes in place
    /// of any selection made since, then prunes the selection as ever. An answer with no `selected` changes nothing.
    pub(crate) fn select_after_undo(&mut self, answer: &Value) {
        if !answer.get("selected").is_some_and(Value::is_array) {
            return;
        }
        let Some(page) = answer.get("page").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()) else { return };
        if self.session.document().is_none_or(|doc| doc.page(page).is_none()) {
            return;
        }
        self.ui.page = Some(page);
        self.ui.edit.gesture = None;
        self.ui.edit.after = None;
        self.set_selection(page, listed(answer, "selected"));
        self.ensure_scene(page);
    }

    fn prune_selection(&mut self, page: u32) {
        if self.ui.edit.selection_page != Some(page) {
            self.ui.edit.selection.clear();
            self.ui.edit.selection_page = Some(page);
            self.ui.edit.text = None;
        }
        if let Some(scene) = &self.ui.edit.scene {
            // A shape whose layer was locked or hidden after it was picked is no longer selected.
            self.ui.edit.selection.retain(|id| scene.get(*id).is_some() && scene.selectable(*id));
            if self
                .ui
                .edit
                .text
                .as_ref()
                .is_some_and(|t| t.new.is_none() && scene.get(t.id).is_none() && !t.is_unread_member_still_there(self.session.document()))
            {
                self.ui.edit.text = None;
            }
        }
    }

    /// The selected item when exactly one shape is selected.
    fn single(&self) -> Option<&Item> {
        match self.ui.edit.selection.as_slice() {
            [only] => self.ui.edit.scene.as_ref()?.get(*only),
            _ => None,
        }
    }

    /// Runs a command on behalf of the pointer or keyboard, and tells the person if it fails. → its answer.
    fn run_edit(&mut self, id: &str, params: &Value) -> Option<Value> {
        match self.execute(id, params) {
            Ok(value) => Some(value),
            Err(e) => {
                self.set_notice(&e.to_string());
                None
            }
        }
    }

    /// Remembers where `ids` now are, so their outlines stay painted until the picture of the new revision is on the screen.
    pub(crate) fn keep_preview(&mut self, page: u32, ids: &[u32]) {
        self.ensure_scene(page);
        let revision = self.session.revision();
        let paths: Vec<Vec<P>> = match &self.ui.edit.scene {
            Some(scene) => overlay::paint::preview_items(scene, ids).into_iter().flat_map(overlay::paint::preview_paths).collect(),
            None => Vec::new(),
        };
        self.ui.edit.after = (!paths.is_empty()).then(|| After { page, revision, paths, since: self.clock.now() });
    }

    /// Drops the preview of an edit once the picture shows it (or has been late long enough).
    fn settle_preview(&mut self, ctx: &egui::Context, page: u32) {
        let Some(after) = &self.ui.edit.after else { return };
        let shown = self.ui.pictures.image(page).is_some_and(|image| image.revision >= after.revision);
        let stale = self.clock.now().saturating_sub(after.since) > PREVIEW_PATIENCE || after.page != page || after.revision > self.session.revision();
        if shown || stale {
            self.ui.edit.after = None;
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
    }

    /// The drawing area's input and the text box, for one frame. Runs after the view is settled for the frame.
    pub(crate) fn edit_canvas(&mut self, ui: &Ui, response: &egui::Response, cx: &Cx) {
        let ctx = ui.ctx().clone();
        if self.edit_comments_and_modal(&ctx, cx) {
            return;
        }
        let frame = self.read_edit_pointer(ui, response, cx, &ctx);
        self.refresh_edit_scene(&ctx, cx, &frame);
        self.update_edit_handles(ui, &ctx, cx, &frame);
        self.edit_context_and_auto(ui, response, cx, &frame);
        self.edit_text_and_extend(ui, &ctx, response, cx, &frame);
        self.drive_edit_pointer(&ctx, response, cx, &frame);
        self.show_edit_tips(&ctx, response, cx, &frame);
    }

    fn canvas_pointer(&mut self, ctx: &egui::Context, response: &egui::Response, cx: &Cx, pointer: &Pointer) {
        // A press on a comment's marker opens the comment (`features/comments.rs`): the shape under it is not picked, and no gesture begins.
        if pointer.pressed
            && self.ui.edit.tool == Tool::Pointer
            && let Some(at) = pointer.over
            && let Some(id) = self.comment_marker_at(cx, at)
        {
            let _ = self.execute("window.showComment", &serde_json::json!({ "comment": id }));
            return;
        }
        if pointer.pressed
            && let Some(at) = pointer.over
        {
            self.begin_gesture(cx, at, pointer.mods);
        }
        if let Some(at) = pointer.latest
            && self.ui.edit.gesture.is_some()
        {
            self.update_gesture(cx, at, pointer.mods);
            if pointer.released || !pointer.down {
                // The second click of a double click does not go in to the member under it: the double click is on the group (`edit_text_at`).
                if response.double_clicked() && self.ui.edit.tool == Tool::Pointer {
                    self.keep_group_for_double_click();
                }
                self.finish_gesture(ctx, cx, at, pointer.mods);
            } else {
                ctx.request_repaint();
            }
        }
        if response.double_clicked() && self.ui.edit.tool == Tool::Pointer {
            self.edit_text_at(cx, pointer.over);
        }
    }

    fn canvas_cursor(&self, ctx: &egui::Context, cx: &Cx, over: Option<Pos2>) {
        use egui::CursorIcon;
        let Some(at) = over else { return };
        if self.ui.edit.text.is_some() {
            return;
        }
        // The Format Painter has no cursor of its own in egui: the one that says "a copy goes here".
        if self.ui.edit.painter.is_some() {
            ctx.set_cursor_icon(CursorIcon::Copy);
            return;
        }
        // The Pencil over a mark of the shape selected (`points.rs`): a hand over one it takes hold of, a stop sign over one the engine will not edit.
        if matches!(self.ui.edit.tool, Tool::Draw(_))
            && self.ui.edit.gesture.is_none()
            && let Some(cursor) = self.points_cursor(cx, cx.page_at(at))
        {
            ctx.set_cursor_icon(cursor);
            return;
        }
        if self.ui.edit.tool == Tool::Connector || matches!(self.ui.edit.tool, Tool::Draw(_) | Tool::AreaSelect | Tool::Lasso) {
            ctx.set_cursor_icon(CursorIcon::Crosshair);
            return;
        }
        if matches!(self.ui.edit.tool, Tool::Text | Tool::VerticalText) && self.ui.edit.gesture.is_none() {
            ctx.set_cursor_icon(CursorIcon::Text);
            return;
        }
        // The net's crosshair is the pointer from the press, not from the drag threshold.
        if let Some(gesture) = &self.ui.edit.gesture
            && (gesture.active || matches!(gesture.mode, drags::gesture::Mode::Marquee { .. }))
        {
            ctx.set_cursor_icon(gesture.cursor());
            return;
        }
        let p = cx.page_at(at);
        if self.ui.edit.tool == Tool::TextBlock {
            ctx.set_cursor_icon(self.block_cursor(cx, p));
            return;
        }
        // An AutoConnect arrow that shows is pressed.
        if self.ui.edit.tool == Tool::Pointer
            && let Some(cursor) = self.auto_cursor(cx, at)
        {
            ctx.set_cursor_icon(cursor);
            return;
        }
        if let Some(cursor) = self.handle_cursor(cx, p) {
            ctx.set_cursor_icon(cursor);
        } else if self.ui.edit.scene.as_ref().is_some_and(|s| s.hit(p, cx.reach(HIT_REACH)).is_some()) {
            ctx.set_cursor_icon(CursorIcon::Move);
        } else if let Some(cursor) = self.guide_cursor(cx, p) {
            ctx.set_cursor_icon(cursor);
        }
    }

    /// The distance between two lines of the grid as the view draws it, on each axis, in paper inches: the step of the places a click on a tile tries. The
    /// grid is the snap's (the drawing's units and scale, and the display's scaling); an axis with no line steps by an eighth of an inch.
    fn grid_pitch(&mut self, cx: &Cx) -> (f64, f64) {
        let [x, y] = self.grid_marks(cx.page, cx.view.scale());
        let pitch = |m: Option<diacraft_engine::snap::Marks>| m.map_or(0.125, |m| m.pitch);
        (pitch(x), pitch(y))
    }

    /// What the status bar says of the one guide selected: which way it runs and where it is, or where a guide point is, as the ruler reads it. With several selected it
    /// says nothing of them: no number of selected items is shown.
    fn guide_summary(&self) -> Option<String> {
        let page = self.ui.page?;
        let id = self.ui.edit.guide()?;
        if !self.ui.edit.selection.is_empty() {
            return None;
        }
        let cx = self.cx_of(page)?;
        if let Some(point) = self.selected_point(page) {
            return drags::guides::point_words(&cx, point.at).map(|words| format!("Guide point at {words}"));
        }
        let key = (self.ui.generation, self.session.revision(), page);
        let line = self.ui.edit.snap_page.as_ref().filter(|c| c.key() == key)?.page.guides.iter().find(|g| g.id == id).copied()?;
        let s = &cx.settings;
        let (origin, which) =
            if line.axis == diacraft_engine::snap::Axis::X { (s.ruler_origin.0, "Vertical") } else { (s.ruler_origin.1, "Horizontal") };
        let unit = diacraft_engine::lengths::ruler_unit(s.ruler_unit);
        let value = (line.at / s.drawing_scale - origin) / diacraft_engine::lengths::inches_per_unit(unit);
        value
            .is_finite()
            .then(|| format!("{which} guide at {} {}", crate::canvas::grid::ruler_label(value), diacraft_engine::lengths::short_name(unit)))
    }
}

/// The keys held: the ones egui was told of, and the ones the press itself carries (a press given by the control channel has them on the
/// event and sends no separate word of them).
pub(crate) fn held_keys(i: &egui::InputState) -> egui::Modifiers {
    let on_press = i.events.iter().rev().find_map(|e| match e {
        egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, modifiers, .. } => Some(*modifiers),
        _ => None,
    });
    on_press.map_or(i.modifiers, |m| m | i.modifiers)
}

/// The words that say how many shapes and guides are selected together: "1 shape and 3 guides are selected".
pub(crate) fn mixed_words(shapes: usize, guides: usize) -> String {
    let shape = if shapes == 1 { "shape" } else { "shapes" };
    let guide = if guides == 1 { "guide" } else { "guides" };
    format!("{shapes} {shape} and {guides} {guide} are selected")
}

/// The ids once each, in order.
fn dedup(ids: Vec<u32>) -> Vec<u32> {
    let mut seen = Vec::with_capacity(ids.len());
    for id in ids {
        if !seen.contains(&id) {
            seen.push(id);
        }
    }
    seen
}

/// A length as the status bar shows it: up to three decimal places, rounded half away from zero, with
/// the trailing zeros dropped. The pane rounds its numbers to four places, so the value is taken from that rounding before the three
/// places (0.875 in is 22.225 mm, which reads as 22.225 mm and not as 22.224 from the binary value below it).
fn three_decimal(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let ten_thousandths = (value * 10_000.0).round();
    let negative = ten_thousandths < 0.0;
    let magnitude = ten_thousandths.abs();
    // A number too big for `i64` is shown as its largest rather than wrapping (a hostile file's coordinate).
    let scaled = if magnitude >= 9.0e15 { i64::MAX - 5 } else { magnitude as i64 };
    let thousandths = scaled.saturating_add(5) / 10;
    let mut fraction = String::new();
    let rest = thousandths % 1000;
    if rest != 0 {
        fraction = format!(".{rest:03}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let text = format!("{}{fraction}", thousandths / 1000);
    if negative && thousandths > 0 { format!("-{text}") } else { text }
}

/// An angle as the status bar shows it: up to two decimal places, rounded half away from zero, with the trailing zeros dropped, and "deg".
fn angle_text(degrees: f64) -> String {
    if !degrees.is_finite() {
        return format!("{degrees:.0} deg");
    }
    let hundredths = (degrees * 100.0).round();
    if !hundredths.is_finite() {
        return format!("{degrees:.0} deg");
    }
    let negative = hundredths < 0.0;
    let magnitude = hundredths.abs();
    let scaled = if magnitude >= 9.0e16 { i64::MAX - 5 } else { magnitude as i64 };
    let mut fraction = String::new();
    let rest = scaled % 100;
    if rest != 0 {
        fraction = format!(".{rest:02}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let text = format!("{}{fraction}", scaled / 100);
    if negative && scaled > 0 { format!("-{text} deg") } else { format!("{text} deg") }
}

/// A JSON number for a length in inches, rounded to a millionth of an inch: arithmetic noise does not reach the document.
pub(crate) fn inch(v: f64) -> Value {
    json!((v * 1.0e6).round() / 1.0e6)
}

/// The shape `ID`s the answer of a command lists under `key`; empty when it lists none.
fn listed(answer: &Value, key: &str) -> Vec<u32> {
    answer
        .get(key)
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
        .unwrap_or_default()
}

/// The shapes among `named` that a delete or a cut removed: every one its answer does not list under `locked`, the shapes its locks kept. A delete or a cut that
/// removed nothing therefore drops nothing from the selection (a locked shape selected on its own stays selected, and after a container goes and its
/// locked member stays nothing is selected, the member not being named).
fn removed_by(answer: &Value, named: &[u32]) -> std::collections::HashSet<u32> {
    let kept: std::collections::HashSet<u32> = listed(answer, "locked").into_iter().collect();
    named.iter().copied().filter(|id| !kept.contains(id)).collect()
}

/// The shapes the answer of a delete or a cut says to select after, under `selected`: the one locked list item that stayed when a container round a classifier list went.
/// `None` when the answer names none.
fn selected_by(answer: &Value) -> Option<Vec<u32>> {
    Some(listed(answer, "selected")).filter(|ids| !ids.is_empty())
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/edit/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/ui-egui/src/edit/seams.rs"]
mod seams;
