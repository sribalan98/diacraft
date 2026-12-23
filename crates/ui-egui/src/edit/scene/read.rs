//! The phases of `read_item`: the shape's frame and outline, its connector line, its picture and an open line.

use diacraft_engine::doc::{SectionKey, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_engine::draw::Pose;
use diacraft_engine::draw::protect::SizeLocks;

use super::look::Look;
use super::{Ink, Kind, Place, Reading, fill_shows, inches, is_set, look_number, number, paths_of, picture_box, section_flag, text_block_of};
use crate::edit::geom::P;

/// What `read_item` reads before its outline, connector, picture and open-line phases.
pub(super) struct ShapeParts {
    pub(super) corners: [P; 4],
    pub(super) frame: (P, P),
    pub(super) kind: Kind,
    pub(super) ends: Option<(P, P)>,
    pub(super) own_block: Option<[P; 4]>,
    pub(super) picture: Option<[P; 4]>,
    pub(super) hidden: bool,
    pub(super) inks: Vec<Ink>,
    pub(super) outline: Vec<Vec<P>>,
    pub(super) painted: Vec<bool>,
    pub(super) pin: P,
}

/// A point of the parent's frame on the page: through the poses of the groups the shape is in.
pub(super) fn read_shape_parts(reading: &Reading<'_>, place: &Place<'_>, shape: &Shape, pose: &Pose, at: &ShapeRef, sheet: &SheetRef) -> ShapeParts {
    let (res, worked, per_inch) = (reading.res, reading.worked, reading.per_inch);
    let n = |name: &str| number(res, worked, sheet, name);
    let lift = |p: P| place.groups.iter().fold(p, |q, group| group.up(q));
    let (width, height) = (n("Width"), n("Height"));
    let up = |p: P| inches(lift(pose.up(p)), per_inch);
    let corners = [up((0.0, 0.0)), up((width, 0.0)), up((width, height)), up((0.0, height))];
    let low = inches(lift((pose.pin.0 - pose.loc.0, pose.pin.1 - pose.loc.1)), per_inch);
    let frame = (low, (low.0 + width / per_inch, low.1 + height / per_inch));
    let one_d = ["BeginX", "BeginY", "EndX", "EndY"].iter().all(|name| is_set(res, sheet, name));
    let kind = if one_d {
        Kind::Connector
    } else if shape.kind == ShapeType::Group {
        Kind::Group
    } else {
        Kind::Shape
    };
    let ends = one_d.then(|| (inches(lift((n("BeginX"), n("BeginY"))), per_inch), inches(lift((n("EndX"), n("EndY"))), per_inch)));
    let look = Look {
        line: look_number(res, worked, sheet, "LinePattern", 0.0) != 0.0,
        fill_none: look_number(res, worked, sheet, "FillPattern", 0.0) == 0.0,
        shown: look_number(res, worked, sheet, "DisplayMode", 2.0) >= 0.5,
        colour: reading.all_members && fill_shows(reading.doc, res, worked, sheet),
    };
    let geometry = paths_of(res, worked, sheet, (width, height), look, &reading.polylines);
    let own_block = text_block_of(reading, at, shape, pose, place.groups);
    let picture = if kind == Kind::Connector { None } else { picture_box(res, worked, sheet, at, shape, (width, height)) };
    let hidden = kind == Kind::Shape && geometry.all_hidden && own_block.is_none() && picture.is_none();
    let inks: Vec<Ink> = geometry.runs.iter().map(|run| run.ink).collect();
    let (outline, painted): (Vec<Vec<P>>, Vec<bool>) =
        geometry.runs.into_iter().map(|run| (run.points.into_iter().map(up).collect(), run.painted)).unzip();
    ShapeParts { corners, frame, kind, ends, own_block, picture, hidden, inks, outline, painted, pin: inches(lift(pose.pin), per_inch) }
}

/// The size locks of an item of `kind` whose cells `n` reads, as a stretch of a set reads them: a line with a locked end is stretched by nothing, as one whose width is locked.
pub(super) fn size_locks(kind: Kind, n: &dyn Fn(&str) -> f64) -> SizeLocks {
    let on = |name: &str| n(name) != 0.0;
    let held_end = kind == Kind::Connector && (on("LockBegin") || on("LockEnd"));
    SizeLocks { width: on("LockWidth") || held_end, height: on("LockHeight"), aspect: on("LockAspect") }
}

/// Whether a lock keeps an item of `kind` whose cells `n` reads from a turn: `LockRotate`, and on a line also `LockWidth`, `LockBegin` and `LockEnd`.
pub(super) fn turn_locked(kind: Kind, n: &dyn Fn(&str) -> f64) -> bool {
    let on = |name: &str| n(name) != 0.0;
    on("LockRotate") || (kind == Kind::Connector && (on("LockWidth") || on("LockBegin") || on("LockEnd")))
}

/// A connector that has no geometry shown is a straight line from its begin to its end.
pub(super) fn add_straight_connector(read: &mut ShapeParts) {
    if let (Some((begin, end)), true) = (read.ends, read.outline.is_empty()) {
        read.outline.push(vec![begin, end]);
        read.painted.push(true);
        read.inks.push(Ink::LINE);
    }
}

/// The picture is met where it is drawn, as a closed outline the page paints.
pub(super) fn add_picture(reading: &Reading<'_>, place: &Place<'_>, pose: &Pose, read: &mut ShapeParts) {
    if let Some([a, b, c, d]) = read.picture {
        let up = |p: P| inches(place.groups.iter().fold(pose.up(p), |q, group| group.up(q)), reading.per_inch);
        read.outline.push([a, b, c, d, a].into_iter().map(up).collect());
        read.painted.push(true);
        // A picture shows whatever is under it, and what is drawn over it shows against it.
        read.inks.push(Ink { line: true, colour: true });
    }
}

/// A line the Line tool drew: no members, one open path, and a first section with no fill (the engine's own test, `connector_glue::takes_places`, less the closed outlines it would take too).
pub(super) fn is_open_line(reading: &Reading<'_>, shape: &Shape, read: &ShapeParts, sheet: &SheetRef) -> bool {
    read.kind == Kind::Shape
        && shape.children.is_empty()
        && section_flag(reading.res, reading.worked, sheet, &SectionKey::new("Geometry", Some(0)), "NoFill")
        && matches!(read.outline.as_slice(), [path] if path.len() >= 2 && path.first() != path.last())
}
