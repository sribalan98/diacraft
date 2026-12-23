//! **The strokes of a figure's paths as filled paths** ([`crate::stencil::bands`]): what a master whose line is off shows. Each outline is a path of its own, so that each is one
//! closed run, and an outline inside another is a hole.

use std::sync::Arc;

use diacraft_doc::{Cell, Section, Shape, ShapeList, ShapeType, Value};

use super::{E, Member, Path, Seg, member_shape};
use crate::stencil::bands::{self, At, Drawing, Ends};

/// The cells of a group that say how what it draws is painted.
const PAINT: [&str; 6] = ["FillForegnd", "FillBkgnd", "FillPattern", "LineColor", "LinePattern", "LineWeight"];

/// The member "Figure" or "Housing" or "Divider" of a master whose own line is off: `paths`, filled with the colour of its own line, which is the group's, so
/// that a theme or a line colour a person sets changes the figure and a fill leaves it.
pub(in crate::stencil) fn inked(name: &'static str, paths: Vec<Path>) -> Member {
    Member::new(name, paths)
        .cell("LineColor", of_the_group("LineColor"))
        .cell("FillForegnd", Cell::with_formula("LineColor", None))
        .cell("FillPattern", Cell::constant(Value::from_text("1")))
}

/// A member that paints `paths` as the group paints what it draws. A format command writes the members of a group and not the group, so what
/// stands beside a figure's member is a member too.
pub(in crate::stencil) fn painted(name: &'static str, paths: Vec<Path>) -> Member {
    PAINT.iter().fold(Member::new(name, paths), |member, &cell| member.cell(cell, of_the_group(cell)))
}

/// Makes the group `shape` of two members: `sections`, painted as the group paints ([`painted`]), and `figure` over them.
pub(in crate::stencil) fn grouped_over(shape: &mut Shape, name: &'static str, sections: Vec<Section>, figure: &Member) {
    let mut first = member_shape(0, &painted(name, Vec::new()));
    let sheet = Arc::make_mut(&mut first.sheet);
    for section in sections {
        sheet.push_section(Arc::new(section));
    }
    shape.kind = ShapeType::Group;
    shape.children = ShapeList::from_vec(vec![Arc::new(first), Arc::new(member_shape(1, figure))]);
}

fn of_the_group(cell: &str) -> Cell {
    Cell::with_formula(&format!("Sheet.{}!{cell}", crate::stencil::MASTER_SHAPE_ID), None)
}

/// The filled paths with no line that cover, as bands `width` inches wide, the strokes of every path of `paths` in a box `size` inches.
pub(in crate::stencil) fn banded(paths: &[Path], size: (f64, f64), width: f64, ends: Ends) -> Vec<Path> {
    let mut drawing = Drawing::default();
    for run in paths.iter().flat_map(|path| runs(path, size)) {
        drawing.line(run);
    }
    filled(&drawing.outlines(width, ends), size)
}

/// The filled paths with no line over what `paths` enclose by the even-odd rule, in a box `size` inches.
pub(in crate::stencil) fn enclosed(paths: &[Path], size: (f64, f64)) -> Vec<Path> {
    let mut drawing = Drawing::default();
    for run in paths.iter().flat_map(|path| runs(path, size)) {
        drawing.area(run);
    }
    filled(&drawing.outlines(0.0, Ends::Flat), size)
}

/// A filled path with no line for each of `outlines`, a closed run, in shares of a box `size` inches.
pub(in crate::stencil) fn filled(outlines: &[Vec<At>], (w, h): (f64, f64)) -> Vec<Path> {
    let at = |p: &At| (E::W(p.0 / w), E::H(p.1 / h));
    let closed = |run: &Vec<At>| {
        let first = run.first()?;
        let (x, y) = at(first);
        let mut segs = vec![Seg::Move(x, y)];
        segs.extend(run.iter().skip(1).chain([first]).map(|p| {
            let (x, y) = at(p);
            Seg::Line(x, y)
        }));
        Some(Path { segs, fill: true, stroke: false, hidden: None })
    };
    outlines.iter().filter_map(closed).collect()
}

/// The places of `path` in a box `size` inches, each run apart. A run that holds a place written as a formula cannot be read, and is left out.
fn runs(path: &Path, (w, h): (f64, f64)) -> Vec<Vec<At>> {
    let value = |e: &E| match e {
        E::N(n) => Some(*n),
        E::W(k) => Some(k * w),
        E::H(k) => Some(k * h),
        E::F(_) => None,
    };
    let place = |x: &E, y: &E| value(x).zip(value(y));
    let mut out: Vec<Option<Vec<At>>> = Vec::new();
    for seg in &path.segs {
        let here = out.last().and_then(Option::as_ref).and_then(|run| run.last()).copied();
        let next = match seg {
            Seg::Move(x, y) => {
                out.push(place(x, y).map(|p| vec![p]));
                continue;
            }
            Seg::Line(x, y) => place(x, y).map(|p| vec![p]),
            Seg::Arc { to, via, ratio } => here
                .zip(place(&via.0, &via.1))
                .zip(place(&to.0, &to.1).zip(value(ratio)))
                .map(|((from, via), (to, ratio))| bands::ellipse_arc(from, via, to, (ratio, 1.0)).into_iter().skip(1).collect()),
            Seg::Ellipse { centre, rx, ry } => {
                out.push(place(&centre.0, &centre.1).zip(value(rx).zip(value(ry))).map(|(c, r)| bands::ellipse(c, r)));
                continue;
            }
        };
        if let Some(run) = out.last_mut() {
            match (run.as_mut(), next) {
                (Some(places), Some(next)) => places.extend(next),
                _ => *run = None,
            }
        }
    }
    out.into_iter().flatten().collect()
}
