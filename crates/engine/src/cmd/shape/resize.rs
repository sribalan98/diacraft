//! The resize command: the frame of one shape, or the joint box of several shapes resized as one.

use serde_json::{Value, json};

use super::super::params::{page_scale, required_ids, required_number, target_page};
use super::super::snap_params::{self, Ask};
use super::{Held, add_snap, edit_page, hold};
use crate::Session;
use crate::cmd::required_u32;
use crate::draw;
use crate::error::{Result, bad};
use crate::snap::Axis;
use crate::undo_label;

/// Sets the frame of a shape → `{page, id}`, or with `ids` makes the joint box of several shapes a new box → `{page, resized, locked?}`.
pub(super) fn resize(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.resize";
    let named = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    match (named("id"), named("ids")) {
        (true, true) => Err(bad(ID, "give `id` (one shape, by its own frame) or `ids` (shapes resized as one, by their joint box), not both")),
        (false, true) => resize_set(s, p),
        _ => resize_one(s, p),
    }
}

/// Makes the joint box of the shapes `ids` the box `x`, `y`, `width`, `height` (paper inches on the page) → `{page, resized, locked?, says?}`: how many shapes changed, and the
/// shapes their locks left alone, with the words that say why. A resize to the box the shapes have is no undo step; one the locks leave
/// with nothing to change fails in those words.
pub(super) fn resize_set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.resize";
    let ids = required_ids(p, "ids", ID)?;
    let (x, y) = (required_number(p, "x", ID)?, required_number(p, "y", ID)?);
    let (width, height) = (required_number(p, "width", ID)?, required_number(p, "height", ID)?);
    if width <= 0.0 || height <= 0.0 {
        return Err(bad(ID, "`width` and `height` must be more than 0"));
    }
    let page = target_page(s, p, &ids, ID)?;
    let ask = snap_params::parse(p, ID, snap_params::Words::RESIZE)?;
    if ask.is_some() && ids.len() > snap_params::MAX_SNAPPED_SHAPES {
        return Err(bad(ID, format!("`snap` takes at most {} shapes", snap_params::MAX_SNAPPED_SHAPES)));
    }
    // The snap: the edges of the joint box the resize moves, against the page's targets, the shapes that are resized never one.
    let snapped = match (ask, s.document()) {
        (Some(ask), Some(doc)) if width > 0.0 && height > 0.0 => {
            let read = snap_params::read_for(s, page);
            crate::snap::snap_resize_set(doc, page, read.as_deref(), &ids, (x, y, width, height), ask.zoom, ask.extras())
        }
        _ => None,
    };
    let (x, y, width, height) = snapped.as_ref().map_or((x, y, width, height), |(_, sized)| *sized);
    if snapped.as_ref().is_some_and(|(sn, _)| sn.landed.is_some()) {
        let limit = draw::MAX_COORD / page_scale(s, page);
        if ![x, y, x + width, y + height, width, height].iter().all(|v| v.abs() <= limit) {
            return Err(bad(
                ID,
                format!(
                    "`snap.keep` keeps the proportions of the shapes' joint box, and for these shapes they come to a box of {width} by {height} inches, past the {limit} the page allows: leave `keep` out"
                ),
            ));
        }
    }
    let k = page_scale(s, page);
    let (mut out, held) = s.edit_if(undo_label::RESIZE_SHAPES, |doc| {
        let scaled = draw::resize_shapes(doc, page, &ids, (x * k, y * k, width * k, height * k)).map_err(|p| p.into_engine(ID))?;
        let changed = scaled.resized > 0;
        let mut passed = Vec::new();
        if changed {
            draw::fit_page(doc, page, &ids).map_err(|p| p.into_engine(ID))?;
            // The containers that hold the shapes are fitted, and the shapes on the edges of a container that was resized go to them; a container on a locked
            // layer is passed over, and noted.
            passed = draw::container::changed(doc, page, &ids).map_err(|p| p.into_engine(ID))?.locked;
        }
        // The shapes whose own edge the snap put on a guide are held to it, as a move holds them.
        let mut held = snapped.map(|(sn, _)| hold(doc, page, &ids, sn)).transpose().map_err(|p| p.into_engine(ID))?;
        let changed = changed || held.as_ref().is_some_and(Held::wrote);
        super::protect::refused_whole(ID, changed, &scaled.passed, "sized")?;
        if let Some(h) = held.as_mut() {
            h.changed = changed;
        }
        let mut out = json!({ "page": page, "resized": scaled.resized });
        super::protect::note(&scaled.passed, "sized", &mut out);
        super::super::container::note_locked(doc, page, &passed, &mut out).map_err(|p| p.into_engine(ID))?;
        Ok(((out, held), changed))
    })?;
    add_snap(&mut out, held.as_ref());
    Ok(out)
}

