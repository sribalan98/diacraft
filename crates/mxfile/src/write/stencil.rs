//! An outline as an inline stencil that draw.io draws (S-W3): `<shape>` in the shape's box in px, its first drawn figure in
//! `background` when it is filled, the others in `foreground` each with its paint; and the style value, that XML percent-encoded, deflated raw and written as Base64.
//!
//! A stencil is held to the reader's budget (S-R16: [`MAX_STENCIL_BYTES`] of XML and [`MAX_STENCIL_ELEMENTS`](crate::limits::MAX_STENCIL_ELEMENTS) elements), counted while it is written, and to what the reader
//! builds of one (`MAX_FIGURES` figures and `MAX_STENCIL_ROWS` rows, counted as it counts them): past them it would draw the stand-in.

mod stencil_error;
mod xml;
pub use stencil_error::StencilError;
use xml::Xml;

use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::limits::MAX_STENCIL_BYTES;
use crate::model::{ARC_ROWS, MAX_FIGURES, MAX_STENCIL_ROWS, SIZE_RANGE};
use crate::write::file::deflate;
use crate::write::{encode_component, number};

/// One step of a path, in the stencil's px (the box's), y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    Move { x: f64, y: f64 },
    Line { x: f64, y: f64 },
    Quad { x1: f64, y1: f64, x2: f64, y2: f64 },
    Curve { x1: f64, y1: f64, x2: f64, y2: f64, x3: f64, y3: f64 },
    Arc { rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, x: f64, y: f64 },
    Close,
}

/// A figure of a part: a path of segments, or an ellipse in its box.
#[derive(Clone, Debug, PartialEq)]
pub enum Figure {
    Path(Vec<Segment>),
    Ellipse { x: f64, y: f64, w: f64, h: f64 },
}

/// How a part is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    FillStroke,
    Fill,
    Stroke,
}

/// A figure and how it is painted.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub figure: Figure,
    pub paint: Paint,
}

/// A stencil: the box its figures are drawn in, in px, and its parts in painting order.
#[derive(Clone, Debug, PartialEq)]
pub struct Stencil {
    pub width: f64,
    pub height: f64,
    pub parts: Vec<Part>,
}

/// Whether a figure draws anything: a path with a line or a curve after a `move` (the reader draws nothing before the first), or an ellipse with a size.
fn draws(figure: &Figure) -> bool {
    match figure {
        Figure::Path(segments) => {
            let mut after_move = segments.iter().skip_while(|s| !matches!(s, Segment::Move { .. }));
            after_move.any(|s| !matches!(s, Segment::Move { .. } | Segment::Close))
        }
        Figure::Ellipse { w, h, .. } => [w, h].into_iter().all(|side| side.is_finite() && *side > 0.0),
    }
}

/// The rows the reader builds of a figure at most, as it counts them.
fn rows(figure: &Figure) -> usize {
    match figure {
        Figure::Ellipse { .. } => 1,
        Figure::Path(segments) => segments.iter().fold(0usize, |n, segment| {
            n.saturating_add(match segment {
                Segment::Arc { .. } => ARC_ROWS as usize,
                Segment::Move { .. } | Segment::Line { .. } | Segment::Quad { .. } | Segment::Curve { .. } | Segment::Close => 1,
            })
        }),
    }
}

/// The stencil's XML (S-W3), for the tests and for the value. A part that draws nothing is left out.
pub fn stencil_xml(stencil: &Stencil) -> Result<String, StencilError> {
    let mut parts = stencil.parts.iter().filter(|part| draws(&part.figure)).peekable();
    // The first figure drawn goes in `background` when it is filled: it is the outline a shadow comes from.
    let filled = match parts.peek() {
        Some(first) => matches!(first.paint, Paint::Fill | Paint::FillStroke),
        None => return Err(StencilError::Empty),
    };
    // The reader takes a `w` and an `h` as they are written, two decimals at most: a box too small to be written as one draws nothing.
    for side in [stencil.width, stencil.height] {
        let written = number(side).parse::<f64>().unwrap_or(0.0);
        if written < *SIZE_RANGE.start() {
            return Err(StencilError::Empty);
        }
        if written > *SIZE_RANGE.end() {
            return Err(StencilError::TooLarge);
        }
    }
    // With the caps of S-R16 no stencil this writes reaches the rows' cap; the check holds it there should those caps grow.
    let (figures, built) = parts.clone().fold((0usize, 0usize), |(n, total), part| (n.saturating_add(1), total.saturating_add(rows(&part.figure))));
    if figures > MAX_FIGURES || built > MAX_STENCIL_ROWS {
        return Err(StencilError::TooLarge);
    }
    let mut xml = Xml::default();
    xml.add(
        format_args!(
            r#"<shape name="DiaCraft" w="{}" h="{}" aspect="variable" strokewidth="inherit">"#,
            number(stencil.width),
            number(stencil.height)
        ),
        1,
    )?;
    if filled && let Some(first) = parts.next() {
        xml.add(format_args!("<background>"), 1)?;
        xml.figure(&first.figure)?;
        xml.add(format_args!("</background><foreground>"), 1)?;
        xml.paint(first.paint)?;
    } else {
        xml.add(format_args!("<foreground>"), 1)?;
    }
    for part in parts {
        xml.figure(&part.figure)?;
        xml.paint(part.paint)?;
    }
    xml.add(format_args!("</foreground></shape>"), 0)?;
    Ok(xml.text)
}

/// The whole style value: `stencil(<Base64 of raw DEFLATE of the percent-encoded XML>)`, padding kept (S-R14 forward, as a compressed page).
pub fn stencil_value(stencil: &Stencil) -> Result<String, StencilError> {
    let xml = stencil_xml(stencil)?;
    // Percent-encoding makes at most three bytes of each.
    let encoded = encode_component(&xml, MAX_STENCIL_BYTES.saturating_mul(3)).map_err(|_| StencilError::TooLarge)?;
    let packed = deflate(encoded.as_bytes()).ok_or(StencilError::TooLarge)?;
    Ok(format!("stencil({})", STANDARD.encode(&packed)))
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/mxfile/src/write/stencil/kani_k7.rs"]
mod kani_k7;
