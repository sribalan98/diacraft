//! Which kind of element a shape is in the file.

use diacraft_doc::{Shape, ShapeType};

/// Whether the shape is a segment: a one-dimensional shape that is written as a line or a connector between its two ends. One that holds shapes of its own is written as a group, whose entry in DiaCraft's
/// document file keeps its ends.
pub(crate) fn is_segment(shape: &Shape) -> bool {
    shape.children.is_empty() && shape.sheet.cell("BeginX").is_some()
}

/// Whether the shape is a group of the file, a `draw:g`: one that says so, and one of any other type that holds shapes, whose type its entry in DiaCraft's document file keeps.
pub(crate) fn is_group(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group || !shape.children.is_empty()
}
