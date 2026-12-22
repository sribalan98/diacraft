//! Kani harnesses of the moves Column Settings sends ([`moves`]). A line is built with empty texts: [`moves`] reads only the lines' places.
//!
//! **Not proved here:** that the moves, applied in order as `DataSet::move_column` applies them, put the columns in the order of the lines (past 600
//! s at two lines with the order as a fixed array, out of memory with a `Vec`; the unit test `the_moves_sent_reach_every_order` checks all 24 orders
//! of four columns); `Line::width_typed` (out of memory over any part of a text of eight characters: it collects a `String` and parses it);
//! `rename_order` (names in a `Vec<String>` searched and put in lower case, out of reach at two names; its loop is a `for` over a bounded range).
//! Their unit tests, `a_width_is_taken_in_its_range_and_a_name_must_be_the_columns_own` and `two_columns_that_swap_their_names_get_them` among them,
//! hold them.

use diacraft_engine::doc::data_sets::{Column, ColumnType};

use super::{Line, moves};
use crate::panes::external_data::types_units::Typing;

macro_rules! moves_of {
    ($range:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $range() {
            let places: [usize; $n] = kani::any();
            let lines: Vec<Line> = places.iter().map(|&p| line(p)).collect();
            let moved = moves(&lines);
            assert!(moved.len() <= $n);
            for (i, &at) in moved.iter().enumerate() {
                assert!(at < $n);
                if let Some(before) = i.checked_sub(1).and_then(|b| moved.get(b)) {
                    assert!(*before < at);
                }
            }
            kani::cover!((places[0] == usize::MAX) & !moved.is_empty(), "a place past the last");
            kani::cover!(($n > 1) & (places[0] == places[$n - 1]), "two lines of one place");
        }
    };
}

// For a dialog of two columns and any places at all (two lines of one place, places past the last), no move is out of range and each line moves at
// most once, in the order of the lines. Three lines run out of memory: `moves` reads each line's place at a symbolic index of a `Vec` of large
// `Line`s, which the solver works over the whole buffer.
moves_of!(the_moves_of_any_places_stay_in_range_2, 2);

/// A line of the dialog whose column stood at `place` when the dialog opened.
fn line(place: usize) -> Line {
    Line {
        was: Column::new("", ""),
        place,
        name: String::new(),
        visible: true,
        width: String::new(),
        shown: Typing {
            kind: ColumnType::String,
            unit: None,
            duration: String::new(),
            currency: String::new(),
            calendar: 0,
            language: String::new(),
            hyperlink: false,
        },
        typing: None,
    }
}
