//! DiaCraft's reader of DOT, the graph language of Graphviz.
//!
//! [`read`] reads the first graph of a file into a [`Graph`]: its nodes and edges in the order the file mentions them, each with its attributes. [`look`] says what the attributes mean for
//! a drawing, in plain values: outlines, colours, paragraphs, paths. The crate knows nothing of DiaCraft's document, which the engine makes from them, and runs, opens and fetches nothing
//! a file names.
//!
//! **Files are hostile.** Every limit is a number in [`limits`], a file past one is refused in words that name it, and what cannot be kept is counted in [`Notes`]. Nothing here recurses
//! but the nesting of subgraphs, which has a limit, and each byte is looked at a bounded number of times.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "colour channels are clamped and colour sectors are whole"
)]

pub mod look;
pub mod notes;

mod arrow;
mod colour;
mod error;
mod font;
mod graph;
mod label;
mod lex;
mod limits;
mod parse;
mod port;
mod spline;
mod style;
mod value;

pub use arrow::wanted_base;
pub use error::{Error, ErrorKind};
pub use font::Font;
pub use graph::{Attributes, Cluster, Edge, Graph, Map, Node, Port, Value};
pub use label::{Align, Form, Label, Paragraph};
pub use limits::{MAX_EDGES, MAX_FILE_BYTES, MAX_LABEL_CHARS, MAX_NODES, MAX_POINTS, MAX_POINTS_EACH};
pub use notes::{CASES_KEPT, Noted, Notes};
pub use port::Compass;
pub use spline::Path;
pub use style::Dash;
pub use value::Point;

use error::Refusal;
use lex::{Charset, Lexer};
use limits::MAX_MEMORY;
use notes::class;
use parse::Parser;

/// Whether `bytes` start as a DOT graph does: after a byte order mark, white space and comments, with the word `strict`, `graph` or `digraph`.
pub fn sniff(bytes: &[u8]) -> bool {
    let first = Lexer::new(bytes, Charset::Utf8).next();
    first.is_ok_and(|(word, _)| ["strict", "graph", "digraph"].iter().any(|keyword| word.is(keyword)))
}

/// Reads the first graph of a file. `allowance` is how many bytes the file and what is kept of it may hold together.
///
/// # Errors
/// A refusal in words with the line it was met at: the file is no graph, breaks the grammar or passes a limit.
pub fn read(bytes: &[u8], allowance: usize) -> Result<Graph, Error> {
    if bytes.len() > MAX_FILE_BYTES {
        let words = format!("the file is too large: a graph's file may hold {MAX_FILE_BYTES} bytes");
        return Err(Error { kind: ErrorKind::TooLarge, line: 1, words });
    }
    let room = allowance.min(MAX_MEMORY).saturating_sub(bytes.len());
    let read_as = |charset| Parser::new(bytes, charset, room).and_then(Parser::graph).map_err(|refusal: Refusal| refusal.placed(bytes));
    if let Some(at) = bytes.iter().position(|byte| *byte == 0) {
        let words = "this is not a text file: it holds a NUL byte".to_owned();
        return Err(Refusal { kind: ErrorKind::NotDot, at, words }.placed(bytes));
    }
    let mut graph = read_as(Charset::Utf8)?;
    // The encoding is known only once the graph's last `charset` is, and its name is ASCII in each of them.
    let charset = graph.attributes.text("charset").map(str::to_owned);
    match charset.as_deref().map(named_charset) {
        None | Some(Some(Charset::Utf8)) => {}
        Some(Some(Charset::Latin1)) => {
            drop(graph);
            graph = read_as(Charset::Latin1)?;
        }
        Some(None) => graph.notes.add(class::VALUE_INVALID, &format!("charset={}", charset.unwrap_or_default())),
    }
    Ok(graph)
}

/// The encoding `name` names, `None` for one DiaCraft does not read: its file is read as UTF-8.
fn named_charset(name: &str) -> Option<Charset> {
    let is = |names: &[&str]| names.iter().any(|known| name.eq_ignore_ascii_case(known));
    if is(&["utf-8", "utf8"]) {
        Some(Charset::Utf8)
    } else if is(&["latin1", "latin-1", "l1", "iso-8859-1", "iso_8859-1", "iso8859-1", "iso-ir-100"]) {
        Some(Charset::Latin1)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/lib/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/dot/src/lib/kani_proofs.rs"]
mod kani_proofs;
