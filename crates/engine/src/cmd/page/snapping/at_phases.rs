//! The steps of `snap.at` apart from its words: the place or box, its checks, the ratio, the press and the answer.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::AtWords;
use crate::cmd::snap_params::{self, resized_by, snapped_json};
use crate::error::{Result, bad};
use crate::snap::{Edges, Nudge, OwnFrame, P, Rect, SnapPage, Snapped, Subject, SubjectBounds};

/// Refuses a connector's end asked with a box, a resize, a press, a kept ratio or a turn.
pub(super) fn refuse_connect(connect: bool, has_box: bool, words: &AtWords, cmd: &str) -> Result<()> {
    if connect && (has_box || words.edges.is_some() || words.nudge.is_some() || words.keep || words.rotate.is_some()) {
        return Err(bad(
            cmd,
            "`connect` is for a place, the end of a connector (give `x` and `y`): it does not go with a box (`left`, `bottom`, `right`, `top`), `edges`, `nudge`, `keep` or `rotate`",
        ));
    }
    Ok(())
}

/// The place or box `at` snaps: a point, or a box with the edges a resize moves.
pub(super) fn subject_of(
    (x, y): (Option<f64>, Option<f64>),
    (left, bottom, right, top): (Option<f64>, Option<f64>, Option<f64>, Option<f64>),
    edges: Option<Edges>,
    cmd: &str,
) -> Result<Subject> {
    match ((x, y), (left, bottom, right, top)) {
        ((Some(x), Some(y)), (None, None, None, None)) => Ok(Subject::Point((x, y))),
        ((None, None), (Some(l), Some(b), Some(r), Some(t))) => {
            let rect = Rect::of((l, b), (r, t));
            Ok(edges.map_or(Subject::Box(rect), |e| Subject::Edges(rect, e)))
        }
        _ => Err(bad(cmd, "give x and y for a place, or left, bottom, right and top for a box, and not both")),
    }
}

/// Refuses the words of `at` that do not go with its subject.
pub(super) fn refuse_words_for_subject(subject: Subject, words: &AtWords, cmd: &str) -> Result<()> {
    if !words.hovered.is_empty() && !matches!(subject, Subject::Point(_)) {
        return Err(bad(
            cmd,
            "`hovered` goes with a place (`x` and `y`): the extension lines of the shapes the pointer came near pull a drawing tool's point",
        ));
    }
    if words.edges.is_some() && !matches!(subject, Subject::Edges(..)) {
        return Err(bad(cmd, "`edges` goes with a box: the sides of it that a resize moves"));
    }
    if words.nudge.is_some() && !matches!(subject, Subject::Box(_)) {
        return Err(bad(
            cmd,
            "`nudge` goes with a box, and not with a place or with `edges`: the box the shapes are in now, which one press of an arrow key moves",
        ));
    }
    if words.lock.is_some() && matches!(subject, Subject::Edges(..)) {
        return Err(bad(cmd, "`lock` is a move's word and does not go with `edges`, which is a resize"));
    }
    if words.lock.is_some() && words.nudge.is_some() {
        return Err(bad(cmd, "`nudge` and `lock` do not go together: a press goes along its own axis"));
    }
    if words.keep && !matches!(subject, Subject::Edges(..)) {
        return Err(bad(cmd, "`keep` goes with `edges`: it keeps the proportions of a resize"));
    }
    Ok(())
}

/// The proportions a resize keeps, from the box of the one shape named in `moving`.
pub(super) fn kept_ratio(doc: &Document, page: u32, moving: &[u32], keep: bool, cmd: &str) -> Result<Option<f64>> {
    if !keep {
        return Ok(None);
    }
    let [id] = moving else { return Err(bad(cmd, "`keep` keeps the proportions of the one shape named in `ids`")) };
    let now = snap_params::box_of(doc, page, &[*id]).ok_or_else(|| bad(cmd, format!("page {page} has no shape {id}")))?;
    if !(now.width() > 0.0 && now.height() > 0.0) {
        return Err(bad(cmd, "`keep` keeps proportions, and the shape named in `ids` has no width or no height"));
    }
    Ok(Some(now.width() / now.height()))
}

/// One press of an arrow key for `at`: the axis, its way and its tick.
pub(super) fn press_of(words: &AtWords, read: Option<&SnapPage>, zoom: f64, scaling: Option<f64>) -> Option<Nudge> {
    words.nudge.map(|(axis, forward, tick)| Nudge { axis, forward, tick: tick.unwrap_or_else(|| snap_params::ruler_tick(read, axis, zoom, scaling)) })
}

/// The box the shapes a box snap align by.
pub(super) fn bounds_of_at(doc: &Document, page: u32, subject: Subject, moving: &[u32]) -> Option<SubjectBounds> {
    match subject {
        Subject::Box(_) if !moving.is_empty() && moving.len() <= snap_params::MAX_SNAPPED_SHAPES => snap_params::bounds_of(doc, page, moving),
        _ => None,
    }
}

/// The dropped connection points of the shapes that move with the box.
pub(super) fn own_points_at(doc: &Document, page: u32, subject: Subject, moving: &[u32], bounds: Option<&SubjectBounds>) -> Vec<P> {
    match (subject, bounds) {
        (Subject::Box(r), Some(b)) => snap_params::own_points(doc, page, moving, (r.x0 - b.rect.x0, r.y0 - b.rect.y0)),
        _ => Vec::new(),
    }
}

/// The frame of the one turned shape that moves, where the snapped box is.
pub(super) fn frame_at(doc: &Document, page: u32, subject: Subject, moving: &[u32], bounds: Option<&SubjectBounds>) -> Option<OwnFrame> {
    match (subject, bounds) {
        (Subject::Box(r), Some(b)) => snap_params::frame_of_shapes(doc, page, moving)
            .map(|f| OwnFrame { centre: (f.centre.0 + r.x0 - b.rect.x0, f.centre.1 + r.y0 - b.rect.y0), ..f }),
        _ => None,
    }
}

/// The answer of `snap.at`: the snap's words, and where the place, box or resize comes to.
pub(super) fn at_answer(subject: Subject, snapped: &Snapped, press: Option<Nudge>) -> Value {
    let mut out = snapped_json(snapped);
    if let Some(map) = out.as_object_mut() {
        match subject {
            Subject::Point((x, y)) => {
                let (nx, ny) = snapped.apply((x, y));
                map.insert("x".into(), json!(nx));
                map.insert("y".into(), json!(ny));
            }
            Subject::Box(r) => {
                // A press is the distance the command would move the shapes: the snap's, or the tick when it says nothing.
                let (dx, dy) = press.map_or((snapped.dx, snapped.dy), |n| snap_params::nudged(Some(snapped), n));
                map.insert("dx".into(), json!(dx));
                map.insert("dy".into(), json!(dy));
                map.insert("left".into(), json!(r.x0 + dx));
                map.insert("bottom".into(), json!(r.y0 + dy));
                map.insert("right".into(), json!(r.x1 + dx));
                map.insert("top".into(), json!(r.y1 + dy));
            }
            Subject::Edges(r, _) => {
                // The box the resize comes to, as `shape.resize` takes it: a snap that would collapse the box is not taken.
                let (bx, by, bw, bh) = resized_by((r.x0, r.y0, r.width(), r.height()), snapped).unwrap_or((r.x0, r.y0, r.width(), r.height()));
                map.insert("left".into(), json!(bx));
                map.insert("bottom".into(), json!(by));
                map.insert("right".into(), json!(bx + bw));
                map.insert("top".into(), json!(by + bh));
            }
        }
    }
    out
}
