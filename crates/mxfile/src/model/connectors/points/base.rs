//! The rows a shape has of its own.

use diacraft_doc::MAX_ROWS_PER_SECTION;

use super::Cp;
use crate::read::geom::Pt;
use crate::style::keys::parse_decimal;
use crate::style::{Key, Style};

/// The rows kept free of a shape's own points, for the rows the reader adds: a shape that names more points than this is cut at it, and counted.
pub(in crate::model) const ROOM_FOR_ADDED: usize = 1_024;

/// The most points a shape's `points` list is read to.
pub(in crate::model) const MOST_POINTS: usize = MAX_ROWS_PER_SECTION - ROOM_FOR_ADDED;

/// The rows a shape has of its own.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) enum Base {
    /// The four standard rows.
    Standard,
    /// One row for each point of the list, in order.
    List(Vec<Cp>),
    /// None: `points=[]`, or the shape cannot be connected to.
    None,
}

impl Base {
    /// The rows a shape of `style` has of its own: none when it is not connectable, the list of its `points` when it has one (an empty list is none), else the four.
    pub(in crate::model) fn of(style: &Style, cell_connectable: Option<bool>) -> Base {
        if !style.flag(Key::Connectable) || cell_connectable == Some(false) {
            return Base::None;
        }
        match style.text(Key::Points).and_then(|text| parse_points(text, MOST_POINTS)) {
            Some(list) if list.is_empty() => Base::None,
            Some(list) => Base::List(list),
            None => Base::Standard,
        }
    }

    /// The rows of a group flipped as `flip` says: it has no flip cell, so the points of its list are mirrored here. The standard four stand as they are.
    pub(in crate::model) fn mirrored(self, flip: (bool, bool)) -> Base {
        match self {
            Base::List(list) => Base::List(list.into_iter().map(|c| c.mirrored(flip)).collect()),
            other => other,
        }
    }

    /// How many rows the shape has of its own.
    pub(in crate::model) fn count(&self) -> usize {
        match self {
            Base::Standard => 4,
            Base::List(list) => list.len(),
            Base::None => 0,
        }
    }

    /// Where row `k` is, in px from the box's top-left corner (y down), in a box of `w` by `h` px.
    pub(in crate::model) fn local(&self, k: usize, w: f64, h: f64) -> Option<Pt> {
        match self {
            Base::Standard => match k {
                0 => Some(Pt { x: w * 0.5, y: 0.0 }),
                1 => Some(Pt { x: 0.0, y: h * 0.5 }),
                2 => Some(Pt { x: w * 0.5, y: h }),
                3 => Some(Pt { x: w, y: h * 0.5 }),
                _ => None,
            },
            Base::List(list) => list.get(k).map(|c| {
                let (u, v) = c.shares(w, h);
                Pt { x: u * w + c.dx, y: v * h + c.dy }
            }),
            Base::None => None,
        }
    }
}

/// The points of a `points` value, as many as `most` (the rest are not read): `None` when the text is not a bracketed list, `Some` of the points otherwise, an empty list for `[]`. A point
/// is a bracketed list of two to five numbers, the third of which is read and ignored; an entry that is not that is skipped. One pass over the bytes.
pub(in crate::model) fn parse_points(text: &str, most: usize) -> Option<Vec<Cp>> {
    let inner = text.trim().strip_prefix('[')?.strip_suffix(']')?;
    let mut out = Vec::new();
    let mut rest = inner;
    while out.len() < most {
        let Some(open) = rest.find('[') else { break };
        let after = rest.get(open + 1..)?;
        let Some(close) = after.find(']') else { break };
        if let Some(entry) = after.get(..close).and_then(entry) {
            out.push(entry);
        }
        rest = after.get(close + 1..)?;
    }
    Some(out)
}

/// One entry: `x,y` and up to three more numbers.
fn entry(text: &str) -> Option<Cp> {
    let mut numbers = [0.0f64; 5];
    let mut n = 0usize;
    for part in text.split(',') {
        let slot = numbers.get_mut(n)?;
        *slot = parse_decimal(part)?;
        n += 1;
    }
    let [x, y, _, dx, dy] = numbers;
    (n >= 2).then_some(Cp { x, y, dx, dy }).filter(|c| [c.x, c.y, c.dx, c.dy].iter().all(|v| v.abs() <= 1.0e6))
}
