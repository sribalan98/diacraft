//! Test-only reads of the shapes a walk of the obstacles reaches.

use super::{Found, HiddenLayers, Reader, ShapeRef, walk};

/// Every two-dimensional shape a walk of the obstacles reaches from the top-level shape `top`, read here with the rest (no facts given, no work charged), in document order.
pub(crate) fn candidates_of(reader: &Reader<'_>, top: &ShapeRef, layers: &HiddenLayers, budget: &mut usize) -> Found {
    walk(reader, top, None, layers, &|_| true, budget, None)
}