/// Sets the frame of one shape → `{page, id}`.
pub(super) fn resize_one(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.resize";
    let id = required_u32(p, "id", ID)?;
    let (x, y) = (required_number(p, "x", ID)?, required_number(p, "y", ID)?);
    let (width, height) = (required_number(p, "width", ID)?, required_number(p, "height", ID)?);
    let page = target_page(s, p, &[id], ID)?;
    // The snap: the edges the resize moves, against the page's targets. A shape that is turned or flipped is snapped along its own axes; one whose corners on the page are
    // no rectangle is not snapped.
    let ask = snap_params::parse(p, ID, snap_params::Words::RESIZE)?;
    let (snapped, kept) = match (ask, s.document()) {
        (Some(ask), Some(doc))
            if width > 0.0 && height > 0.0 && (snap_params::is_square(doc, page, id) || snap_params::snaps_in_its_own_axes(doc, page, id)) =>
        {
            // The page as the session kept it (the window's reader made its index of the shapes and its targets there), else read by the snap, as before.
            let read = snap_params::read_for(s, page);
            (snap_resize(doc, read.as_deref(), page, id, (x, y, width, height), ask), crate::snap::hold::holds_of(doc, page, id))
        }
        _ => (None, Vec::new()),
    };
    let (x, y, width, height) = snapped.as_ref().map_or((x, y, width, height), |(_, sized)| *sized);
    // The proportions of a shape that is very thin or very flat are a ratio of millions, and the box they ask for is past the page's reach (a shape 1e-12 inch wide was
    // refused for a `y` it never was given): the refusal says what asked for it, when the snap gave a box that keeps them (`landed`).
    if snapped.as_ref().is_some_and(|(sn, _)| sn.landed.is_some() || (sn.frame.is_some() && ask.is_some_and(|a| a.keep))) {
        let limit = draw::MAX_COORD / page_scale(s, page);
        if ![x, y, x + width, y + height, width, height].iter().all(|v| v.abs() <= limit) {
            return Err(bad(
                ID,
                format!(
                    "`snap.keep` keeps the shape's own proportions, and for this shape they come to a box of {width} by {height} inches, past the {limit} the page allows: leave `keep` out"
                ),
            ));
        }
    }
    let (mut out, held) = edit_page(s, ID, undo_label::RESIZE_SHAPE, page, |doc, k| {
        // The size locks: a kept axis, the proportions, or a refusal in words.
        let held = draw::resize_shape(doc, page, id, x * k, y * k, width * k, height * k)?;
        draw::fit_page(doc, page, &[id])?;
        // A container on a locked layer that holds it is passed over, and noted.
        let passed = draw::container::changed(doc, page, &[id])?.locked;
        // Held to the guides the moved edges were pulled to, and on an axis none pulled, to those it was held to where the part of its box held is still on
        // the guide after the resize (`hold_shapes` holds a shape only where its edge or middle is on the line, so an edge the resize does not
        // move stays held, and one it moves off is not).
        let mut snapped = snapped.map(|(sn, _)| sn);
        let mut holds: Vec<crate::snap::Hold> = snapped.as_ref().map(|sn| sn.holds.clone()).unwrap_or_default();
        let pulled: Vec<Axis> = holds.iter().map(|h| h.axis).collect();
        holds.extend(kept.into_iter().filter(|h| !pulled.contains(&h.axis)));
        let holding = crate::snap::hold::hold_shapes(doc, page, &[id], &holds)?;
        if let Some(sn) = snapped.as_mut() {
            sn.holds = holds;
        }
        let mut out = json!({ "page": page, "id": id });
        super::super::container::note_locked(doc, page, &passed, &mut out)?;
        super::protect::note(held.as_slice(), "sized as asked", &mut out);
        Ok((out, snapped.map(|snapped| Held { snapped, holding, changed: true })))
    })?;
    add_snap(&mut out, held.as_ref());
    Ok(out)
}

/// The snap of a resize: the box `(x, y, width, height)` paper inches, against the page's targets, by the edges that differ from the shape's box now
/// (`snap::snap_resize`, which a window's preview calls too). → the snap, and the box it comes to; `None` when no edge moves.
fn snap_resize(
    doc: &diacraft_doc::Document,
    read: Option<&crate::snap::SnapPage>,
    page: u32,
    id: u32,
    sized: (f64, f64, f64, f64),
    ask: Ask,
) -> Option<(crate::snap::Snapped, (f64, f64, f64, f64))> {
    crate::snap::snap_resize_ext(doc, page, read, id, sized, ask.zoom, ask.extras())
}
