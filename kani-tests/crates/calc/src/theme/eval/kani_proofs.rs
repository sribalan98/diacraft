//! Kani proofs of the choices a theme call makes by numbers alone: the part whose lists answer ([`part_of_lists`], the choice of [`lists_part`]), the
//! entry a Quick Style matrix cell asks for ([`matrix_asks`], [`picked_by_style`]) and the colour a Quick Style colour number names
//! ([`quick_asks`], [`custom_row_of`], [`slot_of`]).
//!
//! **What is left to reading.** `lists_part` reads the numbers of each part of a document and hands them over in the parts' order, and the evaluator's
//! callers read a cell's number first and look a list up by the answer with `get`: a document and an evaluator hold maps and shared lists, out of the
//! solver's reach. The parts are proved for up to four, each with any numbers or none; a fifth finds the same five places remembered.

use super::*;

/// [`part_of_lists`] for `$n` parts of any numbers and a page that asks for any: a part is chosen; the flag is true exactly when no part holds the lists'
/// number, and then the first part stands in; otherwise the chosen part holds it, no part that holds it is preferred to it, and of its equals it is
/// the first. So a part that holds both the theme's number and the lists' wins over an earlier one that holds the lists' alone.
macro_rules! the_lists_part {
    ($name:ident, $n:literal) => {
        #[kani::proof]
        #[kani::unwind(6)]
        fn $name() {
            let mut parts = [PartNumbers { theme: None, colours: None, lists: None }; $n];
            for part in &mut parts {
                *part = numbers();
            }
            let wanted = numbers();
            let Some((at, missed)) = part_of_lists(parts.iter().copied().enumerate(), wanted) else {
                panic!("a document with a part has an answer");
            };
            assert!(at < $n);
            let mut held = false;
            for (i, part) in parts.iter().enumerate() {
                if is(part.lists, wanted.lists) {
                    held = true;
                    let (chosen, other) = (rank(parts[at], wanted), rank(*part, wanted));
                    assert!((chosen < other) | ((chosen == other) & (at <= i)));
                }
            }
            assert!(missed == !held);
            if missed {
                assert!(at == 0);
            } else {
                assert!(is(parts[at].lists, wanted.lists));
            }
            kani::cover!(missed & wanted.lists.is_none(), "a cell that holds no scheme's number");
            kani::cover!(missed & (parts[$n - 1].lists.is_some()) & wanted.lists.is_some(), "a number no part holds");
            kani::cover!(!missed & (at == $n - 1) & (rank(parts[at], wanted) == 0), "the last part, of the page's theme and colours");
            kani::cover!(
                !missed & (at == $n - 1) & (rank(parts[at], wanted) == 2) & (($n == 1) | is(parts[0].lists, wanted.lists)),
                "a set's copy of the page's theme, over an earlier part that holds the lists alone"
            );
        }
    };
}

the_lists_part!(the_lists_answer_from_the_one_part, 1);
the_lists_part!(the_lists_answer_from_the_part_of_the_pages_theme_first_of_two_parts, 2);
the_lists_part!(the_lists_answer_from_the_part_of_the_pages_theme_first_of_three_parts, 3);
the_lists_part!(the_lists_answer_from_the_part_of_the_pages_theme_first_of_four_parts, 4);

/// The seventeen slots a part's colour may name.
const SLOTS: [SchemeSlot; 17] = [
    SchemeSlot::Dk1,
    SchemeSlot::Lt1,
    SchemeSlot::Dk2,
    SchemeSlot::Lt2,
    SchemeSlot::Accent1,
    SchemeSlot::Accent2,
    SchemeSlot::Accent3,
    SchemeSlot::Accent4,
    SchemeSlot::Accent5,
    SchemeSlot::Accent6,
    SchemeSlot::Hlink,
    SchemeSlot::FolHlink,
    SchemeSlot::Bg1,
    SchemeSlot::Tx1,
    SchemeSlot::Bg2,
    SchemeSlot::Tx2,
    SchemeSlot::PhClr,
];

/// Any numbers, or none, for a part or for what a page asks.
fn numbers() -> PartNumbers {
    PartNumbers { theme: kani::any(), colours: kani::any(), lists: kani::any() }
}

/// Whether `held` is the number asked for: no number asked for is held by no part.
fn is(held: Option<u32>, asked: Option<u32>) -> bool {
    asked.is_some() & (held == asked)
}

/// The place of a part that holds the lists' number in the order the parts are preferred: the page's own theme first (its colour scheme's part, then
/// another that is no custom set's, then a set's), and then the parts of other themes (a set's last).
fn rank(part: PartNumbers, wanted: PartNumbers) -> u8 {
    match (is(part.theme, wanted.theme), part.colours == Some(65_535)) {
        (true, false) if is(part.colours, wanted.colours) => 0,
        (true, false) => 1,
        (true, true) => 2,
        (false, false) => 3,
        (false, true) => 4,
    }
}

/// No part, no answer, whatever the page asks for.
#[kani::proof]
fn the_lists_answer_from_no_part_only_where_there_is_none() {
    let none: [(usize, PartNumbers); 0] = [];
    assert!(part_of_lists(none.into_iter(), numbers()).is_none());
}

