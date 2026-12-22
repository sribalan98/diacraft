//! Where the items of a data graphic stand: the heights `pins` gives the members of a
//! stack, the order of the seven places across, and the term `plus` adds to a formula for an offset.
//!
//! The laws of `pins` compare its numbers, so the lengths are ones whose sums and halves a double holds exactly (whole steps of a power of two, far from its 53 bits): with
//! any lengths the code's sums are rounded, and an equality of rounded sums says nothing. The formulas are text the proofs do not read: `format!` makes an empty one (the
//! engine's precedent, `draw/find/replace/kani_proofs.rs`), since the formatter of numbers runs past 300 s; every number a pin gives is still worked out by the code.
use super::*;

macro_rules! stack_of {
    ($name:ident, $members:literal, $shape:expr, $item:expr) => {
        /// `pins` for a stack of members of any heights of their set, at every place up and down a shape of any height of its set: the first member is on top of the stack
        /// where the place puts it, and each next member stands under the one before and touches it.
        #[kani::proof]
        #[kani::stub(std::fmt::format, no_text)]
        #[kani::unwind(8)]
        fn $name() {
            let vertical = vertical();
            let height: f64 = $shape;
            let stack: [Boxed; $members] = core::array::from_fn(|n| Boxed { id: 2 + n as u32, width: 1.0, height: $item, offset: 0.0 });
            stands_as_one_box(height, vertical, &stack);
            kani::cover!(vertical == Vertical::Below, "below the shape");
            kani::cover!(vertical == Vertical::Middle, "the middle");
            kani::cover!(vertical == Vertical::Above, "above the shape");
            kani::cover!(stack[1].height > stack[0].height, "a taller member under a shorter one");
            kani::cover!(stack[0].height == 0.0, "a member of no height");
        }
    };
}

// Lengths on a grid: shapes up to almost 32 inches in eighths, items up to almost 8 inches in thirty-seconds.
stack_of!(a_stack_of_two_on_a_grid_stands_one_under_the_other, 2, on_grid(0.125), on_grid(0.03125));

// The smaller form, for three members, whose grid ran past 600 s, and for heights past the grid: lengths picked from short lists.
stack_of!(a_stack_of_two_of_picked_heights_stands_one_under_the_other, 2, picked(&SHAPE_HEIGHTS), picked(&ITEM_HEIGHTS));
stack_of!(a_stack_of_three_of_picked_heights_stands_one_under_the_other, 3, picked(&SHAPE_HEIGHTS), picked(&ITEM_HEIGHTS));

/// The heights of an item of a stack, for the smaller form.
const ITEM_HEIGHTS: [f64; 6] = [0.0, 0.25, 0.375, 1.0, 2.75, 63.984375];

/// The heights of a shape, for the smaller form.
const SHAPE_HEIGHTS: [f64; 3] = [0.0, 1.0, 1000.5];

#[expect(dead_code, reason = "the stub's stand-in for `std::fmt::format`: only `kani::stub` names it")]
fn no_text(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

/// What `format!` makes of a template with words of its own, as each of `plus`'s has (`+`, `-` and ` in`): a text that is not empty.
fn some_text(_: std::fmt::Arguments<'_>) -> String {
    String::from("x")
}

/// A number as a formula writes it: some digits. The law of `plus` does not read them.
fn some_digits(_: f64) -> String {
    String::from("1")
}

/// `plus` for **every** length, NaN, the infinities and both zeros included: it adds no term exactly for a length of 0 (a negative zero too), and a term for every
/// other, NaN included. The number's digits and the template's text are left to `number_text` and `format!` (stubbed by texts that are not empty).
#[kani::proof]
#[kani::stub(std::fmt::format, some_text)]
#[kani::stub(crate::stencil::number_text, some_digits)]
fn a_length_adds_no_term_exactly_when_it_is_0() {
    let length: f64 = kani::any();
    assert_eq!(plus(length).is_empty(), length == 0.0);
    kani::cover!((length == 0.0) & length.is_sign_negative(), "a negative zero");
    kani::cover!(length.is_nan(), "no number");
    kani::cover!(length < 0.0, "to the left");
    kani::cover!(length > 0.0, "to the right");
}

/// `pins` of a stack of one item at each of the seven places across, the item no wider than its shape, both widths **any** whole number of eighths of an inch up to
/// almost 32 inches: the centres run left to right in the order of the places, far left first. An item wider than its shape is not so (its Left centre stands right of
/// the Center one), which the cover shows: the order holds only for an item no wider than the shape.
#[kani::proof]
#[kani::stub(std::fmt::format, no_text)]
#[kani::unwind(8)]
fn the_places_across_run_left_to_right_for_an_item_no_wider_than_its_shape() {
    let (width, item) = (on_grid(0.125), on_grid(0.125));
    let stack = [Boxed { id: 2, width: item, height: 1.0, offset: 0.0 }];
    let mut xs = [0.0; 7];
    for (x, horizontal) in xs.iter_mut().zip(Horizontal::ALL) {
        let position = Position { horizontal, vertical: Vertical::Middle };
        let Some(((_, at), _)) = pins(1, (width, 1.0), position, &stack, 0, &Gap::NONE) else { panic!("a stack of one has its member") };
        *x = at;
    }
    if item <= width {
        for n in 1..xs.len() {
            assert!(xs[n - 1] <= xs[n]);
        }
    }
    kani::cover!((item > width) & (xs[2] > xs[3]), "an item wider than its shape: its Left centre right of the Center");
    kani::cover!((item == width) & (item > 0.0), "an item as wide as its shape");
}

/// A place up and down, picked by a symbolic index.
fn vertical() -> Vertical {
    let pick: usize = kani::any();
    kani::assume(pick < Vertical::ALL.len());
    Vertical::ALL[pick]
}

/// Any whole number of steps from 0 to 255 of `step`, a power of two.
fn on_grid(step: f64) -> f64 {
    f64::from(kani::any::<u8>()) * step
}

/// One of a few lengths, picked by a symbolic index: none, small, odd sixty-fourths and large.
fn picked(lengths: &[f64]) -> f64 {
    let pick: usize = kani::any();
    kani::assume(pick < lengths.len());
    lengths[pick]
}

/// The pins up of every member of `stack` at `vertical` on a shape `height` high, checked: the first member's top is the top of the stack where `up` puts it, each member
/// stands under the one before and touches it (the bottom of one is the top of the next), and there is no member past the last.
fn stands_as_one_box<const N: usize>(height: f64, vertical: Vertical, stack: &[Boxed; N]) {
    let position = Position { horizontal: Horizontal::FarRight, vertical };
    let mut ys = [0.0; N];
    for (index, y) in ys.iter_mut().enumerate() {
        let Some((_, (_, at))) = pins(1, (1.0, height), position, stack, index, &Gap::NONE) else { panic!("every member has its pins") };
        *y = at;
    }
    assert!(pins(1, (1.0, height), position, stack, N, &Gap::NONE).is_none());
    let (a, c) = up(vertical);
    let total: f64 = stack.iter().map(|m| m.height).sum();
    assert!(ys[0] + stack[0].height * 0.5 == height * a + total * c);
    for n in 1..N {
        assert!(ys[n - 1] - stack[n - 1].height * 0.5 == ys[n] + stack[n].height * 0.5);
    }
}
