//! The cells of a selection, as the engine maps a selection to them, and what every writer of them shares: the escaping of a
//! value, the numbers, the style strings and the percent-encoding of a URI component. [`crate::write_file`] writes the cells, as a file or as the one model
//! (`mxGraphModel`) a copy puts on the clipboard.
//!
//! It writes only what it is given (a box in px, a style's keys, a label, a link, a connector's ends and points), the inverse of the reader's
//! mapping, as the reader reads it. Every value is escaped for an attribute, and the characters XML cannot hold are left out.
//! Every number is finite, rounded to a hundredth of a px, a share to four decimals. A style's keys never hold `;` or `=`, and its values never `;`, so a style
//! reads back as it was written (S-R1, W-R10).
//!
//! **Budgets.** At most [`MAX_CELLS`] cells; a URI component at most the bytes the caller gives, measured before it is held. A write past either is refused, with what was
//! passed.

use crate::read::decode::keep_char;

/// The most cells one write takes (the root and the layer not counted): the model's most shapes on a page, less the two cells the writer adds, which the reader counts with them.
pub const MAX_CELLS: usize = diacraft_doc::MAX_SHAPES_PER_PAGE - 2;

/// Why a write was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// More cells than [`MAX_CELLS`].
    TooManyCells(usize),
    /// The text would pass the cap of bytes it was given.
    TooLarge(usize),
}

/// What a cell is and where.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A shape: its box in px from its parent's origin, before its `rotation`.
    Vertex { x: f64, y: f64, width: f64, height: f64 },
    /// A connector: its free ends (`sourcePoint`, `targetPoint`), its waypoints, and the cells its ends are glued to.
    Edge { source: Option<String>, target: Option<String>, source_point: Point, target_point: Point, points: Vec<Point> },
    /// A connector's label cell, a child of the edge that is not connected to: its relative geometry's `x` (-1 to 1 along the route) and `y` (px beside it), the
    /// offset in px, and the box's `width` and `height` in px, written when they are not 0 (W-R11).
    Label { x: f64, y: f64, offset: Point, size: Point },
    /// A figure on a connector (backwards): a child of the edge placed as a label cell is, and otherwise a shape as any other.
    Figure { x: f64, y: f64, offset: Point, size: Point },
    /// The front cell of a group: a child at the group's corner, of the group's size, that is not connected to.
    Front { width: f64, height: f64 },
}

/// One cell of the model.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// Its id: any text, unique in the model; `0` and `1` are the root's and the layer's.
    pub id: String,
    /// The id of its parent: `1` for a cell on the layer, else a group's.
    pub parent: String,
    /// Its label, plain text: a line feed is a line break.
    pub label: String,
    /// Its style's keys and values, in order.
    pub style: Vec<(&'static str, String)>,
    /// A link, which a wrapper carries.
    pub link: Option<String>,
    pub shape: Shape,
}

/// A point in px, x right and y down from the origin of the cell's parent.
pub type Point = (f64, f64);

impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WriteError::TooManyCells(n) => write!(f, "a diagram holds at most {MAX_CELLS} shapes, and this one would hold {n}"),
            WriteError::TooLarge(cap) => write!(f, "the diagram would be larger than the {} MiB a copy holds", cap / (1024 * 1024)),
        }
    }
}

impl std::error::Error for WriteError {}

/// The bytes [`escape`] writes for `value`, found without writing them: what a cap on an attribute is held to (the reader counts an attribute as it is written).
pub(crate) fn escaped_len(value: &str) -> usize {
    value.chars().fold(0usize, |bytes, c| {
        bytes.saturating_add(match c {
            '&' => 5,
            '<' | '>' => 4,
            '"' => 6,
            '\n' | '\r' | '\t' => 5,
            c if keep_char(c) => c.len_utf8(),
            _ => 0,
        })
    })
}

/// `value` escaped for an attribute in double quotes, the characters XML cannot hold left out.
pub(crate) fn escape(out: &mut String, value: &str) {
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#xa;"),
            '\r' => out.push_str("&#xd;"),
            '\t' => out.push_str("&#x9;"),
            c if keep_char(c) => out.push(c),
            _ => {}
        }
    }
}

/// `n` px as the model writes it: rounded to a hundredth, with no trailing zeros, and 0 for a number that is none.
pub fn number(n: f64) -> String {
    decimals(n, 100.0, 2)
}

/// `n` as a share of 1 (a place on a box, S-W2; a page's scale; a label's place along its path): rounded to four decimals, with no trailing zeros, and 0 for a number that is none.
pub fn share(n: f64) -> String {
    decimals(n, 10_000.0, 4)
}

/// `n` rounded to `places` decimals, `scale` being ten to that power. A number that is not finite, or so large that rounding it makes it infinite, is 0: nothing
/// but a finite number is ever written.
fn decimals(n: f64, scale: f64, places: usize) -> String {
    let rounded = (n * scale).round() / scale;
    // No negative zero.
    if !rounded.is_finite() || rounded == 0.0 {
        return "0".to_owned();
    }
    let text = format!("{rounded:.places$}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.to_owned()
}

/// The style string of `keys`: `key=value;` each. A key with `;` or `=`, and a value with `;` (or either with a character XML cannot hold), is written without it. A
/// value keeps its `=`, so that Base64 keeps its padding (W-R10).
pub fn style(keys: &[(&'static str, String)]) -> String {
    let mut out = String::new();
    for (key, value) in keys {
        out.extend(key.chars().filter(|c| !matches!(c, ';' | '=') && keep_char(*c)));
        if !value.is_empty() {
            out.push('=');
            out.extend(value.chars().filter(|c| *c != ';' && keep_char(*c)));
        }
        out.push(';');
    }
    out
}

/// `text` as JavaScript's `encodeURIComponent` writes it: every byte of its UTF-8 as `%XX` in upper case but those of `A-Z a-z 0-9 - _ . ! ~ * ' ( )`;
/// refused when it would pass `max_bytes`, before it is held.
pub fn encode_component(text: &str, max_bytes: usize) -> Result<String, WriteError> {
    let escaped = text.bytes().filter(|b| !unreserved(*b)).count();
    let size = text.len().saturating_add(escaped.saturating_mul(2));
    if size > max_bytes {
        return Err(WriteError::TooLarge(max_bytes));
    }
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(size);
    for b in text.bytes() {
        if unreserved(b) {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.push(char::from(HEX.get(usize::from(b >> 4)).copied().unwrap_or(b'0')));
            out.push(char::from(HEX.get(usize::from(b & 0x0F)).copied().unwrap_or(b'0')));
        }
    }
    Ok(out)
}

/// The bytes `encodeURIComponent` leaves as they are.
fn unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/write/selection/tests.rs"]
mod tests;