/// [`matrix_asks`] for **every** number and both states of the list: below 1 in size it is the root style; from 1 up to 100 the entry of
/// its whole part, so never 0; from 100 up to 104 a style of the variant, 0 to 3; any other names no entry. With no list every finite number but the
/// root's is unanswered, and one that is not finite names no entry.
#[kani::proof]
fn a_matrix_number_asks_for_the_root_an_entry_from_1_to_99_a_style_from_0_to_3_or_none() {
    let (m, no_list): (f64, bool) = kani::any();
    match matrix_asks(m, no_list) {
        None => {
            assert!(no_list & m.is_finite() & (m.abs() >= 1.0));
        }
        Some(Asked::Plain(Picked::Root)) => {
            assert!(m.abs() < 1.0);
        }
        Some(Asked::Plain(Picked::Number(n))) => {
            assert!(!no_list & (1..=99).contains(&n));
            assert!((n as f64 <= m) & (m < (n + 1) as f64));
        }
        Some(Asked::Style(place)) => {
            assert!(!no_list & (place < 4));
            assert!(((100 + place) as f64 <= m) & (m < (101 + place) as f64));
        }
        Some(Asked::Plain(Picked::Past)) => {
            assert!(!m.is_finite() | (!no_list & ((m <= -1.0) | (m >= 104.0))));
        }
    }
    kani::cover!((m == 99.5) & !no_list, "a fraction is cut");
    kani::cover!((m == 103.0) & !no_list, "the last style");
    kani::cover!((m == f64::MAX) & !no_list, "the largest number");
    kani::cover!((m == f64::INFINITY) & no_list, "an infinity and no list");
    kani::cover!((m == -0.5) & no_list, "the root style and no list");
}

/// [`picked_by_style`] for every number a style may hold, and none: an entry of that number, from 1 up, or no entry.
#[kani::proof]
fn a_styles_number_picks_an_entry_from_1_up_or_none() {
    let number: Option<u32> = kani::any();
    match picked_by_style(number) {
        Picked::Number(n) => {
            assert!((n >= 1) & (number.map(|k| k as usize) == Some(n)));
        }
        Picked::Past => {
            assert!((number == Some(0)) | number.is_none());
        }
        Picked::Root => panic!("a style never names the root style"),
    }
    kani::cover!(number == Some(u32::MAX), "the largest number");
    kani::cover!(number == Some(0), "0 names no entry");
}

/// [`quick_asks`] for **every** number: each colour it names is in its list, so no lookup misses. Its whole part 0 to 7 is a slot and the
/// place of a custom set's row, 8 the background, 100 to 106 and 200 to 206 a variant's colour 0 to 6, with and without the monotone step; any
/// other number, and one that is not finite, names none.
#[kani::proof]
fn a_quick_style_colour_number_names_a_colour_inside_its_list_or_none() {
    let number: f64 = kani::any();
    let from = |whole: usize| (number >= whole as f64) & (number < (whole + 1) as f64);
    match quick_asks(number) {
        Some(QuickNumber::Slot(n)) => {
            assert!((n < 8) & (n < CUSTOM_COLOUR_ROWS.len()));
            assert!(if n == 0 { number.abs() < 1.0 } else { from(n) });
        }
        Some(QuickNumber::Background) => {
            assert!(from(8) & (8 < CUSTOM_COLOUR_ROWS.len()));
        }
        Some(QuickNumber::Variant { k, monotone_step }) => {
            assert!(k < CUSTOM_VARIANT_ROWS.len());
            assert!(from(if monotone_step { 100 + k } else { 200 + k }));
        }
        None => {
            let between = |low: f64, high: f64| (number >= low) & (number < high);
            assert!(!number.is_finite() | (number <= -1.0) | between(9.0, 100.0) | between(107.0, 200.0) | (number >= 207.0));
        }
    }
    kani::cover!(number == 106.9, "the last colour of a variant, its fraction cut");
    kani::cover!(number == 206.0, "the last with no monotone step");
    kani::cover!(number == f64::NEG_INFINITY, "minus infinity");
}

/// The slot a name of the scheme stands for: `tx1`, `bg1`, `tx2` and `bg2` are the slots of `dk1`, `lt1`, `dk2` and `lt2`; any other is its own.
fn named(slot: SchemeSlot) -> SchemeSlot {
    match slot {
        SchemeSlot::Tx1 => SchemeSlot::Dk1,
        SchemeSlot::Bg1 => SchemeSlot::Lt1,
        SchemeSlot::Tx2 => SchemeSlot::Dk2,
        SchemeSlot::Bg2 => SchemeSlot::Lt2,
        other => other,
    }
}

/// [`custom_row_of`] and [`slot_of`] for every slot: a slot with a row in a custom set has a place in the list, and the Quick Style number of that place
/// names the slot it stands for, so a set and a part give one number the same role; an alias takes the row of its slot, or none with it;
/// the numbers 0 to 7 name eight slots, each with its row.
#[kani::proof]
fn a_slots_row_in_a_custom_set_is_in_the_list_and_is_its_quick_style_number() {
    let at: usize = kani::any();
    kani::assume(at < SLOTS.len());
    let slot = SLOTS[at];
    let row = custom_row_of(slot);
    if let Some(row) = row {
        assert!((row < 8) & (row < CUSTOM_COLOUR_ROWS.len()));
        assert!(slot_of(row) == named(slot));
    }
    assert!(row == custom_row_of(named(slot)));
    let n: usize = kani::any();
    kani::assume(n < 8);
    assert!(custom_row_of(slot_of(n)) == Some(n));
    kani::cover!(row == Some(7), "the last accent");
    kani::cover!(row.is_none() & (slot == SchemeSlot::PhClr), "the stand-in has no row");
    kani::cover!(row.is_none() & (slot == SchemeSlot::Tx2), "the alias of a slot with no row has none");
    kani::cover!((row == Some(0)) & (slot == SchemeSlot::Tx1), "an alias takes the row of the slot it names");
}
