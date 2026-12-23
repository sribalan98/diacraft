//! The marks that join two nodes: the stroke of a link and what stands at its ends.

/// How the line of a link is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stroke {
    #[default]
    Normal,
    Thick,
    Dotted,
    /// Not drawn. The link still counts for the layout.
    Invisible,
}

/// What stands at an end of a link.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Point,
    Circle,
    Cross,
}

/// The first part of a link, as it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Opening {
    /// A whole link: `-->`, `x--x`, `~~~`.
    Whole { stroke: Stroke, begin: Option<Mark>, end: Option<Mark> },
    /// The part before a text: `--`, `<==`, `-.`.
    BeforeText { stroke: Stroke, begin: Option<Mark> },
}

/// A part of a link after its text: the mark at its end, and how many bytes it is long.
pub(crate) type Closing = (Option<Mark>, usize);

impl Mark {
    /// The mark the byte `byte` draws at the end of a link.
    fn at_end(byte: Option<&u8>) -> Option<Mark> {
        match byte {
            Some(b'>') => Some(Mark::Point),
            Some(b'o') => Some(Mark::Circle),
            Some(b'x') => Some(Mark::Cross),
            _ => None,
        }
    }

    /// The mark it draws where a link begins.
    fn at_begin(byte: Option<&u8>) -> Option<Mark> {
        if byte == Some(&b'<') { Some(Mark::Point) } else { Mark::at_end(byte).filter(|mark| *mark != Mark::Point) }
    }
}

/// How many of `byte` stand in `bytes` from `at` on.
fn run(bytes: &[u8], at: usize, byte: u8) -> usize {
    bytes.get(at..).unwrap_or_default().iter().take_while(|one| **one == byte).count()
}

/// The end of a link of dashes or equals signs at the start of `bytes`: a run of two with a mark, or of three or more with one or none. The run's length says over how many ranks the link
/// goes, which the layout has no use for.
fn solid_closing(bytes: &[u8], line: u8) -> Option<Closing> {
    let length = run(bytes, 0, line);
    let mark = Mark::at_end(bytes.get(length));
    match (mark, length) {
        (_, 0 | 1) | (None, 2) => None,
        (Some(_), _) => Some((mark, length.saturating_add(1))),
        (None, _) => Some((None, length)),
    }
}

/// The end of a dotted link at the start of `bytes`: `.-`, `.->`, `-.-x`.
fn dotted_closing(bytes: &[u8]) -> Option<Closing> {
    let from = run(bytes, 0, b'-').min(1);
    let dots = run(bytes, from, b'.');
    let dash = from.saturating_add(dots);
    if dots == 0 || bytes.get(dash) != Some(&b'-') {
        return None;
    }
    let end = dash.saturating_add(1);
    let mark = Mark::at_end(bytes.get(end));
    Some((mark, end.saturating_add(usize::from(mark.is_some()))))
}

/// The part of a link of `stroke` after its text, where `bytes` start with one.
pub(crate) fn closing(bytes: &[u8], stroke: Stroke) -> Option<Closing> {
    match stroke {
        Stroke::Normal => solid_closing(bytes, b'-'),
        Stroke::Thick => solid_closing(bytes, b'='),
        Stroke::Dotted => dotted_closing(bytes),
        Stroke::Invisible => None,
    }
}

/// The part of a link that `bytes` start with, and how many bytes it is long. `None` when they start with none.
pub(crate) fn opening(bytes: &[u8]) -> Option<(Opening, usize)> {
    let tildes = run(bytes, 0, b'~');
    if tildes >= 3 {
        return Some((Opening::Whole { stroke: Stroke::Invisible, begin: None, end: None }, tildes));
    }
    let begin = Mark::at_begin(bytes.first());
    let from = usize::from(begin.is_some());
    let line = bytes.get(from..)?;
    let stroke = match line {
        [b'-', b'-', ..] => Stroke::Normal,
        [b'=', b'=', ..] => Stroke::Thick,
        [b'-', b'.', ..] => Stroke::Dotted,
        _ => return None,
    };
    let (opening, length) = match closing(line, stroke) {
        Some((end, length)) => (Opening::Whole { stroke, begin, end }, length),
        None => (Opening::BeforeText { stroke, begin }, 2),
    };
    Some((opening, from.saturating_add(length)))
}

/// Whether the two ends of a link go together: no mark at the beginning, or the same one at both ends.
pub(crate) fn agree(begin: Option<Mark>, end: Option<Mark>) -> bool {
    begin.is_none() || begin == end
}

/// The place in `text` where the part of a link of `stroke` after its text starts, with that part. `None` when a line end or a quote comes first. Each byte is looked at a few times at most: a
/// run that is no part of a link is passed as a whole.
pub(crate) fn find_closing(text: &str, stroke: Stroke) -> Option<(usize, Closing)> {
    let line = if stroke == Stroke::Thick { b'=' } else { b'-' };
    let bytes = text.as_bytes();
    let mut at = 0;
    while let Some(byte) = bytes.get(at) {
        let passed = match byte {
            b'\n' | b'"' => return None,
            byte if *byte == line || (stroke == Stroke::Dotted && *byte == b'.') => {
                if let Some(closing) = closing(bytes.get(at..)?, stroke) {
                    return Some((at, closing));
                }
                run(bytes, at, *byte)
            }
            _ => 1,
        };
        at = at.saturating_add(passed);
    }
    None
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/arrow/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mermaid/src/arrow/kani_proofs.rs"]
mod kani_proofs;
