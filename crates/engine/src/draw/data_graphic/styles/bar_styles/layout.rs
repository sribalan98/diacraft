//! Where the label and the value of a data bar stand round its drawing: above or under it on lines of their own, beside it in columns, or inside it. On one side the label stands
//! outermost; two words inside share the place, the label at its left.

use crate::draw::data_graphic::board::line_of;

/// The room between a column of words and the drawing, in units.
const BETWEEN: f64 = 3.0;
/// The width of a column of a label and of a value for each point of its letters, in units: 48 and 32 units for 8 point letters.
const LABEL_PER_POINT: f64 = 6.0;
const VALUE_PER_POINT: f64 = 4.0;

/// Where a label or a value stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Hidden,
    Left,
    Right,
    Top,
    Bottom,
    Interior,
}

/// A word to place: where, the size of its letters, and how many lines it takes there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Word {
    pub side: Side,
    pub points: f64,
    pub lines: u8,
}

/// A drawing with its words round it, from the left and top of the whole.
#[derive(Debug)]
pub(super) struct Cell {
    pub size: (f64, f64),
    /// The box of the drawing: left, top, width, height.
    pub body: (f64, f64, f64, f64),
    pub label: Option<Place>,
    pub value: Option<Place>,
}

#[derive(Clone, Copy, PartialEq)]
enum Which {
    Label,
    Value,
}

/// A box of words (left, top, width, height) and how its letters stand there: 0 left, 1 centre, 2 right.
pub(super) type Place = ((f64, f64, f64, f64), u8);

impl Side {
    /// The place a choice of Label Position or Value Position names, in any letter case.
    pub fn named(text: &str) -> Option<Side> {
        [
            ("Not Shown", Side::Hidden),
            ("Left", Side::Left),
            ("Right", Side::Right),
            ("Top", Side::Top),
            ("Bottom", Side::Bottom),
            ("Interior", Side::Interior),
        ]
        .into_iter()
        .find(|(word, _)| word.eq_ignore_ascii_case(text.trim()))
        .map(|(_, side)| side)
    }
}

fn high(word: Word) -> f64 {
    line_of(word.points) * f64::from(word.lines.max(1))
}

fn wide(which: Which, word: Word) -> f64 {
    word.points * if which == Which::Label { LABEL_PER_POINT } else { VALUE_PER_POINT }
}

/// A drawing of `(width, height)` units with the label and the value round it. `interior` is where words inside it stand, from its left and top (the whole of it where none), and a
/// drawing that is `taller` grows to hold the words on it and beside it.
pub(super) fn arrange(
    (width, height): (f64, f64),
    interior: Option<(f64, f64, f64, f64)>,
    taller: bool,
    label: Option<Word>,
    value: Option<Word>,
) -> Cell {
    // The words of a side, the label first where `label_first` says: first is leftmost or highest.
    let on = |side: Side, label_first: bool| -> Vec<(Which, Word)> {
        let mut found: Vec<(Which, Word)> = [(Which::Label, label), (Which::Value, value)]
            .into_iter()
            .filter_map(|(which, w)| w.filter(|w| w.side == side).map(|w| (which, w)))
            .collect();
        if !label_first {
            found.reverse();
        }
        found
    };
    let (left, right) = (on(Side::Left, true), on(Side::Right, false));
    let (top, foot) = (on(Side::Top, true), on(Side::Bottom, false));
    let inside = on(Side::Interior, true);
    let beside = left.iter().chain(&right).map(|(_, w)| high(*w)).fold(0.0, f64::max);
    let height = if taller { inside.iter().map(|(_, w)| high(*w)).fold(height.max(beside), f64::max) } else { height };
    let row = height.max(beside);
    let inner = top.iter().chain(&foot).map(|(which, w)| wide(*which, *w)).fold(width, f64::max);
    let columns = |words: &[(Which, Word)]| words.iter().map(|(which, w)| wide(*which, *w) + BETWEEN).sum::<f64>();
    let lines = |words: &[(Which, Word)]| words.iter().map(|(_, w)| high(*w)).sum::<f64>();
    let (left_wide, top_high) = (columns(&left), lines(&top));
    let body = (left_wide + (inner - width) * 0.5, top_high + (row - height) * 0.5, width, height);
    let mut places: Vec<(Which, Place)> = Vec::new();
    let mut y = 0.0;
    for (which, w) in &top {
        places.push((*which, ((left_wide, y, inner, high(*w)), 1)));
        y += high(*w);
    }
    let mut x = 0.0;
    for (which, w) in &left {
        places.push((*which, ((x, top_high, wide(*which, *w), row), 2)));
        x += wide(*which, *w) + BETWEEN;
    }
    let (ix, iy, iw, ih) = interior.map_or(body, |(l, t, w, h)| (body.0 + l, body.1 + t, w, h));
    match inside.as_slice() {
        [(which, _)] => places.push((*which, ((ix, iy, iw, ih), 1))),
        [(first, _), (second, _)] => {
            places.push((*first, ((ix, iy, iw * 0.5, ih), 0)));
            places.push((*second, ((ix + iw * 0.5, iy, iw * 0.5, ih), 2)));
        }
        _ => {}
    }
    let mut x = left_wide + inner;
    for (which, w) in &right {
        places.push((*which, ((x + BETWEEN, top_high, wide(*which, *w), row), 0)));
        x += BETWEEN + wide(*which, *w);
    }
    let mut y = top_high + row;
    for (which, w) in &foot {
        places.push((*which, ((left_wide, y, inner, high(*w)), 1)));
        y += high(*w);
    }
    let find = |which: Which| places.iter().find(|p| p.0 == which).map(|p| p.1);
    Cell { size: (x, y), body, label: find(Which::Label), value: find(Which::Value) }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/data_graphic/styles/bar_styles/layout/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/engine/src/draw/data_graphic/styles/bar_styles/layout/kani_proofs.rs"]
mod kani_proofs;
