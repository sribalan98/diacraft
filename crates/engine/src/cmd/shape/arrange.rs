//! Arrange: rotate, flip, drawing order and align, and Array Shapes and Move Shapes. The rules are in `draw/place/arrange.rs`, `draw/place/array.rs` and `docs/commands/shapes.md`, "Moving, sizing, turning and ordering".
//!
//! Angles are degrees, counterclockwise, as the Size & Position window shows them; the cells hold radians and the command turns them at its edge.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_bool, optional_number, optional_whole, page_scale, required_ids, required_number, target_page, units_per_inch};
use crate::cmd::snap_params;
use crate::cmd::{CommandSpec, has_document, required_text};
use crate::draw::{self, Align, ArrayGrid, Between, FlipAxis, Stack, Turn};
use crate::error::{Result, bad};
use crate::undo_label;

/// The most degrees a turn may be given as: past any angle a person types, short of an arithmetic that has lost its digits.
const MAX_DEGREES: f64 = 1.0e6;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    let mut specs = vec![
        cmd!(
            "shape.rotate",
            "Rotate Shapes",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to turn; angle: number, optional, degrees counterclockwise, the angle each shape is turned to \
             about its own pin (give angle or by, not both); by: number, optional, degrees counterclockwise added to the angle. One shape turns about \
             its pin, and several turn as one about the middle of their joint box; about: {x, y}, optional, with by. It is the point of the page in \
             inches that each shape's pin turns about, instead of the pin or the middle of the joint box. A set (a selection, or a group's box) then \
             turns about the point the caller names. A shape with LockRotate set is left alone and listed in the result's locked, and the turn is \
             refused when every shape named is locked; snap: {zoom, radius, view}, optional, with angle and one shape. The angle is the pointer's, and \
             radius is how far the pointer is from the pin in inches (it is needed). The angle comes to the angle of another shape within a pull of 6 \
             points at the pointer. Else it comes to the step of the rotation handle for radius times zoom points (15, 5, 1 and 0.1 degrees, finer the \
             farther out). The result's snap.angle is where it came to, and view [x0, y0, x1, y1] is the visible part of the page in inches, which a \
             turn has no use for; page: whole number, optional. The id of the page (default: the first page holding all the shapes)",
            has_document,
            rotate
        ),
        cmd!(
            "shape.flip",
            "Flip Shapes",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to flip; axis: text, horizontal (left to right) or vertical (top to bottom): the picture is mirrored, \
             several shapes as one about the middle of their joint box. A shape with LockRotate is not flipped (its box still counts in the joint box) and is listed in the answer's locked, \
             with says, the words of why. A flip of only such shapes is refused in words; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            flip
        ),
        cmd!(
            "shape.order",
            "Change Drawing Order",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to move in the drawing order; \
             to: text. It is front or back (the end of the shape's band, as Bring to Front and Send to Back), or forward or backward (one place); \
             page: whole number, optional. The id of the page (default: the first page holding all the shapes)",
            has_document,
            order
        ),
        cmd!(
            "shape.align",
            "Align Shapes",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to align. The first one named stays and the others move to it. When the move locks hold all that is left to move, it fails in the words that say why; \
             how: text, left, center, right, top, middle or bottom; \
             page: whole number, optional. The id of the page (default: the first page holding all the shapes)",
            has_document,
            align
        ),
    ];
    specs.extend(array_and_move_specs());
    specs
}

/// Array Shapes and Move Shapes.
fn array_and_move_specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.array",
            "Array Shapes",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to repeat in a grid, each with everything inside it, the first one named being the \
             primary shape; rows: whole number, 1 or more. It is how many rows the array holds, the shapes named being in the first; \
             row_spacing: number, inches, from row to row. Above 0 is up and below 0 down (the size of the number is the distance); \
             columns: whole number, 1 or more, how many columns (rows and columns are not both 1); column_spacing: number, inches, from \
             column to column. Above 0 is right and below 0 left; between: text, centers or edges, what a spacing measures. It is from \
             one centre to the next, or from an edge to the nearest edge of the next (the upright box of everything named is then added \
             to the spacing); match_rotation: true or false. With true, rows run along the primary shape's own x axis and columns along \
             its y axis, the box measured in those axes (the copies keep their angle either way); page: whole number, optional. The id \
             of the page (default: the first page holding all the shapes). The shapes named stay, a copy of them all is made at every \
             other place as shape.duplicate makes one, and the answer's ids are the copies, and selected names the copies alone",
            has_document,
            array
        ),
        cmd!(
            "shape.move_by",
            "Move Shapes",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to move; \
             dx: number, optional, inches to the right (give dx and dy, or distance and angle); \
             dy: number, optional, inches up, see dx; \
             distance: number, optional. Inches along angle (a negative one goes the other way), see dx; \
             angle: number, optional, degrees counterclockwise from the right, see dx; \
             duplicate: true or false, optional (default false). True moves a copy of the shapes as shape.duplicate makes it and leaves the originals; \
             page: whole number, optional. The id of the page (default: the first page holding all the shapes). \
             Without duplicate it moves as shape.move does, with its locks, glued connectors and containers, and a move of nothing is no undo step",
            has_document,
            move_by
        ),
    ]
}

