//! The header of a flowchart: the line that says what the diagram is and which way it runs.

/// The words a flowchart starts with.
const WORDS: [&[u8]; 3] = [b"flowchart", b"graph", b"flowchart-elk"];

/// Most characters of the name of another type of diagram.
const WORD_CHARS: usize = 40;

/// The way a flowchart runs: where the node a link leads to stands from the one it leaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    TopToBottom,
    BottomToTop,
    LeftToRight,
    RightToLeft,
}

/// What the first line of a diagram is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Header {
    /// A flowchart's, with the byte its statements start at.
    Flowchart { direction: Direction, rest: usize },
    /// A line that starts with a flowchart's word and is no header.
    Broken,
    /// The header of another type of diagram, by its name.
    Other(String),
    /// No diagram's.
    Missing,
}

impl Direction {
    /// The direction `word` names, in upper case.
    pub(crate) fn named(word: &[u8]) -> Option<Direction> {
        match word {
            b"TB" | b"TD" => Some(Direction::TopToBottom),
            b"BT" => Some(Direction::BottomToTop),
            b"LR" => Some(Direction::LeftToRight),
            b"RL" => Some(Direction::RightToLeft),
            _ => None,
        }
    }
}

/// What `line` is, the first line that is neither blank nor taken away before the parse.
pub(crate) fn of(line: &str) -> Header {
    if let Some((direction, rest)) = flowchart(line.as_bytes()) {
        return Header::Flowchart { direction, rest };
    }
    let start = line.trim_start();
    let word = start.get(..start.find(|c: char| !c.is_alphanumeric() && c != '-').unwrap_or(start.len())).unwrap_or_default();
    if word.is_empty() || word.starts_with('-') {
        Header::Missing
    } else if WORDS.iter().any(|known| word.as_bytes().eq_ignore_ascii_case(known)) {
        Header::Broken
    } else {
        Header::Other(word.chars().take(WORD_CHARS).collect())
    }
}

/// The first byte from `at` on that is no space and no tab.
fn past_blanks(line: &[u8], mut at: usize) -> usize {
    while matches!(line.get(at), Some(b' ' | b'\t')) {
        at = at.saturating_add(1);
    }
    at
}

/// The length of the flowchart's word at `at`: 0 for another word.
fn word_length(line: &[u8], at: usize) -> usize {
    let start = line.get(at..).unwrap_or_default();
    let is_whole = |word: &&&[u8]| start.starts_with(word) && matches!(start.get(word.len()), None | Some(b' ' | b'\t'));
    WORDS.iter().find(is_whole).map_or(0, |word| word.len())
}

/// The direction of the flowchart whose header `line` is, and the byte its statements start at. `None` for a line that is no header.
fn flowchart(line: &[u8]) -> Option<(Direction, usize)> {
    let word = past_blanks(line, 0);
    let after = word.checked_add(word_length(line, word)).filter(|after| *after > word)?;
    let at = past_blanks(line, after);
    if at == line.len() {
        return Some((Direction::TopToBottom, at));
    }
    let end = at.checked_add(2)?;
    let direction = Direction::named(line.get(at..end)?)?;
    let next = past_blanks(line, end);
    match line.get(next) {
        None => Some((direction, next)),
        Some(b';') => Some((direction, next.saturating_add(1))),
        Some(_) => None,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/header/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mermaid/src/header/kani_proofs.rs"]
mod kani_proofs;
