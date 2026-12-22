//! The selection writer: cells, as the engine maps a selection to them, written as the XML of one model (`mxGraphModel`, its root cell `0` and its layer `1` first) and percent-encoded as a URI component, the text a copy puts on the clipboard.
//!
//! It writes only what it is given (a box in px, a style's keys, a label, a link, a connector's ends and points), the inverse of the reader's
//! mapping, as the reader reads it. Every value is escaped for an attribute, and the characters XML cannot hold are left out.
//! Every number is finite, rounded to a hundredth of a px, a share to four decimals. A style's keys never hold `;` or `=`, and its values never `;`, so a style
//! reads back as it was written (S-R1, W-R10). The writer of whole files ([`crate::write_file`]) shares its cell, escaping, numbers and style strings.
//!
//! **Budgets.** At most [`MAX_CELLS`] cells; the XML and its encoding each at most the bytes the caller gives, checked as they grow, so that nothing past the
//! cap is ever held. A write past either is refused, with what was passed.

mod capped;

use capped::Capped;

use std::fmt::Write as _;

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

/// The XML of the model of `cells`, at most `max_bytes` bytes.
pub fn write_model(cells: &[Cell], max_bytes: usize) -> Result<String, WriteError> {
    if cells.len() > MAX_CELLS {
        return Err(WriteError::TooManyCells(cells.len()));
    }
    let mut text = Capped { out: String::new(), cap: max_bytes };
    text.out.push_str(r#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>"#);
    for cell in cells {
        write_cell(&mut text.out, cell);
        text.check()?;
    }
    text.out.push_str("</root></mxGraphModel>");
    text.check()?;
    Ok(text.out)
}

fn write_cell(out: &mut String, cell: &Cell) {
    let wrapped = cell.link.is_some();
    if let Some(link) = &cell.link {
        out.push_str("<UserObject label=\"");
        escape(out, &cell.label);
        out.push_str("\" link=\"");
        escape(out, link);
        out.push_str("\" id=\"");
        escape(out, &cell.id);
        out.push_str("\"><mxCell");
    } else {
        out.push_str("<mxCell id=\"");
        escape(out, &cell.id);
        out.push_str("\" value=\"");
        escape(out, &cell.label);
        out.push('"');
    }
    out.push_str(" style=\"");
    escape(out, &style(&cell.style));
    out.push('"');
    match &cell.shape {
        Shape::Vertex { x, y, width, height } => {
            // `write!` to a `String` does not fail.
            let _ = write!(
                out,
                r#" vertex="1" parent="{}"><mxGeometry x="{}" y="{}" width="{}" height="{}" as="geometry"/></mxCell>"#,
                attr(&cell.parent),
                number(*x),
                number(*y),
                number(width.max(0.0)),
                number(height.max(0.0))
            );
        }
        Shape::Edge { source, target, source_point, target_point, points } => {
            let _ = write!(out, r#" edge="1" parent="{}""#, attr(&cell.parent));
            for (name, end) in [("source", source), ("target", target)] {
                if let Some(end) = end {
                    let _ = write!(out, r#" {name}="{}""#, attr(end));
                }
            }
            out.push_str(r#"><mxGeometry relative="1" as="geometry">"#);
            for (point, name) in [(source_point, "sourcePoint"), (target_point, "targetPoint")] {
                let _ = write!(out, r#"<mxPoint x="{}" y="{}" as="{name}"/>"#, number(point.0), number(point.1));
            }
            if !points.is_empty() {
                out.push_str(r#"<Array as="points">"#);
                for (x, y) in points {
                    let _ = write!(out, r#"<mxPoint x="{}" y="{}"/>"#, number(*x), number(*y));
                }
                out.push_str("</Array>");
            }
            out.push_str("</mxGeometry></mxCell>");
        }
        Shape::Label { x, y, offset, size } => {
            let _ = write!(out, r#" vertex="1" connectable="0" parent="{}"><mxGeometry"#, attr(&cell.parent));
            // The place along the path is a share of its length, the distance from it a length.
            let at = (share(*x), number(*y));
            if at.0 != "0" || at.1 != "0" {
                let _ = write!(out, r#" x="{}" y="{}""#, at.0, at.1);
            }
            for (name, value) in [("width", size.0), ("height", size.1)] {
                let value = number(value.max(0.0));
                if value != "0" {
                    let _ = write!(out, r#" {name}="{value}""#);
                }
            }
            out.push_str(r#" relative="1" as="geometry">"#);
            if number(offset.0) != "0" || number(offset.1) != "0" {
                let _ = write!(out, r#"<mxPoint x="{}" y="{}" as="offset"/>"#, number(offset.0), number(offset.1));
            }
            out.push_str("</mxGeometry></mxCell>");
        }
    }
    if wrapped {
        out.push_str("</UserObject>");
    }
}

/// `value` escaped for an attribute.
fn attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    escape(&mut out, value);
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
