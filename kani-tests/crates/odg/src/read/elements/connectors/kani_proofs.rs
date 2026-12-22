//! Kani harnesses for the glue of a connector's end: the standard points by id beside a flip ([`glue_row_beside`]), the rows of a shape that
//! lists its own points ([`own_glue_row`]), and the place of a line's own point on the page ([`Place::page_share`] in the box of the line's two
//! ends, [`Boxed::Line`]).

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// [`Place::page_share`] of a line that is level or upright on the page, `$w` inches long, for every mirror and **every** point from its begin to its end: the share along the line is from -0.5 to
/// 0.5, exactly a half at either end, and 0 across it. `$sin` and `$cos` are the turn's, which a quarter turn has exactly. One harness for each turn and length.
macro_rules! a_point_of_a_quarter_turned_line {
    ($($name:ident: $sin:literal, $cos:literal, $w:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::stub(crate::read::elements::connectors::Place::sin_cos, turn)]
            fn $name() {
                set_turn($sin, $cos);
                let x: f64 = kani::any();
                kani::assume(x >= 0.0 && x <= $w);
                let got = a_line().page_share((x, 0.0), ($w, 0.0));
                assert!(got.is_some());
                if let Some((across, down)) = got {
                    let (along, beside) = if $sin == 0.0 { (across, down) } else { (down, across) };
                    assert!(along >= -0.5 && along <= 0.5);
                    assert!(beside == 0.0);
                    if x == 0.0 || x == $w {
                        assert!(along.abs() == 0.5);
                    }
                    kani::cover!(along == 0.0, "the middle of the line");
                    kani::cover!((along > 0.0) & (along < 0.5), "a point inside the line");
                }
            }
        )*
    };
}

a_point_of_a_quarter_turned_line! {
    a_point_of_a_level_line_is_within_half_the_box_of_its_middle: 0.0, 1.0, 3.0,
    a_point_of_an_upright_line_is_within_half_the_box_of_its_middle: 1.0, 0.0, 0.7,
    a_point_of_a_line_turned_half_round_is_within_half_the_box_of_its_middle: 0.0, -1.0, 1000.1,
    a_point_of_a_line_turned_three_quarters_is_within_half_the_box_of_its_middle: -1.0, 0.0, 0.0001,
}

/// [`Place::page_share`] of a line that is level or upright on the page, for every mirror, **every** length from a normal number up and every point from its begin to its end: the share along the
/// line is from -0.5 to 0.5. `$sin` and `$cos` are the turn's, which a quarter turn has exactly. (That either end is exactly a half is held at the lengths above: at every length it ran past the
/// solver's time.)
macro_rules! a_point_of_a_quarter_turned_line_of_any_length {
    ($($name:ident: $sin:literal, $cos:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::solver(kissat)]
            #[kani::stub(crate::read::elements::connectors::Place::sin_cos, turn)]
            fn $name() {
                set_turn($sin, $cos);
                let (w, x): (f64, f64) = (kani::any(), kani::any());
                kani::assume(w.is_finite() && w >= 2.0 * f64::MIN_POSITIVE && x >= 0.0 && x <= w);
                let got = a_line().page_share((x, 0.0), (w, 0.0)).map(|(across, down)| if $sin == 0.0 { across } else { down });
                assert!(got.is_some_and(|along| along >= -0.5 && along <= 0.5));
            }
        )*
    };
}

a_point_of_a_quarter_turned_line_of_any_length! {
    a_point_of_a_level_line_of_any_length_is_within_half_the_box_of_its_middle: 0.0, 1.0,
    a_point_of_an_upright_line_of_any_length_is_within_half_the_box_of_its_middle: 1.0, 0.0,
    a_point_of_a_line_of_any_length_turned_half_round_is_within_half_the_box_of_its_middle: 0.0, -1.0,
    a_point_of_a_line_of_any_length_turned_three_quarters_is_within_half_the_box_of_its_middle: -1.0, 0.0,
}

/// [`Place::page_share`] of a slanted line `$w` inches long, for every mirror and **every** point from its begin to its end: both shares are from -0.5 to 0.5, exactly a half at either end. One
/// harness for each turn and length.
macro_rules! a_point_of_a_slanted_line {
    ($($name:ident: $sin:literal, $cos:literal, $w:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::stub(crate::read::elements::connectors::Place::sin_cos, turn)]
            fn $name() {
                set_turn($sin, $cos);
                let x: f64 = kani::any();
                kani::assume(x >= 0.0 && x <= $w);
                let got = a_line().page_share((x, 0.0), ($w, 0.0));
                assert!(got.is_some());
                if let Some((across, down)) = got {
                    assert!(across >= -0.5 && across <= 0.5 && down >= -0.5 && down <= 0.5);
                    if x == 0.0 || x == $w {
                        assert!(across.abs() == 0.5 && down.abs() == 0.5);
                    }
                    kani::cover!((across == 0.0) & (down == 0.0), "the middle of the line");
                    kani::cover!((across > 0.0) & (across < 0.5), "a point inside the line");
                }
            }
        )*
    };
}

