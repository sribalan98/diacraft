//! A header is a flowchart's word, a direction or nothing, and the end of the line, and no other line is one.

use super::{Direction, flowchart};

fn is_blank(byte: u8) -> bool {
    byte == b' ' || byte == b'\t'
}

/// The header of `graph` and the bytes after it, by the words of the rule: a blank, two letters that name a direction, blanks, and the end of the line or a `;`.
fn wanted(after: &[u8; 5]) -> Option<(Direction, usize)> {
    let mut at = 0;
    while at < after.len() && is_blank(after[at]) {
        at += 1;
    }
    if at == after.len() {
        return Some((Direction::TopToBottom, 5 + at));
    }
    if at == 0 || at + 2 > after.len() {
        return None;
    }
    let direction = match (after[at], after[at + 1]) {
        (b'T', b'B' | b'D') => Direction::TopToBottom,
        (b'B', b'T') => Direction::BottomToTop,
        (b'L', b'R') => Direction::LeftToRight,
        (b'R', b'L') => Direction::RightToLeft,
        _ => return None,
    };
    let mut end = at + 2;
    while end < after.len() && is_blank(after[end]) {
        end += 1;
    }
    if end == after.len() {
        Some((direction, 5 + end))
    } else if after[end] == b';' {
        Some((direction, 5 + end + 1))
    } else {
        None
    }
}

/// Whatever stands after `graph`, the line is a header when the rule says so and never otherwise: `graph of`, `graphite` and `graph LRx` are none.
#[kani::proof]
#[kani::unwind(15)]
fn what_stands_after_the_word_decides() {
    let after: [u8; 5] = kani::any();
    let line = [b'g', b'r', b'a', b'p', b'h', after[0], after[1], after[2], after[3], after[4]];
    let found = flowchart(&line);
    assert_eq!(found, wanted(&after));
    // Every condition is worked out before the first cover, which a branch would split (`docs/proofs.md`, "Traps": a cover that short-circuits).
    let (to_the_end, before_statements, none) =
        (found == Some((Direction::LeftToRight, 10)), found == Some((Direction::RightToLeft, 9)), found.is_none());
    kani::cover!(to_the_end, "a direction up to the end");
    kani::cover!(before_statements, "statements after it");
    kani::cover!(none, "no header");
}

/// Any line is passed without a panic, and the statements of a header start inside it.
#[kani::proof]
#[kani::unwind(15)]
fn the_statements_start_inside_the_line() {
    let line: [u8; 11] = kani::any();
    let found = flowchart(&line);
    let rest = found.map_or(0, |(_, rest)| rest);
    assert!(found.is_none() | ((rest >= 5) & (rest <= line.len())));
    let (whole, part) = (rest == 11, (rest > 0) & (rest < 11));
    kani::cover!(whole, "the whole line");
    kani::cover!(part, "a part of it");
}
