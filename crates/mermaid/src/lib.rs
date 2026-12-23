//! DiaCraft's reader of Mermaid flowcharts.
//!
//! [`read`] reads a flowchart's text into a [`Flowchart`]: its nodes and links in the order the text makes them, with their labels, outlines, marks and styles as plain values. The text holds
//! no positions. The crate knows nothing of DiaCraft's document, which the engine makes from what it reads, and it runs, opens and fetches nothing the text names.
//!
//! **Text is hostile.** Every limit is a number in [`limits`], and a text past one is refused in words that name it. What is read and not kept is counted in [`Notes`]. Nothing recurses, and
//! each byte is looked at a bounded number of times.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod notes;

mod arrow;
mod chart;
mod cursor;
mod draft;
mod error;
mod header;
mod ident;
mod label;
mod limits;
mod metadata;
mod outline;
mod parse;
mod preface;
mod style;

pub use arrow::{Mark, Stroke};
pub use chart::{Flowchart, Link, Node};
pub use error::{Error, ErrorKind};
pub use header::Direction;
pub use limits::{MAX_FILE_BYTES, MAX_LABEL_CHARS, MAX_LINKS, MAX_NODES};
pub use notes::{CASES_KEPT, Noted, Notes};
pub use outline::Outline;
pub use style::{Paint, Style};

use error::Refusal;
use header::Header;
use parse::Parser;
use preface::{Preface, Source};

/// Whether `text` has a flowchart's header: after a byte order mark, front matter, directives, comments and blank lines, a line that says `flowchart`, `graph` or
/// `flowchart-elk`, with a direction or with nothing.
pub fn has_header(text: &str) -> bool {
    let mut preface = Preface::new(text);
    while let Ok(Some((line, _))) = preface.next_line() {
        if !line.trim().is_empty() {
            return matches!(header::of(line), Header::Flowchart { .. });
        }
    }
    false
}

/// Reads the flowchart `bytes` hold.
///
/// # Errors
/// A refusal in words: the text is no flowchart, is outside the syntax the reader takes, or passes a limit.
pub fn read(bytes: &[u8]) -> Result<Flowchart, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        let words = format!("it is larger than the {} KiB a flowchart may hold", MAX_FILE_BYTES / 1024);
        return Err(Error { kind: ErrorKind::TooLarge, line: None, words });
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Error { kind: ErrorKind::NotText, line: None, words: "it is not UTF-8 text".to_owned() })?;
    let source = Source::of(text)?;
    let (direction, at) = match header::of(source.first_line()) {
        Header::Flowchart { direction, rest } => (direction, rest),
        Header::Broken => {
            let words = "the header is flowchart or graph, then TB, TD, BT, LR or RL or nothing, and then the end of the line";
            return Err(source.placed(Refusal::syntax(0, words)));
        }
        Header::Other(word) => {
            return Err(Error { kind: ErrorKind::OtherDiagram(word), line: None, words: "only flowcharts are read".to_owned() });
        }
        Header::Missing => {
            let words = "it does not start with flowchart or graph".to_owned();
            return Err(Error { kind: ErrorKind::NotAFlowchart, line: None, words });
        }
    };
    let mut draft = Parser::new(&source.text, at).chart().map_err(|refusal| source.placed(refusal))?;
    source.count(&mut draft.notes);
    Ok(draft.finish(direction))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/lib/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mermaid/src/lib/kani_proofs.rs"]
mod kani_proofs;
