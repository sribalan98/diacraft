//! AutoConnect in the window: the arrows round the shape the pointer rests on, the flyout of masters, and what a click, a drag and the keys
//! do with them.
//!
//! The rules are `docs/commands/connectors.md`, "AutoConnect in the window",
//! which also names DiaCraft's own choices: the delays, the blues, the strip and the keys. **Every change is one
//! `connector.autoconnect`**: a click sends `existing`, a master `master`, a drag `to`. A page-sized master is dropped on the page and joined to
//! nothing, a Raised Bed has no arrows, and a shape with no connection point has them, as the
//! engine glues to the whole of it. There is no circle handle and no "Glue to Shape" tip: the page that names them describes
//! the reference app's web version, and the desktop shows the arrows alone.

mod auto_state;
mod side;
mod update;

pub use side::Side;

pub(crate) use auto_state::AutoState;
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::snap::{drop_copy, drop_preview};
use egui::{Context, CornerRadius, Key, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::scene::{Item, Kind};
use crate::edit::{Cx, HIT_REACH, Tool};
use crate::help::ScreenTips as _;
use crate::host::stencil_host::PersonDrop;
use crate::stencils::{Art, Figure, MasterInfo, StencilInfo};
use crate::window::theme::Tokens;

/// How long the pointer must rest on a shape for its arrows to show.
pub const ARROWS_DELAY: Duration = Duration::from_millis(250);
/// How long the pointer must rest on an arrow for the flyout to open.
pub const FLYOUT_DELAY: Duration = Duration::from_millis(400);
/// How long the flyout stays after the pointer has left both the arrow and the flyout.
pub const FLYOUT_GRACE: Duration = Duration::from_millis(250);
/// The most masters the flyout offers.
pub const MAX_FLYOUT: usize = 4;

/// The base of an arrow's triangle (across the side it is on), its height (out from the side), the room between the shape's box and its base, and the slack round it that still
/// counts as on it, in points.
const ARROW_BASE: f32 = 18.0;
const ARROW_LEN: f32 = 11.0;
const ARROW_GAP: f32 = 8.0;
/// The room between the box and an arrow's base while the shape is selected: its handles stand on the box's edge (12 across) and its rotation handle's stem runs up from the
/// top, so the arrows stand a little farther off.
const ARROW_GAP_SELECTED: f32 = 13.0;
const ARROW_SLACK: f32 = 3.0;
/// A tile of the flyout, the room between tiles and between the tiles and the edge of the flyout, in points.
const TILE: f32 = 44.0;
const TILE_GAP: f32 = 4.0;
const FLYOUT_PAD: f32 = 5.0;
/// How far a flyout overlaps the arrow it stands beside, so that the pointer has no gap to cross.
const FLYOUT_OVERLAP: f32 = 2.0;
/// The room kept between the flyout and the edge of the drawing area.
const EDGE: f32 = 4.0;

/// One arrow of a shape, on the screen: a click on it joins the nearest neighbour or makes a copy, a rest on it opens the flyout, a drag from it onto a shape joins it.
#[derive(Clone, Copy, Debug)]
pub struct Arrow {
    pub side: Side,
    /// The triangle.
    pub tri: [Pos2; 3],
    /// What a press takes: the triangle and a little round it, clear of the selection handles on the box's own edge.
    pub hit: Rect,
    /// What keeps the arrows showing while the pointer crosses from the shape to one of them.
    pub zone: Rect,
}

/// The preview of the master under the pointer: where the shape would be on the page and how big, in paper inches, and the figure it is drawn with (a box where there is none).
#[derive(Clone, Debug)]
struct Ghost {
    centre: P,
    size: (f64, f64),
    outline: Option<Arc<Figure>>,
}

/// What the engine's drop of a master of the flyout showed, for the drawing as it was: its ghost where it is page-sized, and `None` for any other master.
struct Asked {
    tile: usize,
    /// The drawing's generation and revision.
    drawing: (u64, u64),
    ghost: Option<Ghost>,
}

/// What a flyout offers: the masters, the figure each tile shows and the outline each preview is drawn with.
struct Offer {
    masters: Vec<MasterInfo>,
    arts: Vec<Art>,
    outlines: Vec<Option<Arc<Figure>>>,
}

/// A shape the pointer rests on, and since when.
#[derive(Clone, Copy, Debug)]
struct Hover {
    id: u32,
    since: Duration,
    /// The arrows are showing: the rest is over.
    shown: bool,
}

/// The flyout of one arrow.
struct Flyout {
    from: u32,
    side: Side,
    /// When the pointer came to the arrow (or the keyboard asked for the flyout).
    since: Duration,
    open: bool,
    /// When the pointer left both the arrow and the flyout, while it was away.
    left: Option<Duration>,
    /// Opened by the keyboard: it does not go with the pointer.
    keyboard: bool,
    masters: Vec<MasterInfo>,
    arts: Vec<Art>,
    /// The outline of each master, for the preview on the page (`None` for one that has none to read).
    outlines: Vec<Option<Arc<Figure>>>,
    rect: Rect,
    tiles: Vec<Rect>,
    /// The master that has the pointer or the keyboard.
    current: Option<usize>,
    ghost: Option<Ghost>,
    /// The masters the pointer or the keyboard has been on, and what the engine's drop of each showed: asked once for each tile and drawing, never for a frame.
    asked: Vec<Asked>,
}

impl DiacraftApp {
    /// Whether the View > Visual Aids > AutoConnect box shows ticked: the drawing's box, with the program-wide setting over it (off, nothing is on).
    pub(crate) fn autoconnect_box(&self) -> bool {
        self.ui.enable_autoconnect && self.session.document().is_none_or(diacraft_engine::view::autoconnect_on)
    }

    /// Whether AutoConnect works with what the window is doing: the box is on, the Pointer Tool is in use and no text box, Format Painter or other mode has the pointer.
    pub(crate) fn autoconnect_live(&self) -> bool {
        let edit = &self.ui.edit;
        self.autoconnect_box()
            && edit.tool == Tool::Pointer
            && edit.text.is_none()
            && edit.painter.is_none()
            && edit.ruler.is_none()
            && !self.is_modal_open()
    }

    /// A setting of AutoConnect changed: the arrows and the flyout that are up go.
    pub(crate) fn autoconnect_settings_changed(&mut self) {
        self.ui.edit.auto = AutoState::default();
    }

    /// What the window says of AutoConnect, for `ui.inspect`: the program-wide setting, the drawing's box, the shape whose arrows show and the flyout.
    pub(crate) fn autoconnect_state(&self) -> Value {
        let auto = &self.ui.edit.auto;
        json!({
            "program": self.ui.enable_autoconnect,
            "drawing": self.session.document().is_none_or(diacraft_engine::view::autoconnect_on),
            "arrows": auto.hover.filter(|h| h.shown).map(|h| h.id),
            "flyout": auto.flyout.as_ref().filter(|f| f.open).map(|f| json!({
                "from": f.from,
                "side": f.side.word(),
                "masters": f.masters.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(),
                "current": f.current,
            })),
        })
    }

    /// The masters the flyout offers: **the Quick Shapes of the stencil the Shapes window shows** that the strip may offer, the first [`MAX_FLYOUT`] of them (the first four of the stencil that is selected, changed by what is in its Quick Shapes),
    /// the stencil's first ones when it has none,
    /// and the next stencil's where it feeds the strip nothing ([`DiacraftApp::autoconnect_offer`], which `stencil.quick`'s `offer` agrees with); and the
    /// figure each is drawn with.
    fn flyout_masters(&mut self, ctx: &Context) -> Offer {
        let masters = self.autoconnect_offer();
        let arts = masters.iter().map(|m| self.art_of(ctx, m)).collect();
        let outlines = masters.iter().map(|m| self.outline_of(m)).collect();
        Offer { masters, arts, outlines }
    }

    /// The masters the flyout offers (`stencil.quick`'s `offer` agrees): those of the stencil on view ([`StencilInfo::offer`]), and where that stencil feeds the strip
    /// nothing (Arrow Shapes, the Cross-Functional Flowchart Shapes, a file of parts), **those of the first stencil of the Shapes window's list that feeds it**, the default the
    /// specification names ("the stencil that follows the Quick Shapes stencil"). Empty when no open stencil feeds it: the arrows still show, a click on one still joins or copies, and no
    /// flyout opens.
    pub fn autoconnect_offer(&mut self) -> Vec<MasterInfo> {
        let list = self.stencil_list();
        let at = self.current_stencil_index();
        let own: Vec<MasterInfo> = list.get(at).map(|s| s.offer().into_iter().take(MAX_FLYOUT).cloned().collect()).unwrap_or_default();
        if !own.is_empty() {
            return own;
        }
        list.iter()
            .filter(|s| !s.is_gathered())
            .map(StencilInfo::offer)
            .find(|offered| !offered.is_empty())
            .map(|offered| offered.into_iter().take(MAX_FLYOUT).cloned().collect())
            .unwrap_or_default()
    }

    /// The arrows of `item` on the screen: a little farther off its box while it is selected (its handles are on the box).
    fn arrows_for(&self, item: &Item, cx: &Cx) -> [Arrow; 4] {
        let gap = if self.ui.edit.selection.contains(&item.id) { ARROW_GAP_SELECTED } else { ARROW_GAP };
        arrows_of(screen_box(item, cx), gap)
    }

    /// The shape the pointer is on, for arrows: a shape (not a group or a connector) whose layers allow glue, under `at`; the shape that already has the arrows
    /// stays while the pointer is on its arrows or its flyout.
    fn auto_target(&self, cx: &Cx, at: Pos2, over_page: bool) -> Option<u32> {
        let scene = self.ui.edit.scene.as_ref().filter(|s| s.page == cx.page)?;
        let auto = &self.ui.edit.auto;
        if let Some(h) = &auto.hover
            && let Some(item) = scene.get(h.id).filter(|i| i.kind == Kind::Shape)
        {
            let arrows = self.arrows_for(item, cx);
            // A flyout that does not touch its arrow (one kept inside the drawing area may stand off it) and the room between them: the pointer crossing it keeps both.
            let open = auto.flyout.as_ref().filter(|f| f.open);
            let across = open.and_then(|f| arrows.iter().find(|a| a.side == f.side && !a.zone.intersects(f.rect)).map(|a| a.zone.union(f.rect)));
            if open.is_some_and(|f| f.rect.contains(at)) || across.is_some_and(|r| r.contains(at)) || arrows.iter().any(|a| a.zone.contains(at)) {
                return Some(h.id);
            }
        }
        if !over_page {
            return None;
        }
        // A shape whose layers allow no glue has no arrows: no connector is glued to it. Nor has a Raised Bed.
        scene
            .hit(cx.page_at(at), cx.reach(HIT_REACH))
            .filter(|i| i.kind == Kind::Shape && !scene.standing(i.id).no_glue && self.auto_takes(cx.page, i.id))
            .map(|item| item.id)
    }

    /// Whether AutoConnect takes shape `id` of `page`: not a Raised Bed, which no connector joins.
    pub(crate) fn auto_takes(&self, page: u32, id: u32) -> bool {
        !self.session.document().is_some_and(|doc| diacraft_engine::draw::garden::is_bed(doc, page, id))
    }

    /// Whether `at` is on the open flyout: a press there is the flyout's.
    pub(crate) fn auto_in_flyout(&self, at: Pos2) -> bool {
        self.ui.edit.auto.flyout.as_ref().is_some_and(|f| f.open && f.rect.contains(at))
    }

    /// The arrow showing under `at`, and the shape it is on.
    pub(crate) fn auto_arrow_at(&self, cx: &Cx, at: Pos2) -> Option<(u32, Side)> {
        let h = self.ui.edit.auto.hover.filter(|h| h.shown)?;
        let item = self.ui.edit.scene.as_ref().filter(|s| s.page == cx.page)?.get(h.id).filter(|i| i.kind == Kind::Shape)?;
        self.arrows_for(item, cx).into_iter().find(|a| a.hit.contains(at)).map(|a| (h.id, a.side))
    }

    /// The middle of the side of shape `id`'s box that `side` is, in paper inches: where a drag from its arrow begins.
    pub(in crate::edit) fn auto_anchor(&self, id: u32, side: Side) -> Option<P> {
        let item = self.ui.edit.scene.as_ref()?.get(id)?;
        let (xs, ys): (Vec<f64>, Vec<f64>) = item.corners.iter().copied().unzip();
        let (lo, hi) = (
            (xs.iter().copied().fold(f64::INFINITY, f64::min), ys.iter().copied().fold(f64::INFINITY, f64::min)),
            (xs.iter().copied().fold(f64::NEG_INFINITY, f64::max), ys.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        );
        let (cx, cy) = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
        Some(match side {
            Side::Right => (hi.0, cy),
            Side::Left => (lo.0, cy),
            Side::Up => (cx, hi.1),
            Side::Down => (cx, lo.1),
        })
    }

    /// Runs once a frame with the drawing area: works out which shape's arrows are up and which arrow's flyout, from where the pointer is and for how long, and lays the
    /// flyout's tiles out as widgets (so that they take the pointer and have names for assistive technology). `pointer` is the latest pointer place, `over` where it is when the
    /// drawing area has it.
    pub(crate) fn auto_update(&mut self, ui: &Ui, cx: &Cx, pointer: Option<Pos2>, over: Option<Pos2>) {
        let ctx = ui.ctx().clone();
        if !self.autoconnect_live() || self.ui.edit.gesture.is_some() {
            self.ui.edit.auto = AutoState::default();
            return;
        }
        let now = self.clock.now();
        self.auto_keyboard_flyout();
        let inside = pointer.filter(|p| cx.area.contains(*p));
        self.ui.edit.auto.pointer = inside;
        let dragging_tile = self.auto_dragging_tile();
        let (finger, target) = self.auto_target_shape(cx, inside, over, dragging_tile);
        let Some((hover_id, all)) = self.auto_hover_shape(ui, cx, target, finger, now) else { return };
        let (on_arrow, in_flyout) = self.auto_pointer_arrow(inside, &all);
        self.auto_flyout_follow(&ctx, hover_id, on_arrow, in_flyout, now);
        self.auto_open_flyout(&ctx, now);
        self.auto_register_flyout(ui, cx);
    }

    /// The shape whose arrows a finger keeps up: the one shape selected, if AutoConnect takes it.
    fn finger_arrow_shape(&self, page: u32) -> Option<u32> {
        if !self.ui.touch.in_use() {
            return None;
        }
        let item = self.single().filter(|item| item.kind == Kind::Shape)?;
        let scene = self.ui.edit.scene.as_ref().filter(|s| s.page == page)?;
        (!scene.standing(item.id).no_glue && self.auto_takes(page, item.id)).then_some(item.id)
    }

    /// The arrows that show, each with the shape and side it is for and the middle of what a press takes, on the screen.
    pub(in crate::edit) fn auto_arrow_hits(&self, cx: &Cx) -> Vec<((u32, Side), Pos2)> {
        let Some(h) = self.ui.edit.auto.hover.filter(|h| h.shown) else { return Vec::new() };
        let Some(item) = self.ui.edit.scene.as_ref().filter(|s| s.page == cx.page).and_then(|s| s.get(h.id)).filter(|i| i.kind == Kind::Shape) else {
            return Vec::new();
        };
        self.arrows_for(item, cx).into_iter().map(|a| ((h.id, a.side), a.hit.center())).collect()
    }

    /// Opens the strip of shapes of `side` of shape `from` for a finger that held the arrow: it stays until one of its shapes is tapped, or a tap goes elsewhere.
    pub(crate) fn auto_open_for_finger(&mut self, ctx: &Context, page: u32, (from, side): (u32, Side)) {
        self.auto_open_by_key(ctx, page, from, side);
        if let Some(flyout) = self.ui.edit.auto.flyout.as_mut() {
            // No master is the one a finger is on until it is on one.
            flyout.current = None;
        }
    }

    /// Lays the open flyout out beside the arrow of its own shape (the pointer may be on another by now, and the view may have moved since it opened).
    fn auto_layout_flyout(&mut self, cx: &Cx) {
        let Some((from, side, count)) = self.ui.edit.auto.flyout.as_ref().filter(|f| f.open).map(|f| (f.from, f.side, f.masters.len())) else {
            return;
        };
        let arrow = self
            .ui
            .edit
            .scene
            .as_ref()
            .and_then(|s| s.get(from))
            .map(|i| self.arrows_for(i, cx))
            .and_then(|all| all.into_iter().find(|a| a.side == side));
        let Some(arrow) = arrow else { return };
        let (rect, tiles) = flyout_layout(&arrow, count, cx.area);
        if let Some(f) = self.ui.edit.auto.flyout.as_mut() {
            (f.rect, f.tiles) = (rect, tiles);
        }
    }

    /// Lays the open flyout's tiles out as widgets: the pointer on one makes it the current master, a click on one drops it.
    fn auto_register_flyout(&mut self, ui: &Ui, cx: &Cx) {
        self.auto_layout_flyout(cx);
        let (from, side, rect, tiles, names) = {
            let Some(f) = self.ui.edit.auto.flyout.as_ref().filter(|f| f.open) else { return };
            (f.from, f.side, f.rect, f.tiles.clone(), f.masters.iter().map(|m| m.name.clone()).collect::<Vec<_>>())
        };
        self.note("autoconnect.flyout", rect, true);
        let mut hovered = None;
        let mut chosen = None;
        for (i, rect) in tiles.iter().enumerate() {
            self.note(format!("autoconnect.flyout.{i}"), *rect, true);
            // Drag as well as click: a tile that only senses clicks leaves the drag under it to the drawing area, which would start a rubber band from the press.
            let response = ui.interact(*rect, ui.scope_id().with(("autoconnect_tile", i)), Sense::click_and_drag());
            let name = names.get(i).map_or("", String::as_str);
            crate::window::widgets::name_button(&response, true, name);
            let response = response.screen_tip(name);
            if response.hovered() {
                hovered = Some(i);
            }
            if response.clicked() {
                chosen = Some(i);
            }
        }
        let current = {
            let Some(f) = self.ui.edit.auto.flyout.as_mut() else { return };
            match hovered {
                Some(i) => f.current = Some(i),
                None if !f.keyboard => f.current = None,
                None => {}
            }
            f.current
        };
        // Where the engine would put the shape of the master that has the pointer: its own function says, so that the preview is where the drop lands.
        let ghost = current.and_then(|i| self.auto_ghost(cx.page, from, side, i));
        if let Some(f) = self.ui.edit.auto.flyout.as_mut() {
            f.ghost = ghost;
        }
        if let Some(i) = chosen {
            self.auto_choose(cx.page, from, side, i);
        }
    }

    /// The preview of master `i` of the open flyout: where `connector.autoconnect` would put its shape, which the engine's `autoconnect_centre` says, or for a page-sized master the page
    /// ([`Self::page_sized_ghost`]).
    fn auto_ghost(&mut self, page: u32, from: u32, side: Side, i: usize) -> Option<Ghost> {
        let (master, outline) = {
            let f = self.ui.edit.auto.flyout.as_ref()?;
            (f.masters.get(i)?.clone(), f.outlines.get(i).cloned().flatten())
        };
        if let Some(ghost) = self.page_sized_ghost(page, i, &master) {
            return Some(ghost);
        }
        let doc = self.session.document()?;
        let per_inch = self.ui.edit.scene.as_ref().filter(|s| s.page == page)?.per_inch;
        let (w, h) = (master.width.max(0.0), master.height.max(0.0));
        let centre = diacraft_engine::draw::autoconnect_centre(doc, page, from, side.dir(), (w, h))?;
        let ghost = Ghost { centre: (centre.0 / per_inch, centre.1 / per_inch), size: (w / per_inch, h / per_inch), outline };
        (ghost.centre.0.is_finite() && ghost.centre.1.is_finite()).then_some(ghost)
    }

    /// The preview of master `i` of the open flyout where it is page-sized: the page's size on its middle, where the click makes it, with the master's figure at that size.
    /// `None` for any other master. The engine's drop on a copy of the drawing says which it is; it is asked once for each tile and drawing, and what it showed is
    /// kept with the flyout.
    fn page_sized_ghost(&mut self, page: u32, i: usize, master: &MasterInfo) -> Option<Ghost> {
        let drawing = (self.ui.generation, self.session.revision());
        let known = self.ui.edit.auto.flyout.as_ref()?.asked.iter().find(|a| a.tile == i && a.drawing == drawing);
        if let Some(known) = known {
            return known.ghost.clone();
        }
        let ghost = self.ask_page_sized_ghost(page, master);
        let f = self.ui.edit.auto.flyout.as_mut()?;
        f.asked.retain(|a| a.tile != i);
        f.asked.push(Asked { tile: i, drawing, ghost: ghost.clone() });
        ghost
    }

    /// What [`Self::page_sized_ghost`] keeps, asked of the engine.
    fn ask_page_sized_ghost(&self, page: u32, master: &MasterInfo) -> Option<Ghost> {
        let (width, height) = self.page_settings_now(page)?.size;
        let middle = (width / 2.0, height / 2.0);
        let preview = self.ask_of_master(master, |doc, made| drop_preview(doc, page, made, middle))?;
        if !preview.page_sized() {
            return None;
        }
        let outline = self.ask_of_master(master, |doc, made| {
            let (copy, id) = drop_copy(doc, page, made, middle, None)?;
            crate::stencils::figure_of_shape(&copy, page, id).map(Arc::new)
        });
        Some(Ghost { centre: middle, size: (preview.width(), preview.height()), outline })
    }

    /// Master `i` of the open flyout is chosen: it is dropped beside shape `from` on the arrow `side`, joined to it, in one `connector.autoconnect`, and the new shape is selected.
    fn auto_choose(&mut self, page: u32, from: u32, side: Side, i: usize) {
        let Some(master) = self.ui.edit.auto.flyout.as_ref().and_then(|f| f.masters.get(i)).cloned() else { return };
        self.ui.edit.auto.flyout = None;
        self.auto_make(page, from, side, Some(&master));
    }

    /// A master put on an arrow (a tile of the flyout, or one dragged from the Shapes window): `connector.autoconnect` with `master`; a click on the arrow itself is `existing`.
    fn auto_make(&mut self, page: u32, from: u32, side: Side, master: Option<&MasterInfo>) {
        let mut params = json!({"from": from, "direction": side.word(), "page": page});
        if let Some(map) = params.as_object_mut() {
            match master {
                Some(m) => {
                    map.insert("master".to_owned(), json!(m.id));
                    if let Some(stencil) = &m.stencil {
                        map.insert("stencil".to_owned(), json!(stencil));
                    }
                }
                None => {
                    map.insert("existing".to_owned(), json!(true));
                }
            }
        }
        self.auto_run(page, &params);
    }

    /// Runs one `connector.autoconnect`, and leaves the shape it made selected (a join leaves the connector). One with a master that waits for its stencil's file is followed when it is
    /// made.
    pub(in crate::edit) fn auto_run(&mut self, page: u32, params: &Value) {
        let Some(answer) = self.run_drop("connector.autoconnect", params, PersonDrop::Arrow { page }) else { return };
        self.finish_arrow_drop(page, params, &answer);
    }

    /// What the window does after a `connector.autoconnect` on `page` with `params` answered `answer`.
    pub(crate) fn finish_arrow_drop(&mut self, page: u32, params: &Value, answer: &Value) {
        let number = |key: &str| answer.get(key).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        let (Some(shape), Some(connector)) = (number("id"), number("connector")) else { return };
        let created = answer.get("created").and_then(Value::as_bool).unwrap_or(true);
        self.keep_preview(page, &[shape, connector]);
        self.select(&[if created { shape } else { connector }]);
        // A master that was dropped on an arrow is a drop a person made; a join or a copy of a shape drops none.
        if created && params.get("master").is_some() {
            self.after_user_drop(page, &[shape]);
        }
    }

    /// A master from the Shapes window let go over a shape's arrow: it is placed and joined, as a tile of the flyout is. → whether it was let go on an arrow.
    pub(crate) fn auto_drop_master(&mut self, ctx: &Context, master: &MasterInfo) -> bool {
        // A part of a structure is no shape to join: it is dropped as a drop of it is, so a Swimlane let go on an arrow of a lane's shape is inserted in the list.
        if master.part {
            return false;
        }
        let Some(page) = self.current_page() else { return false };
        let (Some(cx), Some(at)) = (self.cx_of(page), ctx.input(|i| i.pointer.latest_pos())) else { return false };
        let Some((from, side)) = self.auto_arrow_at(&cx, at) else { return false };
        self.auto_make(page, from, side, Some(master));
        true
    }

    /// The keys of AutoConnect, for the one shape selected: Alt with an arrow key is a click on that arrow, Alt+Shift with one opens its flyout, and while a flyout is open by
    /// the keyboard the arrow keys move between its masters and Enter drops the one that has the keyboard. → whether a key was taken.
    pub(crate) fn auto_keys(&mut self, ctx: &Context, page: u32) -> bool {
        if !self.autoconnect_live() {
            return false;
        }
        if let Some(f) = self.ui.edit.auto.flyout.as_mut().filter(|f| f.open && f.keyboard) {
            let count = f.masters.len();
            for key in [Key::ArrowRight, Key::ArrowLeft, Key::ArrowUp, Key::ArrowDown] {
                if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                    f.current = Some(tile_after(f.current.unwrap_or(0), count, key));
                    return true;
                }
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                let (from, side, current) = (f.from, f.side, f.current.unwrap_or(0));
                self.auto_choose(page, from, side, current);
                return true;
            }
            return false;
        }
        let Some(mut from) = self.single().filter(|item| item.kind == Kind::Shape && self.auto_takes(page, item.id)).map(|item| item.id) else {
            return false;
        };
        let mut took = false;
        for (key, shift) in crate::edit::keyboard::keys::alt_arrow_presses(ctx) {
            let Some(side) = Side::of_key(key) else { continue };
            took = true;
            if shift {
                self.auto_open_by_key(ctx, page, from, side);
            } else {
                self.auto_make(page, from, side, None);
                let Some(next) = self.single().filter(|i| i.kind == Kind::Shape && self.auto_takes(page, i.id)).map(|i| i.id) else { break };
                from = next;
            }
        }
        took
    }

    /// Opens the flyout of `side` of shape `from` for the keyboard: the first master has it.
    fn auto_open_by_key(&mut self, ctx: &Context, page: u32, from: u32, side: Side) {
        let Some(cx) = self.cx_of(page) else { return };
        let Some(all) = self.ui.edit.scene.as_ref().and_then(|s| s.get(from)).map(|i| self.arrows_for(i, &cx)) else { return };
        let Offer { masters, arts, outlines } = self.flyout_masters(ctx);
        if masters.is_empty() {
            return;
        }
        let Some(arrow) = all.into_iter().find(|a| a.side == side) else { return };
        let (rect, tiles) = flyout_layout(&arrow, masters.len(), cx.area);
        let now = self.clock.now();
        self.ui.edit.auto.flyout = Some(Flyout {
            from,
            side,
            since: now,
            open: true,
            left: None,
            keyboard: true,
            masters,
            arts,
            outlines,
            rect,
            tiles,
            current: Some(0),
            ghost: None,
            asked: Vec::new(),
        });
        ctx.request_repaint();
    }

    /// The pointer cursor over an arrow: the hand.
    pub(crate) fn auto_cursor(&self, cx: &Cx, at: Pos2) -> Option<egui::CursorIcon> {
        self.auto_arrow_at(cx, at).map(|_| egui::CursorIcon::PointingHand)
    }

    /// Paints the arrows, the flyout and the preview of the master under the pointer, over the page (the colours are the theme's).
    pub(crate) fn paint_auto(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let auto = &self.ui.edit.auto;
        let Some(scene) = self.ui.edit.scene.as_ref().filter(|s| s.page == cx.page) else { return };
        let flyout = auto.flyout.as_ref().filter(|f| f.open);
        if let Some(h) = auto.hover.filter(|h| h.shown)
            && let Some(item) = scene.get(h.id)
        {
            for a in self.arrows_for(item, cx) {
                let hot = auto.pointer.is_some_and(|p| a.hit.contains(p)) || flyout.is_some_and(|f| f.from == h.id && f.side == a.side);
                let fill = if hot { t.auto_arrow_hot } else { t.auto_arrow };
                painter.add(Shape::convex_polygon(a.tri.to_vec(), fill, Stroke::new(1.0, t.handle_fill)));
            }
        }
        let Some(f) = flyout else { return };
        // The preview of the master under the pointer: a faint shape where it would be, and the connector that would join it.
        if let (Some(g), Some(item)) = (f.ghost.as_ref().filter(|_| f.current.is_some()), scene.get(f.from)) {
            let size = vec2((g.size.0 * cx.view.scale()) as f32, (g.size.1 * cx.view.scale()) as f32);
            let rect = Rect::from_center_size(cx.screen_at(g.centre), size);
            if rect.min.x.is_finite() && rect.max.x.is_finite() && rect.min.y.is_finite() && rect.max.y.is_finite() {
                paint_ghost(painter, t, rect, g.outline.as_ref());
                let near = self.arrows_for(item, cx).into_iter().find(|a| a.side == f.side).map(|a| a.tri[2]);
                if let Some(from) = near {
                    painter.line_segment([from, rect.clamp(from)], Stroke::new(1.0, t.edit_line));
                }
            }
        }
        // The flyout: a card with a tile for each master.
        painter.rect(f.rect, CornerRadius::same(6), t.panel_fill, Stroke::new(1.0, t.separator), StrokeKind::Inside);
        for (i, (rect, art)) in f.tiles.iter().zip(&f.arts).enumerate() {
            let current = f.current == Some(i);
            painter.rect_filled(*rect, CornerRadius::same(4), if current { t.hover } else { t.panel_header_fill });
            // The tile that has the pointer or the keyboard is ringed in the accent (a gray ring would hardly show on the dark card).
            if current {
                painter.rect_stroke(*rect, CornerRadius::same(4), Stroke::new(1.5, t.accent), StrokeKind::Inside);
            }
            crate::stencils::shapes_window::paint_art(painter, rect.shrink(5.0), art, t, true);
        }
    }
}

/// The four arrows of a shape whose box is `b` on the screen, `gap` off its sides.
pub(crate) fn arrows_of(b: Rect, gap: f32) -> [Arrow; 4] {
    let c = b.center();
    let half = ARROW_BASE / 2.0;
    let make = |side: Side| {
        // `out` points away from the shape, `across` along its side.
        let (out, across) = match side {
            Side::Right => (vec2(1.0, 0.0), vec2(0.0, 1.0)),
            Side::Left => (vec2(-1.0, 0.0), vec2(0.0, 1.0)),
            Side::Up => (vec2(0.0, -1.0), vec2(1.0, 0.0)),
            Side::Down => (vec2(0.0, 1.0), vec2(1.0, 0.0)),
        };
        let edge = match side {
            Side::Right => pos2(b.right(), c.y),
            Side::Left => pos2(b.left(), c.y),
            Side::Up => pos2(c.x, b.top()),
            Side::Down => pos2(c.x, b.bottom()),
        };
        let base = edge + out * gap;
        let tip = base + out * ARROW_LEN;
        let tri = [base - across * half, base + across * half, tip];
        let hit = Rect::from_two_pos(base - out * 1.0 - across * (half + ARROW_SLACK), tip + out * ARROW_SLACK + across * (half + ARROW_SLACK));
        // The zone reaches from the box's edge past the triangle, so that the pointer going from the shape to the arrow finds no gap.
        let zone = Rect::from_two_pos(edge + out * 1.0 - across * (half + ARROW_SLACK), tip + out * ARROW_SLACK + across * (half + ARROW_SLACK));
        Arrow { side, tri, hit, zone }
    };
    [make(Side::Right), make(Side::Left), make(Side::Up), make(Side::Down)]
}

/// The box of an item on the screen: the box that holds its corners.
fn screen_box(item: &Item, cx: &Cx) -> Rect {
    let mut b = Rect::NOTHING;
    for corner in item.corners {
        b.extend_with(cx.screen_at(corner));
    }
    b
}

/// Where the flyout of `count` tiles stands beside `arrow`, kept inside `area`: its rectangle and each tile's. **It is a strip across the arrow's direction** (a column beside a
/// left or right arrow, a row beyond an up or down one), so that the preview of the shape, which stands in the arrow's direction, is not under it.
fn flyout_layout(arrow: &Arrow, count: usize, area: Rect) -> (Rect, Vec<Rect>) {
    let n = count.max(1) as f32;
    let along = n * TILE + (n - 1.0) * TILE_GAP + 2.0 * FLYOUT_PAD;
    let across = TILE + 2.0 * FLYOUT_PAD;
    let column = matches!(arrow.side, Side::Right | Side::Left);
    let size = if column { vec2(across, along) } else { vec2(along, across) };
    let c = arrow.hit.center();
    let min = match arrow.side {
        Side::Right => pos2(arrow.hit.right() - FLYOUT_OVERLAP, c.y - size.y / 2.0),
        Side::Left => pos2(arrow.hit.left() + FLYOUT_OVERLAP - size.x, c.y - size.y / 2.0),
        Side::Up => pos2(c.x - size.x / 2.0, arrow.hit.top() + FLYOUT_OVERLAP - size.y),
        Side::Down => pos2(c.x - size.x / 2.0, arrow.hit.bottom() - FLYOUT_OVERLAP),
    };
    let room = area.shrink(EDGE);
    let at = pos2(min.x.min(room.right() - size.x).max(room.left()), min.y.min(room.bottom() - size.y).max(room.top()));
    let rect = Rect::from_min_size(at, size);
    let tiles = (0..count)
        .map(|i| {
            let step = i as f32 * (TILE + TILE_GAP);
            let offset = if column { vec2(FLYOUT_PAD, FLYOUT_PAD + step) } else { vec2(FLYOUT_PAD + step, FLYOUT_PAD) };
            Rect::from_min_size(at + offset, vec2(TILE, TILE))
        })
        .collect();
    (rect, tiles)
}

/// Where the keyboard goes from tile `i` of `count` in a strip, one press of an arrow key: **right and down go on, left and up go back**, and the ends stay.
pub(crate) fn tile_after(i: usize, count: usize, key: Key) -> usize {
    let target = match key {
        Key::ArrowRight | Key::ArrowDown => i.saturating_add(1),
        Key::ArrowLeft | Key::ArrowUp => i.saturating_sub(1),
        _ => i,
    };
    if target < count { target } else { i }
}

/// The preview of a master on the page: the shape's own outline fitted to `rect` where it has one, else the box, faintly filled.
fn paint_ghost(painter: &Painter, t: &Tokens, rect: Rect, outline: Option<&Arc<Figure>>) {
    let line = Stroke::new(1.5, t.edit_line);
    let Some(figure) = outline.filter(|f| f.aspect.0 > 0.0 && f.aspect.1 > 0.0) else {
        painter.rect_filled(rect, CornerRadius::same(2), t.edit_fill);
        painter.rect_stroke(rect, CornerRadius::same(2), line, StrokeKind::Inside);
        return;
    };
    let (aw, ah) = figure.aspect;
    let at = |p: &P| pos2(rect.left() + (p.0 / aw) as f32 * rect.width(), rect.bottom() - (p.1 / ah) as f32 * rect.height());
    for (points, _) in &figure.areas {
        let path: Vec<Pos2> = points.iter().map(at).collect();
        if path.len() >= 3 {
            painter.add(Shape::convex_polygon(path.clone(), t.edit_fill, Stroke::NONE));
            painter.add(Shape::closed_line(path, line));
        }
    }
    for open in &figure.lines {
        painter.add(Shape::line(open.iter().map(at).collect(), line));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/connectors/autoconnect/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/connectors/autoconnect/seams.rs"]
mod seams;