/// The degrees `p` gives for `key`, if it gives them: a number within [`MAX_DEGREES`].
pub(in crate::cmd) fn degrees(p: &Value, key: &str, cmd: &str) -> Result<Option<f64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() && n.abs() <= MAX_DEGREES => Ok(Some(n)),
            _ => Err(bad(cmd, format!("`{key}` must be a number of degrees, at most {MAX_DEGREES} either way"))),
        },
    }
}

/// The point `about` names in `p`, in inches: `{x, y}`, finite numbers. `None` when it is left out.
fn about_of(p: &Value, cmd: &str) -> Result<Option<(f64, f64)>> {
    match p.get("about") {
        None | Some(Value::Null) => Ok(None),
        Some(about @ Value::Object(map)) => {
            if let Some(unknown) = map.keys().find(|name| !matches!(name.as_str(), "x" | "y")) {
                return Err(bad(cmd, format!("`about` has an unknown key `{}`; it takes x and y", crate::error::shown(unknown))));
            }
            Ok(Some((required_number(about, "x", cmd)?, required_number(about, "y", cmd)?)))
        }
        Some(_) => Err(bad(cmd, "`about` must be an object {x, y}: a point of the page in inches")),
    }
}

/// Turns shapes → `{page, rotated, locked?}`: how many were turned, and the shapes a `LockRotate` left alone. A turn to the angle a shape has, and a connector with both
/// ends glued, turn nothing and are no undo step.
fn rotate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.rotate";
    let ids = required_ids(p, "ids", ID)?;
    let turn = match (degrees(p, "angle", ID)?, degrees(p, "by", ID)?) {
        (Some(angle), None) => Turn::To(angle.to_radians()),
        (None, Some(by)) => Turn::By(by.to_radians()),
        (Some(_), Some(_)) => return Err(bad(ID, "give `angle` or `by`, not both")),
        (None, None) => return Err(bad(ID, "give `angle` (degrees, the angle to turn to) or `by` (degrees, added to the angle)")),
    };
    let page = target_page(s, p, &ids, ID)?;
    // The angle the pointer gives comes to another shape's angle, or to the handle's step. The result says where it came to.
    let mut told = Value::Null;
    let turn = match (turn, snap_params::parse(p, ID, snap_params::Words::ROTATE)?, s.document()) {
        (Turn::To(raw), Some(ask), Some(doc)) => {
            let [id] = ids.as_slice() else { return Err(bad(ID, "`snap` turns one shape")) };
            let Some(radius) = ask.radius else { return Err(bad(ID, "`snap` needs `radius`: how far the pointer is from the pin, in inches")) };
            let read = snap_params::read_for(s, page);
            let snapped = snap_params::run_turn(doc, read.as_deref(), page, *id, raw, radius, ask);
            told = snap_params::snapped_json(&snapped);
            Turn::To(snapped.turned.unwrap_or(raw))
        }
        (_, Some(_), _) => return Err(bad(ID, "`snap` turns to an `angle`, not by one")),
        (turn, None, _) => turn,
    };
    let about = about_of(p, ID)?;
    // A quarter turn, as Ctrl+R, Ctrl+L and the ribbon's Rotate Right and Left make, is the reference's name; a turn by the rotation handle (to an angle, or of several shapes about a point) and any other
    // angle keep DiaCraft's for now.
    let quarter = about.is_none() && degrees(p, "by", ID)?.is_some_and(|by| (by.abs() - 90.0).abs() < 1.0e-9);
    let label = if quarter { undo_label::ROTATE_SHAPE } else { undo_label::ROTATE_SHAPES };
    let mut out = s.edit_if(label, |doc| {
        let k = units_per_inch(doc, page);
        let turned = draw::turn_shapes(doc, page, &ids, turn, about.map(|a| (a.0 * k, a.1 * k))).map_err(|problem| problem.into_engine(ID))?;
        if turned.count > 0 {
            // A page with Auto Size on grows to take a turned shape in (`draw/page/page_fit.rs`), in the same undo step.
            draw::fit_page(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        }
        let mut out = json!({ "page": page, "rotated": turned.count });
        // The shapes a LockRotate left alone, with the words that say why.
        let passed = draw::protect::passed_own(doc, page, &turned.locked, draw::protect::Lock::Rotate).map_err(|problem| problem.into_engine(ID))?;
        crate::cmd::protect::note(&passed, "turned", &mut out);
        Ok((out, turned.count > 0))
    })?;
    if let (Some(map), false) = (out.as_object_mut(), told.is_null()) {
        map.insert("snap".into(), told);
    }
    Ok(out)
}

