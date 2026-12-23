//! The items of a drawing made into ShapeSheet shapes on one page: paper inches, y up, the origin at the bottom left of the viewport.
//! Every cell that says how a shape looks is written on the shape itself, so that the drawing it is put in, whatever its styles and its
//! theme, shows what the SVG showed.

mod cells;
mod geometry;
mod paint;
mod pose;
mod text;

pub use super::values::PX_PER_IN;

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Links, Section, Shape, ShapeList, ShapeType, Sheet, alt_text};
use kurbo::{Affine, Point};

use super::error::{Note, NoteKind, ReadError};
use super::scene::{Alt, Axes, GroupItem, Item, ShapeItem};
use cells::Maker;
pub(super) use pose::Pose;

/// Every shape is linked to the root style, as the shapes of every reader are: a cell nobody writes reads the same default in each.
const ROOT_LINKS: Links = Links { line: Some(0), fill: Some(0), text: Some(0) };

/// A shape made, with the corners of its frame on the page.
struct Built {
    shape: Shape,
    corners: [Point; 4],
}

/// The maker of the shapes of one page, from items in the pixels of a viewport (y down, [`PX_PER_IN`] to the page's inch): what the shapes share while they are made.
pub struct Builder<'n> {
    /// From viewport pixels to page inches.
    to_page: Affine,
    next: u32,
    cells: Maker,
    /// What was drawn differently.
    notes: &'n mut Vec<Note>,
}

