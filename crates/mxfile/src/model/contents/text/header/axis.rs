//! One side of a box as an axis of the header's strip: how long the strip is along it and where on it the strip lies.

use diacraft_doc::{Cell as ModelCell, Value, round9};

use super::super::pin_cell;
use crate::error::DrawioError;
use crate::model::passes::kit::Forms;

/// Where the strip lies on one side of the box: along all of it, at its low end or at its high end.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Span {
    Whole,
    Low,
    High,
}

/// One side of the box as an axis, from its lower left corner: the name of its cell, its length and where the strip lies on it, `thick` the strip's thickness.
#[derive(Clone, Copy)]
pub(super) struct Axis {
    pub(super) name: &'static str,
    pub(super) length: f64,
    pub(super) thick: f64,
    pub(super) span: Span,
}

impl Axis {
    /// The strip's length along the axis.
    pub(super) fn strip(self) -> f64 {
        if self.span == Span::Whole { self.length } else { self.thick }
    }

    /// The strip's length along the axis as a formula's text.
    pub(super) fn formula(self) -> String {
        if self.span == Span::Whole { self.name.to_owned() } else { Value::number9(self.thick).text().to_owned() }
    }

    /// The strip's length along the axis as a cell.
    pub(super) fn size(self, forms: &mut Forms<'_>) -> Result<ModelCell, DrawioError> {
        if self.span == Span::Whole { forms.length(self.name, self.length) } else { Ok(ModelCell::inches(self.thick)) }
    }

    /// The cell of the place `share` (0, a half or 1) of the way along the strip from its low end.
    pub(super) fn place(self, forms: &mut Forms<'_>, share: f64) -> Result<ModelCell, DrawioError> {
        match self.span {
            Span::Whole => pin_cell(forms, self.name, share, self.length),
            Span::Low => Ok(ModelCell::inches(round9(self.thick * share))),
            Span::High => {
                let back = round9(self.thick * (1.0 - share));
                if back == 0.0 {
                    forms.length(self.name, self.length)
                } else {
                    forms.length(&format!("{}-{}", self.name, Value::number9(back).text()), round9(self.length - back))
                }
            }
        }
    }
}