/// Flips shapes → `{page, flipped}`.
pub(in crate::cmd) fn flip(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.flip";
    let ids = required_ids(p, "ids", ID)?;
    let axis = match required_text(p, "axis", ID)? {
        "horizontal" => FlipAxis::Horizontal,
        "vertical" => FlipAxis::Vertical,
        _ => return Err(bad(ID, "`axis` must be `horizontal` or `vertical`")),
    };
    let page = target_page(s, p, &ids, ID)?;
    s.edit_if(undo_label::FLIP_SHAPE, |doc| {
        // A shape whose LockRotate is set is left alone and listed, with words.
        let flipped = draw::flip_shapes(doc, page, &ids, axis).map_err(|problem| problem.into_engine(ID))?;
        if flipped.count > 0 {
            draw::fit_page(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        }
        let mut out = json!({ "page": page, "flipped": flipped.count });
        crate::cmd::protect::note(&flipped.locked, "flipped", &mut out);
        Ok((out, flipped.count > 0))
    })
}

/// Changes the drawing order → `{page, moved}`: how many of the shapes named changed place. An order that does not change is no undo step.
pub(in crate::cmd) fn order(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.order";
    let ids = required_ids(p, "ids", ID)?;
    let (to, label) = match required_text(p, "to", ID)? {
        "front" => (Stack::Front, undo_label::BRING_TO_FRONT),
        "back" => (Stack::Back, undo_label::SEND_TO_BACK),
        "forward" => (Stack::Forward, undo_label::BRING_FORWARD),
        "backward" => (Stack::Backward, undo_label::SEND_BACKWARD),
        _ => return Err(bad(ID, "`to` must be `front`, `back`, `forward` or `backward`")),
    };
    let page = target_page(s, p, &ids, ID)?;
    s.edit_if(label, |doc| {
        let moved = draw::order_shapes(doc, page, &ids, to).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "moved": moved }), moved > 0))
    })
}

/// A whole number of 1 or more that `p` must give for `key`.
fn count_of(p: &Value, key: &str, cmd: &str) -> Result<u32> {
    let n = optional_whole(p, key, cmd)?.ok_or_else(|| bad(cmd, format!("missing `{key}`")))?;
    if n == 0 {
        return Err(bad(cmd, format!("`{key}` must be 1 or more")));
    }
    Ok(n)
}

/// The grid `p` asks of `shape.array` on a page with `k` drawing units to the paper inch.
fn grid_of(p: &Value, k: f64, cmd: &str) -> Result<ArrayGrid> {
    let (rows, columns) = (count_of(p, "rows", cmd)?, count_of(p, "columns", cmd)?);
    if rows == 1 && columns == 1 {
        return Err(bad(cmd, "an array has two places or more: give `rows` or `columns` above 1"));
    }
    let between = match required_text(p, "between", cmd)? {
        "centers" => Between::Centers,
        "edges" => Between::Edges,
        _ => return Err(bad(cmd, "`between` must be `centers` or `edges`")),
    };
    Ok(ArrayGrid {
        rows,
        columns,
        row_spacing: required_number(p, "row_spacing", cmd)? * k,
        column_spacing: required_number(p, "column_spacing", cmd)? * k,
        between,
        match_rotation: optional_bool(p, "match_rotation", cmd)?.ok_or_else(|| bad(cmd, "missing `match_rotation`"))?,
    })
}