impl<'n> Builder<'n> {
    /// The maker for a viewport `height` pixels high, whose bottom is the bottom of the page. What it draws differently is counted in `notes`.
    pub fn new(height: f64, notes: &'n mut Vec<Note>) -> Builder<'n> {
        let to_page = Affine::new([1.0 / PX_PER_IN, 0.0, 0.0, -1.0 / PX_PER_IN, 0.0, height / PX_PER_IN]);
        Builder { to_page, next: 1, cells: Maker::default(), notes }
    }

    /// The shape of `item`, where the item is on the page.
    ///
    /// # Errors
    /// [`ReadError::TooLarge`] when no shape id is left.
    pub fn make(&mut self, item: Item) -> Result<Shape, ReadError> {
        self.build(item).map(|built| built.shape)
    }

    /// Counts something drawn differently.
    pub fn note(&mut self, kind: NoteKind) {
        super::walk::count(self.notes, kind);
    }

    /// The id of the next shape, which is taken: for a shape the caller makes itself among this maker's.
    ///
    /// # Errors
    /// [`ReadError::TooLarge`] when none is left.
    pub fn id(&mut self) -> Result<u32, ReadError> {
        let id = self.next;
        self.next = self.next.checked_add(1).ok_or(ReadError::TooLarge { what: "shapes", limit: u64::from(u32::MAX) })?;
        Ok(id)
    }

    fn build(&mut self, item: Item) -> Result<Built, ReadError> {
        match item {
            Item::Shape(s) => self.shape(*s),
            Item::Text(t) => self.label(*t),
            Item::Group(g) => self.group(*g),
        }
    }

    /// The cells of a frame.
    pub(super) fn frame(&mut self, sheet: &mut Sheet, pose: Pose) {
        let cells = &mut sheet.cells;
        cells.put("PinX", Cell::inches(settled(pose.pin.x)));
        cells.put("PinY", Cell::inches(settled(pose.pin.y)));
        cells.put("Width", Cell::inches(pose.width));
        cells.put("Height", Cell::inches(pose.height));
        cells.put("LocPinX", self.cells.formula("Width*0.5", pose.width * 0.5));
        cells.put("LocPinY", self.cells.formula("Height*0.5", pose.height * 0.5));
        cells.put("Angle", Cell::angle(pose.angle));
        for flat in ["FlipX", "FlipY"] {
            cells.put(flat, Cell::number(0.0));
        }
    }

    /// The alt text of an element, as the two `User` rows.
    fn alt(sheet: &mut Sheet, alt: &Alt) {
        let rows: Vec<_> = [(alt_text::TITLE_ROW, &alt.title), (alt_text::DESCRIPTION_ROW, &alt.description)]
            .into_iter()
            .filter_map(|(name, text)| Some(Arc::new(alt_text::standard_row(name, text.as_deref()?))))
            .collect();
        if rows.is_empty() {
            return;
        }
        let mut section = Section::new(alt_text::SECTION, None);
        for row in rows {
            section.rows.push(row);
        }
        sheet.sections.push(Arc::new(section));
    }

    /// A shape made of its sheet.
    pub(super) fn finish(id: u32, mut sheet: Sheet, alt: &Alt) -> Shape {
        Self::alt(&mut sheet, alt);
        sheet.fit_string_units();
        Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
    }

    fn shape(&mut self, item: ShapeItem) -> Result<Built, ReadError> {
        let id = self.id()?;
        let mut sheet = Sheet { links: ROOT_LINKS, ..Sheet::default() };
        let pose = match item.ellipse {
            Some(ellipse) => geometry::ellipse(self, &mut sheet, ellipse, &item.paint),
            None => geometry::path(self, &mut sheet, &item),
        };
        paint::write(self, &mut sheet, &item.paint, pose);
        let shape = Self::finish(id, sheet, &item.alt);
        Ok(Built { shape, corners: pose.corners() })
    }

    /// A group around its members: its frame is upright and holds the members' frames, and each member is placed in it.
    fn group(&mut self, item: GroupItem) -> Result<Built, ReadError> {
        let id = self.id()?;
        let mut members = Vec::with_capacity(item.items.len());
        for member in item.items {
            members.push(self.build(member)?);
        }
        let bounds = members
            .iter()
            .flat_map(|m| m.corners)
            .fold(None, |r: Option<kurbo::Rect>, p| Some(r.map_or(kurbo::Rect::from_points(p, p), |r| r.union_pt(p))))
            .unwrap_or(kurbo::Rect::ZERO);
        let (width, height) = (settled(bounds.width()), settled(bounds.height()));
        let pose = Pose { width, height, pin: bounds.center(), angle: 0.0 };
        let mut sheet = Sheet { links: ROOT_LINKS, ..Sheet::default() };
        self.frame(&mut sheet, pose);
        let shapes: Vec<Arc<Shape>> = members
            .into_iter()
            .map(|m| {
                let mut shape = m.shape;
                let inner = Arc::make_mut(&mut shape.sheet);
                for (name, off) in [("PinX", bounds.x0), ("PinY", bounds.y0)] {
                    let at = inner.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
                    inner.cells.put(name, Cell::inches(settled(at - off)));
                }
                Arc::new(shape)
            })
            .collect();
        let mut shape = Self::finish(id, sheet, &item.alt);
        shape.kind = ShapeType::Group;
        shape.children = ShapeList::from_vec(shapes);
        Ok(Built { shape, corners: pose.corners() })
    }
}

/// The document of the items of a viewport `size` pixels wide and high, and the ids of the shapes at the top of its page.
pub(super) fn document(items: Vec<Item>, size: (f64, f64), notes: &mut Vec<Note>) -> Result<(Document, Vec<u32>), ReadError> {
    let mut builder = Builder::new(size.1, notes);
    let top = items.into_iter().map(|item| builder.make(item).map(Arc::new)).collect::<Result<Vec<_>, _>>()?;
    document_of(top, size)
}

/// A document whose one page holds the shapes `top`, the back one first, for a viewport `size` pixels wide and high, and the ids of those shapes.
///
/// # Errors
/// [`ReadError::Empty`] when the document takes no page.
pub fn document_of(top: Vec<Arc<Shape>>, size: (f64, f64)) -> Result<(Document, Vec<u32>), ReadError> {
    let mut doc = Document::empty();
    if let Some(root) = Document::new_blank().styles.get(0) {
        doc.styles.push(Arc::clone(root));
    }
    let page = doc.add_page(None).map_err(|_| ReadError::Empty)?;
    let ids = top.iter().map(|s| s.id).collect();
    if let Some(slot) = doc.pages.iter().position(|p| p.id == page).and_then(|at| doc.pages.get_mut(at)) {
        let page = Arc::make_mut(slot);
        let mut sheet = Sheet::clone(&page.sheet);
        sheet.cells.put("PageWidth", Cell::inches(size.0 / PX_PER_IN));
        sheet.cells.put("PageHeight", Cell::inches(size.1 / PX_PER_IN));
        page.sheet = Arc::new(sheet);
        page.shapes = ShapeList::from_vec(top);
    }
    Ok((doc, ids))
}

/// An angle held in (-π/2, π/2] by half turns.
fn half(angle: f64) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    if angle > FRAC_PI_2 + 1.0e-12 {
        angle - PI
    } else if angle <= -FRAC_PI_2 + 1.0e-12 {
        angle + PI
    } else {
        angle
    }
}

/// The angle a shape of `axes` is turned by on the page (counter-clockwise), in (-π, π]. A mirrored frame is turned the half turn that is
/// nearest to upright, and its mirroring is in the outline.
pub(super) fn turn(axes: Axes) -> f64 {
    let angle = (-axes.x.y).atan2(axes.x.x);
    let angle = if axes.mirrored { half(angle) } else { angle };
    // A half turn read from a negative zero is the same turn as the positive one.
    let angle = if angle <= -std::f64::consts::PI + 1.0e-12 { std::f64::consts::PI } else { angle };
    if angle.abs() < 1.0e-9 || !angle.is_finite() { 0.0 } else { angle }
}

/// `n`, with zero for what is zero but for rounding.
fn settled(n: f64) -> f64 {
    if n.abs() < 1.0e-10 { 0.0 } else { n }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/build/tests.rs"]
mod tests;
