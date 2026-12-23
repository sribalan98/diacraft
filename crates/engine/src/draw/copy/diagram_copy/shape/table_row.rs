//! A `tableRow`'s outline, written back by its name with the sides it draws.

use diacraft_doc::SheetRef;
use diacraft_geom::kurbo::{Point, Size};

use super::super::outline::{self, Section, Step};
use super::user_text;
use crate::draw::read::Reader;

/// How far from a corner, in shares of the box, an end of a side may be.
const NEAR: f64 = 1.0e-6;

/// The named outline that the sections of a shape are, when they were all read: a `tableRow`'s ([`keys`]), or the one the one section is.
pub(super) fn named_of(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    (sections, walked, cut): (&[Section], &[Option<Vec<Step>>], bool),
    (size, rounding): (Size, f64),
) -> Option<Vec<(&'static str, String)>> {
    keys(reader, sheet, (sections, walked, cut), (size, rounding)).or_else(|| match (sections, walked) {
        ([section], [Some(steps)]) if !cut => outline::named(section, steps, size, rounding),
        _ => None,
    })
}

/// The keys of the `tableRow` that the sections of a shape of that name draw: the box with no line, filled or not, and no other section or one with no fill that holds whole sides of the
/// box and nothing else. `None` for any other outline, which is written as what it shows. A row with `fillColor=none` or `strokeColor=none` is the same outline: the keys of its fill and
/// line say so.
fn keys(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    (sections, walked, cut): (&[Section], &[Option<Vec<Step>>], bool),
    (size, rounding): (Size, f64),
) -> Option<Vec<(&'static str, String)>> {
    if cut || user_text(reader, sheet, "drawio_shape").as_deref() != Some("tableRow") {
        return None;
    }
    let (body, lines) = match (sections, walked) {
        ([body], [Some(steps)]) => ((body, steps), None),
        ([body, lines], [Some(steps), Some(drawn)]) => ((body, steps), Some((lines, drawn))),
        _ => return None,
    };
    let (body, steps) = body;
    let is_box = outline::named(body, steps, size, rounding).is_some_and(|keys| keys.iter().any(|(key, value)| *key == "rounded" && value == "0"));
    if !is_box || !body.no_line {
        return None;
    }
    let sides = match lines {
        Some((lines, drawn)) if lines.no_fill => sides_of(drawn, size)?,
        Some(_) => return None,
        None => [false; 4],
    };
    let mut keys = vec![("shape", "tableRow".to_owned())];
    keys.extend(["top", "right", "bottom", "left"].into_iter().zip(sides).map(|(key, drawn)| (key, u8::from(drawn).to_string())));
    Some(keys)
}

/// Which of the top, right, bottom and left sides of a box of `size` the path draws, `None` when it draws anything else.
fn sides_of(steps: &[Step], size: Size) -> Option<[bool; 4]> {
    let mut drawn = [false; 4];
    let (mut start, mut at) = (None, None);
    for step in steps {
        let to = match *step {
            Step::Move(to) => {
                (start, at) = (Some(to), Some(to));
                continue;
            }
            Step::Line(to) => to,
            Step::Close => start?,
            _ => return None,
        };
        let from: Point = at?;
        at = Some(to);
        // A run that is already where it began adds no leg.
        if *step == Step::Close && (from - to).hypot() <= NEAR * size.width.abs().max(size.height.abs()) {
            continue;
        }
        *drawn.get_mut(side(from, to, size)?)? = true;
    }
    Some(drawn)
}

/// The side that the leg from `from` to `to`, in the shape's own frame (y up), is the whole of: 0 the top, 1 the right, 2 the bottom and 3 the left.
fn side(from: Point, to: Point, size: Size) -> Option<usize> {
    let is = |value: f64, share: f64| (value - share).abs() <= NEAR;
    let (a, b) = ((from.x / size.width, from.y / size.height), (to.x / size.width, to.y / size.height));
    let whole = |p: f64, q: f64| is(p, 0.0) && is(q, 1.0) || is(p, 1.0) && is(q, 0.0);
    let on = |p: f64, q: f64, share: f64| is(p, share) && is(q, share);
    if whole(a.0, b.0) {
        [(1.0, 0), (0.0, 2)].into_iter().find(|&(share, _)| on(a.1, b.1, share)).map(|(_, side)| side)
    } else if whole(a.1, b.1) {
        [(1.0, 1), (0.0, 3)].into_iter().find(|&(share, _)| on(a.0, b.0, share)).map(|(_, side)| side)
    } else {
        None
    }
}