/// Repeats shapes in a grid → `{page, ids, created, selected, notes?}`, one undo step.
fn array(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.array";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let k = page_scale(s, page);
    let grid = grid_of(p, k, ID)?;
    let above = s.id_floor(page);
    let pasted = s.edit(undo_label::ARRAY_SHAPES, |doc| {
        let pasted = draw::array_shapes(doc, page, &ids, &grid, above).map_err(|problem| problem.into_engine(ID))?;
        // A page with Auto Size on grows to take the copies in, once for them all (`draw/page/page_fit.rs`), in the same undo step.
        draw::fit_page(doc, page, &pasted.ids).map_err(|problem| problem.into_engine(ID))?;
        Ok(pasted)
    })?;
    s.note_id(page, pasted.highest);
    // The copies alone are selected, the original not.
    let mut out = crate::cmd::clipboard::paste_answer(page, &pasted);
    out["selected"] = json!(pasted.ids);
    Ok(out)
}

/// How far `p` moves shapes, in paper inches: `dx` with `dy`, or `distance` with `angle`.
fn offset_of(p: &Value, cmd: &str) -> Result<(f64, f64)> {
    let (dx, dy) = (optional_number(p, "dx", cmd)?, optional_number(p, "dy", cmd)?);
    let (distance, angle) = (optional_number(p, "distance", cmd)?, degrees(p, "angle", cmd)?);
    let (dx, dy) = match (dx, dy, distance, angle) {
        (Some(dx), Some(dy), None, None) => (dx, dy),
        (None, None, Some(distance), Some(angle)) => {
            let (sin, cos) = angle.to_radians().sin_cos();
            (distance * cos, distance * sin)
        }
        _ => return Err(bad(cmd, "give `dx` with `dy`, or `distance` with `angle`")),
    };
    // The noise of the sines and cosines is taken off, so a quarter turn moves along one page axis.
    let tidy = |x: f64| if x.abs() < draw::SAME_PLACE { 0.0 } else { x };
    Ok((tidy(dx), tidy(dy)))
}

/// Moves shapes, or a copy of them, by a distance → what `shape.move` answers, or with `duplicate` what `shape.duplicate` does. One undo step.
fn move_by(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.move_by";
    let ids = required_ids(p, "ids", ID)?;
    let (dx, dy) = offset_of(p, ID)?;
    let duplicate = optional_bool(p, "duplicate", ID)?.unwrap_or(false);
    if duplicate && dx == 0.0 && dy == 0.0 {
        return Err(bad(ID, "a copy at no distance would hide the original: give a distance"));
    }
    let page = target_page(s, p, &ids, ID)?;
    let params = json!({ "ids": ids, "dx": dx, "dy": dy, "page": page });
    let command = |s: &mut Session| {
        if duplicate { crate::cmd::clipboard::duplicate(s, &params) } else { crate::cmd::shape::move_command(s, &params) }
    };
    // Inside a batch the batch's step holds it, as it holds the steps of the command that moves.
    if s.in_group() { command(s) } else { s.grouped(undo_label::MOVE_SHAPES_BY, command) }
}

/// Aligns shapes to the first one named → `{page, moved, locked?, says?}`: how many moved, and the shapes their move locks held. When the locks held all that was
/// left to move, the align fails.
fn align(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.align";
    let ids = required_ids(p, "ids", ID)?;
    let how = match required_text(p, "how", ID)? {
        "left" => Align::Left,
        "center" => Align::Center,
        "right" => Align::Right,
        "top" => Align::Top,
        "middle" => Align::Middle,
        "bottom" => Align::Bottom,
        _ => return Err(bad(ID, "`how` must be `left`, `center`, `right`, `top`, `middle` or `bottom`")),
    };
    let page = target_page(s, p, &ids, ID)?;
    s.edit_if("Align shapes", |doc| {
        // A shape goes no further than its move locks let it, and is listed with words that say why.
        let done = draw::align_shapes(doc, page, &ids, how).map_err(|problem| problem.into_engine(ID))?;
        if done.moved > 0 {
            draw::fit_page(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        }
        crate::cmd::protect::held_whole(ID, done.moved > 0, &done.locked)?;
        let mut out = json!({ "page": page, "moved": done.moved });
        crate::cmd::shape::note_move_locks(&done.locked, &mut out);
        Ok((out, done.moved > 0))
    })
}
