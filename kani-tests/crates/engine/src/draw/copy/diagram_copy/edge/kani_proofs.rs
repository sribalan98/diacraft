//! Whether a section of a one-dimensional group is a polygon.
use diacraft_geom::kurbo::Vec2;

use super::*;

macro_rules! polygon_harnesses {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            /// `has_polygon` for **every** section of this many steps, each a move, a line, a close, a curve of either kind or an arc: true exactly when a close comes after two lines
            /// or more since the last move (a curve or an arc between them neither counts nor starts again), so never for a section with no close.
            #[kani::proof]
            #[kani::unwind(7)]
            fn $name() {
                let kinds: [u8; $n] = kani::any();
                let steps: [Step; $n] = kinds.map(step);
                let got = has_polygon(&steps);
                assert!(got == closes_after_two_lines(&kinds));
                if !kinds.iter().any(|&k| k == 2) {
                    assert!(!got);
                }
                kani::cover!(got, "a polygon");
                kani::cover!(!got & kinds.iter().any(|&k| k == 2), "a close that is no polygon");
            }
        )*
    };
}

polygon_harnesses! {
    a_section_of_four_steps_is_a_polygon_when_a_close_follows_two_lines_since_the_last_move: 4,
    a_section_of_five_steps_is_a_polygon_when_a_close_follows_two_lines_since_the_last_move: 5,
}

/// A step of each kind: a move, a line, a close, the two curves and an arc.
fn step(kind: u8) -> Step {
    match kind {
        0 => Step::Move(Point::ORIGIN),
        1 => Step::Line(Point::ORIGIN),
        2 => Step::Close,
        3 => Step::Quad(Point::ORIGIN, Point::ORIGIN),
        4 => Step::Cubic(Point::ORIGIN, Point::ORIGIN, Point::ORIGIN),
        _ => Step::Arc { to: Point::ORIGIN, radii: Vec2::ZERO, rotation: 0.0, sweep: 0.0 },
    }
}

/// Whether some close in `kinds` comes after two lines or more since the last move before it (or the start): the rule, read close by close.
fn closes_after_two_lines(kinds: &[u8]) -> bool {
    (0..kinds.len()).any(|at| {
        kinds[at] == 2 && {
            let from = (0..at).rev().find(|&i| kinds[i] == 0).map_or(0, |i| i + 1);
            (from..at).filter(|&i| kinds[i] == 1).count() >= 2
        }
    })
}
