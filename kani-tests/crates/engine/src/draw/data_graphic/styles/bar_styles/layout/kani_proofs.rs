//! Kani harness of where a data bar's value stands round its drawing ([`arrange`]). The harness says its law; what was proved but not kept is
//! the last section of this file.
//!
//! Called: `arrange((f64, f64), Option<(f64, f64, f64, f64)>, bool, Option<Word>, Option<Word>) -> Cell`, `Side`, `Word` and `Cell`'s fields.

use super::{Side, Word, arrange};

macro_rules! the_words_stand_round_the_drawing {
    ($name:ident, $label:expr) => {
        #[kani::proof]
        #[kani::unwind(8)]
        fn $name() {
            let (drawn, high) = (pick([60.0, 0.0]), 20.0);
            let within: bool = kani::any();
            let (wide, interior) = if within { (drawn + 26.0, Some((drawn, 0.0, 26.0, high))) } else { (drawn, None) };
            let label = Word { side: $label, points: pick([8.0, 36.0]), lines: pick([1, 2]) };
            let (points, lines) = (pick([8.0, 36.0]), pick([1, 2]));
            let taller: bool = kani::any();
            for side in SIDES {
                let value = Word { side, points, lines };
                let cell = arrange((wide, high), interior, taller, Some(label), Some(value));
                assert_eq!(cell.label.is_some(), label.side != Side::Hidden);
                assert_eq!(cell.value.is_some(), side != Side::Hidden);
                assert!(inside(cell.size, cell.body));
                if let Some((frame, align)) = cell.label {
                    assert!(inside(cell.size, frame) & (align <= 2));
                }
                if let Some((frame, align)) = cell.value {
                    assert!(inside(cell.size, frame) & (align <= 2));
                }
                if let (Some((a, _)), Some((b, _))) = (cell.label, cell.value) {
                    let apart = (a.0 + a.2 <= b.0) | (b.0 + b.2 <= a.0) | (a.1 + a.3 <= b.1) | (b.1 + b.3 <= a.1);
                    assert!(apart);
                }
                kani::cover!(taller & within & (side == Side::Interior), "words inside a drawing that grows");
            }
        }
    };
}

// The label hidden, and the six places of the value walked one by one: a drawing that grows or not, its width 60 or 0 and height 20, alone or with 26
// units at its right for words inside (as the ratings give it), letters of 8 or 36 points on one or two lines. Then the label and the value are
// placed exactly when not hidden, the drawing, the label and the value lie inside the cell, exactly, with no allowance, and the label and the value
// do not overlap. An exact binary64 model over more picks (widths 60, 13.3 and 0, heights 20 and 7.7, 8, 10.5 and 36 points: 31,104 cases) finds no
// case short by any rounding. It is the one smaller retry of a first form that picked the value's place as well (any of six) and took more sizes:
// CBMC ran out of memory (20 GB) for a hidden label and for a label at the left, as the lists of words on each side then have a symbolic length.
the_words_stand_round_the_drawing!(a_hidden_label_leaves_the_value_inside_the_cell, Side::Hidden);

const SIDES: [Side; 6] = [Side::Hidden, Side::Left, Side::Right, Side::Top, Side::Bottom, Side::Interior];

/// One of `list`.
fn pick<T: Copy, const N: usize>(list: [T; N]) -> T {
    let at: usize = kani::any();
    kani::assume(at < N);
    list[at]
}

/// Whether the box `(left, top, width, height)` lies inside a cell of `size`.
fn inside(size: (f64, f64), (left, top, width, height): (f64, f64, f64, f64)) -> bool {
    (left >= 0.0) & (top >= 0.0) & (left + width <= size.0) & (top + height <= size.1)
}

// --- Not proved here ---

// **Proved but not kept:** the same law with the label at the left, right, top, bottom or inside (one harness each, the value at each of the six
// places): 304 s, 307 s, 255 s, 319 s and 329 s alone, over the 200 s a harness is kept at (`cargo xtask kani` gives each 300 s at `-j 4`). Their
// macro lines: `the_words_stand_round_the_drawing!(a_label_at_the_left_and_the_value_lie_inside_the_cell_apart, Side::Left)`, and likewise for
// `right`, `top`, `bottom` and `a_label_inside_and_the_value_lie_inside_the_cell_apart` with `Side::Interior`. The unit test
// `every_place_of_two_words_lies_inside_the_cell_and_apart` checks every pair of places at one size.
