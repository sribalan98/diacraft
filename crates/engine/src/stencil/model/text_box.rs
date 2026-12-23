//! The shape the Text tool makes: a box of text on the page with no master (`docs/commands/text.md` for a vertical
//! one).
//!
//! No specification gives a text box's cells, so they are DiaCraft's own, taken from what files hold: a page shape with no master is common, nameless
//! and carries its style links. The box links to the root
//! style, so its text is the root's. It has the pose cells of a shape made from a master and the seven text-block cells a public page prints;
//! one rectangle `Geometry` with `FillPattern` and `LinePattern` 0 of its own lets it take a fill and a line
//! (`shape.format`). A vertical box holds `TextDirection` 1; its default size and
//! click offset are the reference's.

use std::sync::Arc;

use diacraft_doc::{Cell, Links, Section, Shape, ShapeType, Sheet, Text, TextPart};

use crate::stencil::{MasterSpec, More, Outline, SIDES, flagged_section, geometry, length, length_formula, plain, put};

/// The width of a text box made without a size, in inches.
const TEXT_BOX_WIDTH: f64 = 1.0;
/// The height of a text box made without a size, in inches.
pub(crate) const TEXT_BOX_HEIGHT: f64 = 0.25;

/// The size of a vertical text box made without one, (width, height) in inches (what one click with the reference's tool made).
const VERTICAL_TEXT_BOX_SIZE: (f64, f64) = (0.3194, 2.1111);

/// Where the middle of a vertical box goes from the click that makes it, in inches, right and up (a click at (4, 6) put the pin at
/// (3.8667, 6.1333)).
const VERTICAL_TEXT_BOX_FROM_CLICK: (f64, f64) = (-0.1333, 0.1333);

/// The size of a text box made without one, (width, height) in inches: 1 by 0.25 for a horizontal box, and for a vertical one the size the reference's
/// tool gives a click.
pub fn text_box_size(vertical: bool) -> (f64, f64) {
    if vertical { VERTICAL_TEXT_BOX_SIZE } else { (TEXT_BOX_WIDTH, TEXT_BOX_HEIGHT) }
}

/// Where the middle of a text box made by a click goes from the click, (right, up) in inches: on the click for a horizontal box, and off it for a
/// vertical one. A box a drag makes stands where it was dragged.
pub fn text_box_click_offset(vertical: bool) -> (f64, f64) {
    if vertical { VERTICAL_TEXT_BOX_FROM_CLICK } else { (0.0, 0.0) }
}

/// The seven cells of the text block for a block that is the whole shape, as prints their formulas: `TxtWidth` is `Width*1`, the pin the
/// middle of the shape, the local pin the middle of the block. `width` and `height` are the shape's, for the values the formulas give.
pub(crate) fn text_transform_cells(width: f64, height: f64) -> [(&'static str, Cell); 7] {
    [
        ("TxtPinX", length_formula("Width*0.5", width * 0.5)),
        ("TxtPinY", length_formula("Height*0.5", height * 0.5)),
        ("TxtLocPinX", length_formula("TxtWidth*0.5", width * 0.5)),
        ("TxtLocPinY", length_formula("TxtHeight*0.5", height * 0.5)),
        ("TxtWidth", length_formula("Width*1", width)),
        ("TxtHeight", length_formula("Height*1", height)),
        ("TxtAngle", plain(0.0)),
    ]
}

/// The `Geometry` section of a text box: the rectangle that fills the box, as the Rectangle master draws it.
pub(in crate::stencil) fn rectangle(width: f64, height: f64) -> Section {
    let spec = MasterSpec {
        identity: (0, 0),
        id: "text_box",
        name: "Text Box",
        width,
        height,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &[],
        more: &More::NONE,
    };
    // A polygon is one section; the fallback is an empty one that still fills, which `geometry` cannot give.
    geometry(&spec).into_iter().next().unwrap_or_else(|| flagged_section(0, true))
}

/// The `Connection` section of a box: the four middles of the sides.
pub(in crate::stencil) fn sides(id: &'static str, name: &'static str, width: f64, height: f64) -> Section {
    crate::stencil::connections(&MasterSpec {
        identity: (0, 0),
        id,
        name,
        width,
        height,
        outline: Outline::Polygon(&[]),
        points: &SIDES,
        more: &More::NONE,
    })
}

/// The shape `id`: a text box centred at (`x`, `y`) of the size `width` by `height`, holding `text` (none when it is empty), with its words running
/// down it when `vertical`. Lengths are in the page's drawing units; the caller has checked them.
pub(crate) fn text_box_shape(id: u32, (x, y): (f64, f64), (width, height): (f64, f64), text: &str, vertical: bool) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    let cells = &mut sheet.cells;
    put(cells, "PinX", length(x));
    put(cells, "PinY", length(y));
    put(cells, "Width", length(width));
    put(cells, "Height", length(height));
    put(cells, "LocPinX", length_formula("Width*0.5", width * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", height * 0.5));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    for (name, cell) in text_transform_cells(width, height) {
        put(cells, name, cell);
    }
    if vertical {
        put(cells, "TextDirection", plain(1.0));
    }
    // Nothing is painted until a fill or a line is chosen.
    put(cells, "FillPattern", plain(0.0));
    put(cells, "LinePattern", plain(0.0));
    sheet.sections.push(Arc::new(rectangle(width, height)));
    sheet.sections.push(Arc::new(sides("text_box", "Text Box", width, height)));
    let text = (!text.is_empty()).then(|| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text, ..Shape::new(id) }
}
