//! **The ends of a group that is a one-dimensional shape, kept in DiaCraft's document file**.

use diacraft_doc::Sheet;

use super::super::own::{self, PageTurn};
use super::{ATTR_ENDS, KeptFrame, four_numbers, kept_frame};
use crate::read::Affine;

/// **The ends of a group that is a one-dimensional shape** (a block arrow, a bus: a line or a connector that holds shapes), as its entry in DiaCraft's document file keeps them
/// (item 5). A `draw:g` has members and no ends, so the entry holds the cells of the ends, and beside them where the ends are in the group's own frame. Another program that
/// moves or turns the group moves the frame the reader rebuilds, and the ends with it: the reader puts each end where the frame now has it, and takes the cell the entry holds, with its
/// formula, only where the two agree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KeptEnds {
    /// The begin and the end, in the group's own frame, inches.
    pub begin: (f64, f64),
    pub end: (f64, f64),
}

impl KeptEnds {
    /// The ends of the group whose own sheet is `sheet`: `None` for one that has none, and for one whose frame or ends are not numbers an entry can say.
    pub(crate) fn of(sheet: &Sheet) -> Option<KeptEnds> {
        sheet.cell("BeginX")?;
        // An end of no number is the group's own cell, which its entry holds as it is.
        if own::END_CELLS.iter().any(|name| own::cell_number(sheet, name).is_none()) {
            return None;
        }
        let map = own::local_to_parent(sheet)?;
        let [begin, end] = own::ends(sheet, &Affine::IDENTITY)?.map(|p| back(&map, p));
        let kept = KeptEnds { begin, end };
        // What the reader would not read back is none to keep.
        KeptEnds::parse(&kept.attr().1).is_some().then_some(kept)
    }

    /// The attribute of the group's entry that holds them ([`ATTR_ENDS`]): the begin and then the end, each number to a trillionth of an inch.
    pub(crate) fn attr(&self) -> (String, String) {
        let [bx, by, ex, ey] = [self.begin.0, self.begin.1, self.end.0, self.end.1].map(kept_frame::trillionth);
        (ATTR_ENDS.to_owned(), format!("{bx} {by} {ex} {ey}"))
    }

    /// The ends an [`ATTR_ENDS`] value says: four numbers, finite and no larger than a kept frame's; nothing else reads.
    pub(crate) fn parse(text: &str) -> Option<KeptEnds> {
        let [bx, by, ex, ey] = four_numbers(text)?;
        Some(KeptEnds { begin: (bx, by), end: (ex, ey) })
    }

    /// The begin and the end in the frame `map` takes a point of the group's own frame to.
    pub(crate) fn placed(&self, map: &Affine) -> [(f64, f64); 2] {
        [map.apply(self.begin.0, self.begin.1), map.apply(self.end.0, self.end.1)]
    }

    /// The ends in the frame of a group that is read as the box of its members, `(w, h)`, in place of the frame `kept` its entry holds (another program moved or resized a member): each end is as
    /// far from the middle of the members as it was, along the page's axes.
    pub(crate) fn in_box_of_members(&self, kept: &KeptFrame, (w, h): (f64, f64)) -> KeptEnds {
        let (x0, y0, x1, y1) = kept.members;
        let middle = (f64::midpoint(x0, x1), f64::midpoint(y0, y1));
        let PageTurn { angle, flips: (fx, fy) } = kept.turn.unwrap_or(PageTurn::NONE);
        let (sin, cos) = angle.sin_cos();
        let moved = |(x, y): (f64, f64)| {
            let (u, v) = (fx * (x - middle.0), fy * (y - middle.1));
            (w / 2.0 + cos * u - sin * v, h / 2.0 + sin * u + cos * v)
        };
        KeptEnds { begin: moved(self.begin), end: moved(self.end) }
    }
}

/// The point of the group's own frame that `map`, a turn and flips and then a move, takes to `(x, y)`.
fn back(map: &Affine, (x, y): (f64, f64)) -> (f64, f64) {
    let (dx, dy) = (x - map.e, y - map.f);
    (map.a * dx + map.b * dy, map.c * dx + map.d * dy)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/groups/kept_ends/tests.rs"]
mod tests;
