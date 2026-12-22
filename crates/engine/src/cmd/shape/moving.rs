//! The phases of `shape.move`: its press and snap, the edit inside the undo step and the answer's locks.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::{Held, add_notes, hold, moving_ids, note_left, note_move_locks, split_landed};
use crate::Session;
use crate::cmd::snap_params::{self, Ask};
use crate::draw;
use crate::error::{Result, bad};
use crate::snap::{Axis, Nudge, OwnFrame, Rect, SnapPage, Snapped, Subject, Use};

const ID: &str = "shape.move";

/// What the move knows before its edit: the page, the shapes, the distance and the snapped page.
pub(super) struct MoveEdit<'a> {
    pub(super) page: u32,
    pub(super) ids: &'a [u32],
    pub(super) delta: (f64, f64),
    pub(super) into_group: Option<u32>,
    pub(super) snapped: Option<Snapped>,
    pub(super) above: u32,
    pub(super) read_lists: bool,
}

/// What the edit of a move made.
pub(super) struct MoveDone {
    pub(super) out: Value,
    pub(super) held: Option<Held>,
    pub(super) split: Option<(u32, u32)>,
    pub(super) was: Option<Vec<Vec<u32>>>,
    pub(super) changed: bool,
}

/// One press of an arrow key for `move_command`: its axis, its way and its tick.
pub(super) fn nudge_of(s: &Session, ask: Option<Ask>, read: Option<&SnapPage>, (dx, dy): (f64, f64), cmd: &str) -> Result<Option<Nudge>> {
    let (Some(tick), Some(_)) = (ask.and_then(|a| a.nudge), s.document()) else { return Ok(None) };
    let (axis, forward) = match (dx != 0.0, dy != 0.0) {
        (true, false) => (Axis::X, dx > 0.0),
        (false, true) => (Axis::Y, dy > 0.0),
        _ => return Err(bad(cmd, "`snap.nudge` takes one direction: one of `dx` and `dy` is 0, and the other's sign is the way")),
    };
    let zoom = ask.map_or(crate::snap::DEFAULT_ZOOM, |a| a.zoom);
    let tick = tick.unwrap_or_else(|| snap_params::ruler_tick(read, axis, zoom, ask.and_then(|a| a.scaling)));
    Ok(Some(Nudge { axis, forward, tick }))
}

/// The box of the shapes `ids` where the move would put it, snapped to the page's targets.
pub(super) fn snapped_move(
    doc: &Document,
    read: Option<&SnapPage>,
    page: u32,
    ids: &[u32],
    (dx, dy): (f64, f64),
    ask: Ask,
    nudge: bool,
) -> Option<Snapped> {
    // The box the shapes align by: round the paths of a turned shape, as the window's preview gets it.
    snap_params::bounds_of(doc, page, ids).map(|b| {
        let (sx, sy) = if nudge { (0.0, 0.0) } else { (dx, dy) };
        let r = b.rect;
        let moved = Rect { x0: r.x0 + sx, y0: r.y0 + sy, x1: r.x1 + sx, y1: r.y1 + sy };
        let own = snap_params::own_points(doc, page, ids, (sx, sy));
        // One turned shape lines up by its own sides as well as by the box round its paths: its frame moves with the box.
        let frame = snap_params::frame_of_shapes(doc, page, ids).map(|f| OwnFrame { centre: (f.centre.0 + sx, f.centre.1 + sy), ..f });
        let mut snapped = snap_params::run_with(doc, read, Subject::Box(moved), Use::Place, ids, &own, Ask { frame, ..ask });
        // The shapes that kept the box round their corners are counted in the result. What their boxes cost is `b.cost`, paid by the budget of that function.
        snapped.corner_boxes = b.by_corners;
        snapped
    })
}

/// The work a move does inside its edit, from the lists the shapes are in to the answer of the step.
pub(super) fn move_in_doc(doc: &mut Document, edit: MoveEdit<'_>) -> Result<MoveDone> {
    let MoveEdit { page, ids, delta: (dx, dy), into_group, snapped, above, read_lists } = edit;
    // The lists the shapes are in before they move (a read that fails leaves the command's own name).
    let was = read_lists.then(|| draw::container::classifier_lists_held(doc, page, ids).ok()).flatten();
    // A member or a callout whose move a GUARD refuses is left where it is, and said.
    // A shape named goes no further than its move locks let it, and is listed with words that say why.
    let draw::ShapesMoved { moved, left, locked } = draw::move_shapes_leaving(doc, page, ids, dx, dy).map_err(|p| p.into_engine(ID))?;
    let mut passed = Vec::new();
    let mut split = None;
    let mut split_notes = Vec::new();
    let mut joined = draw::group_drop::Joined::default();
    // A shape its locks left where it was has not arrived anywhere: it joins nothing and is hung on nothing, as a move of it alone changes nothing. It is
    // still one of the shapes the move names, for what they are to each other.
    let went = moving_ids(ids, &locked);
    let stayed: std::collections::HashSet<u32> = locked.iter().filter(|h| h.stayed).map(|h| h.id).collect();
    if moved > 0 {
        // A duct moved with its point onto another duct's joins it.
        crate::stencil::hooks::ducts_arrive(doc, page, &went).map_err(|p| p.into_engine(ID))?;
        draw::fit_page(doc, page, ids).map_err(|p| p.into_engine(ID))?;
        // The shapes let go over a group that accepts drops join it, as Add to Group adds them, and a container leaves them to the group.
        joined = super::group_drop::join_dropped(doc, page, into_group, &went).map_err(|p| p.into_engine(ID))?;
        let still: std::collections::HashSet<u32> = stayed.iter().copied().chain(joined.ids.iter().copied()).collect();
        // A shape moved into or out of a container joins or leaves it, and the containers are fitted; a container on a locked layer is
        // passed over, and noted.
        passed = draw::container::arrive_but(doc, page, ids, &still).map_err(|p| p.into_engine(ID))?.locked;
        // A door, a window, an opening or a wall fixture moved onto a wall sits in it, and one moved off its wall lets go.
        draw::floorplan::arrive(doc, page, &went).map_err(|p| p.into_engine(ID))?;
    }
    // The shapes whose own edge the snap put on a guide are held to it; the move broke any hold it did not renew. A shape its locks left
    // where it was did not land on a guide, and is not held to one.
    let mut held = snapped.map(|sn| hold(doc, page, &went, sn)).transpose().map_err(|p| p.into_engine(ID))?;
    // One shape moved onto a connector splits it, in this same edit, where the hooks above left it; a move of several shapes splits nothing.
    if let ([id], true) = (ids, moved > 0 && joined.ids.is_empty()) {
        split = split_landed(doc, page, *id, above, &mut split_notes);
    }
    let changed = moved > 0 || held.as_ref().is_some_and(Held::wrote);
    // The move locks held it all and nothing changed: the move fails.
    crate::cmd::protect::held_whole(ID, changed, &locked)?;
    if let Some(h) = held.as_mut() {
        h.changed = changed;
    }
    let mut out = json!({ "page": page, "moved": moved });
    crate::cmd::container::note_locked(doc, page, &passed, &mut out).map_err(|p| p.into_engine(ID))?;
    note_left(&left, &mut out);
    note_move_locks(&locked, &mut out);
    add_notes(&mut out, split_notes);
    super::group_drop::note_joined(&mut out, &joined);
    Ok(MoveDone { out, held, split, was, changed })
}
