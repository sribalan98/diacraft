//! The XML as it grows, with the elements it holds.

use std::fmt::Write as _;

use super::{Figure, Paint, Segment, StencilError};
use crate::limits::{MAX_STENCIL_BYTES, MAX_STENCIL_ELEMENTS};
use crate::write::number;

/// The XML as it grows, with the elements it holds.
#[derive(Default)]
pub(super) struct Xml {
    pub(super) text: String,
    elements: usize,
}

impl Xml {
    /// Adds `markup`, which holds `elements` more elements, within the budget.
    pub(super) fn add(&mut self, markup: std::fmt::Arguments<'_>, elements: usize) -> Result<(), StencilError> {
        // `write!` to a `String` does not fail.
        let _ = self.text.write_fmt(markup);
        self.elements = self.elements.saturating_add(elements);
        if self.text.len() > MAX_STENCIL_BYTES || self.elements > MAX_STENCIL_ELEMENTS {
            return Err(StencilError::TooLarge);
        }
        Ok(())
    }

    pub(super) fn figure(&mut self, figure: &Figure) -> Result<(), StencilError> {
        let n = number;
        match figure {
            Figure::Ellipse { x, y, w, h } => self.add(format_args!(r#"<ellipse x="{}" y="{}" w="{}" h="{}"/>"#, n(*x), n(*y), n(*w), n(*h)), 1),
            Figure::Path(segments) => {
                self.add(format_args!("<path>"), 1)?;
                for segment in segments {
                    match *segment {
                        Segment::Move { x, y } => self.add(format_args!(r#"<move x="{}" y="{}"/>"#, n(x), n(y)), 1)?,
                        Segment::Line { x, y } => self.add(format_args!(r#"<line x="{}" y="{}"/>"#, n(x), n(y)), 1)?,
                        Segment::Quad { x1, y1, x2, y2 } => {
                            self.add(format_args!(r#"<quad x1="{}" y1="{}" x2="{}" y2="{}"/>"#, n(x1), n(y1), n(x2), n(y2)), 1)?
                        }
                        Segment::Curve { x1, y1, x2, y2, x3, y3 } => self.add(
                            format_args!(r#"<curve x1="{}" y1="{}" x2="{}" y2="{}" x3="{}" y3="{}"/>"#, n(x1), n(y1), n(x2), n(y2), n(x3), n(y3)),
                            1,
                        )?,
                        Segment::Arc { rx, ry, rotation, large, sweep, x, y } => self.add(
                            format_args!(
                                r#"<arc rx="{}" ry="{}" x-axis-rotation="{}" large-arc-flag="{}" sweep-flag="{}" x="{}" y="{}"/>"#,
                                n(rx),
                                n(ry),
                                n(rotation),
                                u8::from(large),
                                u8::from(sweep),
                                n(x),
                                n(y)
                            ),
                            1,
                        )?,
                        Segment::Close => self.add(format_args!("<close/>"), 1)?,
                    }
                }
                self.add(format_args!("</path>"), 0)
            }
        }
    }

    pub(super) fn paint(&mut self, paint: Paint) -> Result<(), StencilError> {
        let tag = match paint {
            Paint::FillStroke => "<fillstroke/>",
            Paint::Fill => "<fill/>",
            Paint::Stroke => "<stroke/>",
        };
        self.add(format_args!("{tag}"), 1)
    }
}
