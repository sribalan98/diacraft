//! The thirteen choices at the top of Home > Line > Arrows: each is a line with both its ends and sets the begin end and the end end in one `format.shape`.
//!
//! The pairs are DiaCraft's own, by the line end numbers, and a row's caption joins the names of the two ends as `line_ends::NAMES` gives them
//! (`No begin, Triangle end`). A row is marked while every shape selected has both numbers (`pickers::is_current`). The sizes of the ends stay as they are.

use diacraft_i18n::n_;

use super::spec::{Ctl, Sample, c, i};
use crate::window::icons::Base;

/// One choice: its place from 1, the line end numbers it sets at the begin and at the end, and its caption.
macro_rules! pair {
    ($place:literal, $begin:literal, $end:literal, $label:expr) => {
        c(concat!("ArrowPair", $place), i(Base::PenLine))
            .g($label)
            .cmd_with("format.shape", concat!("{\"begin_arrow\":", $begin, ",\"end_arrow\":", $end, "}"))
            .sample(Sample::Ends { begin: $begin, end: $end })
    };
}

/// How many choices the menu has.
pub(super) const ROWS: usize = 13;

pub(super) const ITEMS: &[Ctl] = &[
    pair!(1, 0, 0, n_!("No begin, no end")),
    pair!(2, 0, 3, n_!("No begin, Open head end")),
    pair!(3, 3, 0, n_!("Open head begin, no end")),
    pair!(4, 3, 3, n_!("Open head begin, Open head end")),
    pair!(5, 0, 4, n_!("No begin, Triangle end")),
    pair!(6, 4, 0, n_!("Triangle begin, no end")),
    pair!(7, 4, 4, n_!("Triangle begin, Triangle end")),
    pair!(8, 0, 13, n_!("No begin, Long triangle end")),
    pair!(9, 13, 0, n_!("Long triangle begin, no end")),
    pair!(10, 13, 13, n_!("Long triangle begin, Long triangle end")),
    pair!(11, 10, 4, n_!("Disc begin, Triangle end")),
    pair!(12, 10, 10, n_!("Disc begin, Disc end")),
    pair!(13, 22, 4, n_!("Long diamond, hollow begin, Triangle end")),
];

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/arrow_pairs/tests.rs"]
mod tests;
