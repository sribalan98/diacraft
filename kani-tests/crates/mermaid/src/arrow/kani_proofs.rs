//! The part of a link that bytes start with is inside them, and its line and its marks are the ones that are written.

use super::{Mark, Opening, Stroke, closing, opening};

fn at_end(byte: u8) -> Option<Mark> {
    match byte {
        b'>' => Some(Mark::Point),
        b'o' => Some(Mark::Circle),
        b'x' => Some(Mark::Cross),
        _ => None,
    }
}

/// A part of a link after its text: at least two of its line with a mark, or three with none, and the mark is its last byte.
#[kani::proof]
#[kani::unwind(10)]
fn the_end_of_a_solid_link_is_a_run_of_its_line_and_its_mark() {
    let bytes: [u8; 7] = kani::any();
    let is_thick: bool = kani::any();
    let (stroke, line) = if is_thick { (Stroke::Thick, b'=') } else { (Stroke::Normal, b'-') };
    let found = closing(&bytes, stroke);
    if let Some((mark, length)) = found {
        assert!(length >= 3 && length <= bytes.len());
        let run = length - usize::from(mark.is_some());
        let mut at = 0;
        while at < run {
            assert!(bytes[at] == line);
            at += 1;
        }
        if mark.is_some() {
            assert!(at_end(bytes[run]) == mark);
        } else {
            assert!(run == bytes.len() || (bytes[run] != line && at_end(bytes[run]).is_none()));
        }
    } else {
        let starts = bytes[0] == line && bytes[1] == line;
        assert!(!starts || (bytes[2] != line && at_end(bytes[2]).is_none()));
    }
    // Every condition is worked out before the first cover, which a branch would split (`docs/proofs.md`, "Traps": a cover that short-circuits).
    let (longest, shortest, none) = (found == Some((Some(Mark::Cross), 7)), found == Some((None, 3)), found.is_none());
    kani::cover!(longest, "the longest, with a mark");
    kani::cover!(shortest, "the shortest, with none");
    kani::cover!(none, "no link");
}

/// A dotted one: a dash or none, dots, a dash, and a mark or none.
#[kani::proof]
#[kani::unwind(10)]
fn the_end_of_a_dotted_link_has_its_dots_before_its_last_dash() {
    let bytes: [u8; 7] = kani::any();
    let found = closing(&bytes, Stroke::Dotted);
    if let Some((mark, length)) = found {
        assert!(length >= 2 && length <= bytes.len());
        let dash = length - usize::from(mark.is_some()) - 1;
        assert!(dash >= 1 && bytes[dash] == b'-' && bytes[dash - 1] == b'.');
        if mark.is_some() {
            assert!(at_end(bytes[dash + 1]) == mark);
        }
    }
    let (longest, shortest, none) = (found == Some((Some(Mark::Point), 7)), found == Some((None, 2)), found.is_none());
    kani::cover!(longest, "the longest");
    kani::cover!(shortest, "the shortest");
    kani::cover!(none, "no link");
}

/// The start of a link is inside the bytes, a mark where it begins is its first byte, and an invisible link is a run of at least three tildes with no mark.
#[kani::proof]
#[kani::unwind(10)]
fn a_link_starts_with_its_mark_and_is_inside_the_text() {
    let bytes: [u8; 7] = kani::any();
    let found = opening(&bytes);
    if let Some((part, length)) = found {
        assert!(length >= 2 && length <= bytes.len());
        let (stroke, begin) = match part {
            Opening::Whole { stroke, begin, .. } | Opening::BeforeText { stroke, begin } => (stroke, begin),
        };
        let wanted = match bytes[0] {
            b'<' => Some(Mark::Point),
            b'o' => Some(Mark::Circle),
            b'x' => Some(Mark::Cross),
            _ => None,
        };
        assert!(begin == wanted);
        let line = bytes[usize::from(begin.is_some())];
        assert!(
            line == if stroke == Stroke::Thick {
                b'='
            } else if stroke == Stroke::Invisible {
                b'~'
            } else {
                b'-'
            }
        );
        if stroke == Stroke::Invisible {
            assert!(begin.is_none() && length >= 3 && matches!(part, Opening::Whole { end: None, .. }));
        }
    }
    let circles = Opening::Whole { stroke: Stroke::Normal, begin: Some(Mark::Circle), end: Some(Mark::Circle) };
    let text = Opening::BeforeText { stroke: Stroke::Dotted, begin: None };
    let invisible = Opening::Whole { stroke: Stroke::Invisible, begin: None, end: None };
    let (both, starts_text, hidden, none) = (found == Some((circles, 4)), found == Some((text, 2)), found == Some((invisible, 7)), found.is_none());
    kani::cover!(both, "a mark at both ends");
    kani::cover!(starts_text, "the start of a text");
    kani::cover!(hidden, "an invisible link");
    kani::cover!(none, "no link");
}
