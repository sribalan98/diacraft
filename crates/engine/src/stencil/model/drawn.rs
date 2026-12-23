//! The shape a drawing tool makes: Rectangle, Ellipse, Line, Freeform, Arc and Pencil (`draw/pen`).
//!
//! The rule is `docs/commands/draw.md` ours; no specification gives the cells of a shape a tool draws: a drawn shape is a shape with no
//! master, as a text box is (`text_box.rs` says why), holding its own cells; a path of one open segment of the Line, Arc, Pencil or Freeform tool is
//! a 1-D shape ([`drawn_line_shape`], `draw/pen/oned.rs`), and every other one has a box ([`drawn_shape`]). Its cells follow
//! linked to the root style, as the shapes of files are and
//! (a closed shape takes the default fill; an open one has line only).

use std::sync::Arc;

use diacraft_doc::{Cell, Links, Section, Shape, ShapeType, Sheet};

use crate::stencil::{length, length_formula, plain, put, text_box};

/// The frame of a drawn shape and what it holds besides its path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DrawnFrame {
    /// The middle of the box on the page.
    pub pin: (f64, f64),
    pub width: f64,
    pub height: f64,
    /// Whether the shape has the four middles of its sides as connection points.
    pub sides: bool,
}

/// What every drawn shape is linked to: the root style, and no cell of fill or line of its own.
fn linked_to_the_root_style() -> Sheet {
    Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() }
}

/// The 1-D shape `id` with the cells of its frame (`draw/pen/oned.rs`) and the path `path`: no text block cells, no connection points, no `ObjType`.
pub(crate) fn drawn_line_shape(id: u32, frame: Vec<(&'static str, Cell)>, path: Section) -> Shape {
    let mut sheet = linked_to_the_root_style();
    for (name, cell) in frame {
        put(&mut sheet.cells, name, cell);
    }
    sheet.push_section(Arc::new(path));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The shape `id` with the frame `frame` and the path `path`.
pub(crate) fn drawn_shape(id: u32, frame: &DrawnFrame, path: Section) -> Shape {
    let (width, height) = (frame.width, frame.height);
    let mut sheet = linked_to_the_root_style();
    let cells = &mut sheet.cells;
    put(cells, "PinX", length(frame.pin.0));
    put(cells, "PinY", length(frame.pin.1));
    put(cells, "Width", length(width));
    put(cells, "Height", length(height));
    put(cells, "LocPinX", length_formula("Width*0.5", width * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", height * 0.5));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    for (name, cell) in crate::stencil::text_transform_cells(width, height) {
        put(cells, name, cell);
    }
    sheet.sections.push(Arc::new(path));
    if frame.sides {
        sheet.sections.push(Arc::new(text_box::sides("text_box", "Text Box", width, height)));
    }
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}