a_point_of_a_slanted_line! {
    a_point_of_a_line_at_thirty_degrees_is_within_half_the_box_of_its_middle: 0.49999999999999994, 0.8660254037844387, 3.0,
    a_point_of_a_line_at_a_hundred_and_thirty_five_degrees_is_within_half_the_box_of_its_middle: 0.7071067811865476, -0.7071067811865475, 0.7,
}

/// The sine and the cosine of the turn under proof, as bits: [`set_turn`] writes them and [`turn`] reads them.
static TURN: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// The rows a writer lists as a shape's own points are at most 4,096 (`write::geometry::MOST_GLUE_POINTS`). For **every** one of them the id written, the row four on, is below the ids the reader
/// takes ([`MOST_ID`]) and reads back as the row.
#[kani::proof]
fn every_row_a_writer_lists_has_an_id_the_reader_takes_and_reads_back() {
    let row: u32 = kani::any();
    kani::assume(row < 4096);
    let id = row + 4;
    assert!((id as usize) < MOST_ID);
    assert!(own_glue_row(id) == Some(row));
    kani::cover!(row == 4095, "the last row listed");
}

/// Makes `sin` and `cos` the turn [`turn`] gives.
pub(super) fn set_turn(sin: f64, cos: f64) {
    TURN[0].store(sin.to_bits(), Ordering::Relaxed);
    TURN[1].store(cos.to_bits(), Ordering::Relaxed);
}

/// In place of [`Place::sin_cos`], whose sine and cosine Kani gives as any two numbers from -1 to 1 (and not the same two at each call): the turn the harness chose.
#[expect(dead_code, reason = "the stub's stand-in for `Place::sin_cos`: only `kani::stub` names it")]
pub(super) fn turn(_: &Place) -> (f64, f64) {
    (f64::from_bits(TURN[0].load(Ordering::Relaxed)), f64::from_bits(TURN[1].load(Ordering::Relaxed)))
}

/// A line of the length `w` as its place on the page: its box is that of its two ends.
pub(super) fn a_line() -> Place {
    Place { angle: 0.0, flip: (kani::any(), kani::any()), boxed: Boxed::Line }
}

/// `glue_row_beside`, for **every** glue id and either flip: it is its own inverse (the writer uses it both ways, as `glue_id`, whose harness is the
/// writer's); it takes the four standard ids onto the four standard rows and every other id to itself, so no two ids name one row; beside no flip it is
/// `glue_row`, and beside one it keeps the side middles 1 and 3 where they are. It does not panic.
#[kani::proof]
fn a_glue_id_and_its_row_beside_a_flip_are_one_inverse_of_the_other() {
    let (id, other, flipped): (u32, u32, bool) = (kani::any(), kani::any(), kani::any());
    let row = glue_row_beside(id, flipped);
    assert!(glue_row_beside(row, flipped) == id);
    assert!((id <= 3) == (row <= 3));
    if id > 3 {
        assert!(row == id);
    }
    if other != id {
        assert!(glue_row_beside(other, flipped) != row);
    }
    if !flipped {
        assert!(row == glue_row(id));
    } else if id == 1 || id == 3 {
        assert!(row == id);
    }
    kani::cover!(!flipped & (id == 1) & (row == 3), "the right side's middle is row 3 with no flip");
    kani::cover!(flipped & (id == 2) & (row == 2), "the bottom beside a flip");
}

/// `own_glue_row`: for **every** glue id, a shape whose rows are its own glue points has row `id - 4` for an id of 4 or more, and no row for a standard point
/// (0 to 3); the writer's `row + 4` is its inverse for every row it can name. It does not panic.
#[kani::proof]
fn an_own_glue_point_is_its_row_four_on_and_a_standard_point_is_no_row() {
    let (id, row): (u32, u32) = (kani::any(), kani::any());
    match own_glue_row(id) {
        Some(r) => {
            assert!(id >= 4 && r == id - 4);
        }
        None => {
            assert!(id < 4);
        }
    }
    if let Some(named) = row.checked_add(4) {
        assert!(own_glue_row(named) == Some(row));
    }
    kani::cover!(own_glue_row(u32::MAX) == Some(u32::MAX - 4), "the last id");
}
