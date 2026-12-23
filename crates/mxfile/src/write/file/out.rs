//! A text of XML as it grows, within the caps: the file's, or one page's model.

use std::io::Write as _;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_container::inflate::ratio_exceeded;
use flate2::Compression;
use flate2::write::DeflateEncoder;

use super::{FileCell, FileLimits, FileWriteError, Names, Page, json_string, wrapper};
use crate::error::shown;
use crate::limits::{MAX_RATIO, RATIO_FLOOR};
use crate::report::NAME_CHARS;
use crate::write::{Point, Shape, encode_component, escape, escaped_len, number, share, style};

/// A text of XML as it grows, within the caps: the file's, or one page's model.
pub(super) struct Out<'a> {
    pub(super) text: String,
    pub(super) limits: &'a FileLimits,
    /// The page being written, as a sentence names it. Empty outside a page.
    page: String,
    /// Where the page's text began, while a page's caps are held.
    start: Option<usize>,
    elements: usize,
    items: usize,
}

impl<'a> Out<'a> {
    pub(super) fn new(limits: &'a FileLimits) -> Self {
        Out { text: String::new(), limits, page: String::new(), start: None, elements: 0, items: 0 }
    }

    /// The caps of a page hold from here.
    fn begin_page(&mut self, name: &str) {
        self.page = shown(name, NAME_CHARS);
        self.start = Some(self.text.len());
        (self.elements, self.items) = (0, 0);
    }

    fn end_page(&mut self) {
        self.page.clear();
        self.start = None;
    }

    /// The caps as the text stands, with `more` bytes about to be added.
    fn fits(&self, more: usize) -> Result<(), FileWriteError> {
        let size = self.text.len().saturating_add(more);
        if let Some(start) = self.start {
            if size.saturating_sub(start) > self.limits.max_page_bytes {
                return Err(FileWriteError::PageTooLarge { page: self.page.clone(), cap: self.limits.max_page_bytes });
            }
            let too_many = [(self.elements, self.limits.max_page_elements), (self.items, self.limits.max_page_items)];
            if let Some((_, cap)) = too_many.into_iter().find(|(count, cap)| count > cap) {
                return Err(FileWriteError::TooManyElements { page: self.page.clone(), cap });
            }
        }
        if size > self.limits.max_file_bytes {
            return Err(FileWriteError::FileTooLarge { cap: self.limits.max_file_bytes });
        }
        Ok(())
    }

    /// Markup that is not an element or an attribute.
    pub(super) fn raw(&mut self, markup: &str) -> Result<(), FileWriteError> {
        self.fits(markup.len())?;
        self.text.push_str(markup);
        Ok(())
    }

    /// `<name`, one element and one item.
    pub(super) fn open(&mut self, name: &str) -> Result<(), FileWriteError> {
        self.elements = self.elements.saturating_add(1);
        self.items = self.items.saturating_add(1);
        self.raw("<")?;
        self.raw(name)
    }

    /// ` name="value"`: measured as it will be written, and refused before it is held.
    pub(super) fn attr(&mut self, name: &str, value: &str) -> Result<(), FileWriteError> {
        let length = escaped_len(value);
        if length > self.limits.max_attr_bytes || name.len() > self.limits.max_attr_bytes {
            return Err(FileWriteError::AttributeTooLarge { page: self.page.clone(), cap: self.limits.max_attr_bytes });
        }
        self.items = self.items.saturating_add(1);
        self.fits(name.len().saturating_add(length).saturating_add(4))?;
        self.text.push(' ');
        self.text.push_str(name);
        self.text.push_str("=\"");
        escape(&mut self.text, value);
        self.text.push('"');
        Ok(())
    }

    /// A point of a connector's geometry, with its role.
    fn point(&mut self, point: Point, role: Option<&str>) -> Result<(), FileWriteError> {
        self.open("mxPoint")?;
        self.attr("x", &number(point.0))?;
        self.attr("y", &number(point.1))?;
        if let Some(role) = role {
            self.attr("as", role)?;
        }
        self.raw("/>")
    }

    /// The properties of a wrapper, their names held by W-R9, in the order given.
    pub(super) fn properties(&mut self, properties: &[(String, String)]) -> Result<(), FileWriteError> {
        let mut names = Names::default();
        for (name, value) in properties {
            let held = names.take(name);
            self.attr(&held, value)?;
        }
        Ok(())
    }

    /// The root cell `0`, a wrapper when the page has data or tags (W-R6).
    fn root_cell(&mut self, data: &[(String, String)], tags: Option<&str>) -> Result<(), FileWriteError> {
        let tags = tags.filter(|tags| !tags.is_empty());
        if data.is_empty() && tags.is_none() {
            self.open("mxCell")?;
            self.attr("id", "0")?;
            return self.raw("/>");
        }
        self.open("UserObject")?;
        self.attr("label", "")?;
        if let Some(tags) = tags {
            self.attr("tags", tags)?;
        }
        self.properties(data)?;
        self.attr("id", "0")?;
        self.raw(">")?;
        self.open("mxCell")?;
        self.raw("/></UserObject>")
    }

    /// One model of `cells` under the layer `1`, held to the caps of a page.
    pub(super) fn cells_model(&mut self, cells: &[FileCell]) -> Result<(), FileWriteError> {
        self.begin_page("");
        // The model, its root, the root cell and the layer are elements the reader counts as the cells' are.
        self.open("mxGraphModel")?;
        self.raw(">")?;
        self.open("root")?;
        self.raw(">")?;
        self.root_cell(&[], None)?;
        self.layers(&[])?;
        for cell in cells {
            self.cell(cell)?;
        }
        self.raw("</root></mxGraphModel>")
    }

    /// A shape or a connector (W-R8), wrapped in a `UserObject` when it has a link, a tooltip, placeholders or properties.
    fn cell(&mut self, held: &FileCell) -> Result<(), FileWriteError> {
        let (cell, wrapper) = (&held.cell, &held.wrapper);
        let wrapped = wrapper::needed(cell.link.as_deref(), wrapper);
        if wrapped {
            self.open("UserObject")?;
            self.wrapper_attributes(&cell.label, cell.link.as_deref(), wrapper)?;
            self.attr("id", &cell.id)?;
            self.raw(">")?;
            self.open("mxCell")?;
        } else {
            self.open("mxCell")?;
            self.attr("id", &cell.id)?;
            // A shape with no text gets no value.
            if !cell.label.is_empty() {
                self.attr("value", &cell.label)?;
            }
        }
        self.attr("style", &style(&cell.style))?;
        match &cell.shape {
            Shape::Vertex { .. } => self.attr("vertex", "1")?,
            Shape::Edge { .. } => self.attr("edge", "1")?,
            Shape::Label { .. } | Shape::Front { .. } => {
                self.attr("vertex", "1")?;
                self.attr("connectable", "0")?;
            }
            Shape::Figure { .. } => self.attr("vertex", "1")?,
        }
        self.attr("parent", &cell.parent)?;
        if let Shape::Edge { source, target, .. } = &cell.shape {
            for (role, end) in [("source", source), ("target", target)] {
                if let Some(end) = end {
                    self.attr(role, end)?;
                }
            }
        }
        if !held.visible {
            self.attr("visible", "0")?;
        }
        self.raw(">")?;
        self.geometry(held)?;
        self.raw("</mxCell>")?;
        if wrapped {
            self.raw("</UserObject>")?;
        }
        Ok(())
    }

    /// The attributes of the geometry of a vertex's box, and its end.
    fn vertex_box(&mut self, [x, y, width, height]: [f64; 4]) -> Result<(), FileWriteError> {
        for (name, value) in [("x", x), ("y", y), ("width", width.max(0.0)), ("height", height.max(0.0))] {
            self.attr(name, &number(value))?;
        }
        self.attr("as", "geometry")?;
        self.raw("/>")
    }

    /// W-R11.
    fn geometry(&mut self, held: &FileCell) -> Result<(), FileWriteError> {
        self.open("mxGeometry")?;
        match &held.cell.shape {
            Shape::Vertex { x, y, width, height } => self.vertex_box([*x, *y, *width, *height]),
            Shape::Front { width, height } => self.vertex_box([0.0, 0.0, *width, *height]),
            Shape::Edge { source_point, target_point, points, .. } => {
                let place = held.label_place.unwrap_or_default();
                // A label at the middle of the path with no distance from it, and one with no offset, write nothing, as the numbers are written.
                let at = (share(place.x), number(place.y));
                if at.0 != "0" || at.1 != "0" {
                    self.attr("x", &at.0)?;
                    self.attr("y", &at.1)?;
                }
                self.attr("relative", "1")?;
                self.attr("as", "geometry")?;
                self.raw(">")?;
                self.point(*source_point, Some("sourcePoint"))?;
                self.point(*target_point, Some("targetPoint"))?;
                if !points.is_empty() {
                    self.open("Array")?;
                    self.attr("as", "points")?;
                    self.raw(">")?;
                    for point in points {
                        self.point(*point, None)?;
                    }
                    self.raw("</Array>")?;
                }
                if number(place.dx) != "0" || number(place.dy) != "0" {
                    self.point((place.dx, place.dy), Some("offset"))?;
                }
                self.raw("</mxGeometry>")
            }
            Shape::Label { x, y, offset, size } | Shape::Figure { x, y, offset, size } => {
                let at = (share(*x), number(*y));
                if at.0 != "0" || at.1 != "0" {
                    self.attr("x", &at.0)?;
                    self.attr("y", &at.1)?;
                }
                for (name, value) in [("width", size.0), ("height", size.1)] {
                    let value = number(value.max(0.0));
                    if value != "0" {
                        self.attr(name, &value)?;
                    }
                }
                self.attr("relative", "1")?;
                self.attr("as", "geometry")?;
                self.raw(">")?;
                if number(offset.0) != "0" || number(offset.1) != "0" {
                    self.point(*offset, Some("offset"))?;
                }
                self.raw("</mxGeometry>")
            }
        }
    }

    /// A page's `mxGraphModel` (W-R5, W-R6).
    fn model(&mut self, page: &Page) -> Result<(), FileWriteError> {
        self.open("mxGraphModel")?;
        self.attr("page", "1")?;
        self.attr("pageScale", &share(page.scale))?;
        self.attr("pageWidth", &number(page.width))?;
        self.attr("pageHeight", &number(page.height))?;
        if let Some(colour) = &page.background {
            self.attr("background", colour)?;
        }
        if let Some(back) = &page.background_page {
            let mut json = String::from("{\"src\":");
            json_string(&mut json, &format!("data:page/id,{}", back.id));
            json.push_str(",\"width\":");
            json.push_str(&number(back.width));
            json.push_str(",\"height\":");
            json.push_str(&number(back.height));
            json.push('}');
            self.attr("backgroundImage", &json)?;
        }
        self.raw(">")?;
        self.open("root")?;
        self.raw(">")?;
        self.root_cell(&page.data, page.tags.as_deref())?;
        self.layers(&page.layers)?;
        for cell in &page.cells {
            self.cell(cell)?;
        }
        self.raw("</root></mxGraphModel>")
    }

    /// `<diagram id="…" name="…" diacraftUnits="…">` (W-R3).
    fn diagram_start(&mut self, page: &Page) -> Result<(), FileWriteError> {
        self.open("diagram")?;
        self.attr("id", &page.id)?;
        self.attr("name", &page.name)?;
        self.attr(crate::read::file::UNITS_ATTRIBUTE, &page.units)?;
        self.raw(">")
    }

    /// A plain page: the model inside its `diagram`, whose bytes are the page's.
    pub(super) fn plain_page(&mut self, page: &Page) -> Result<(), FileWriteError> {
        self.begin_page(&page.name);
        self.diagram_start(page)?;
        // The reader counts the elements of the model alone.
        self.elements = 0;
        self.model(page)?;
        self.raw("</diagram>")?;
        self.end_page();
        Ok(())
    }

    /// A compressed page (W-R4). `decoded` is the bytes of the percent-encoded texts of the pages so far, which is what the reader sums.
    pub(super) fn compressed_page(&mut self, page: &Page, decoded: &mut usize) -> Result<(), FileWriteError> {
        let limits = self.limits;
        let mut model = Out::new(limits);
        model.begin_page(&page.name);
        model.model(page)?;
        let too_large = || FileWriteError::PageTooLarge { page: model.page.clone(), cap: limits.max_page_bytes };
        let encoded = encode_component(&model.text, limits.max_page_bytes).map_err(|_| too_large())?;
        *decoded = decoded.saturating_add(encoded.len());
        if *decoded > limits.max_file_bytes {
            return Err(FileWriteError::FileTooLarge { cap: limits.max_file_bytes });
        }
        // Writing to a `Vec` does not fail; were it to, the page could not be written.
        let packed = deflate(encoded.as_bytes()).ok_or_else(too_large)?;
        self.page = model.page.clone();
        self.diagram_start(page)?;
        self.raw(&STANDARD.encode(&packed))?;
        self.raw("</diagram>")?;
        self.end_page();
        Ok(())
    }
}

/// `data` as a raw DEFLATE stream that this crate's reader takes: stored blocks where compressing would pass the reader's ratio of output to input.
pub(crate) fn deflate(data: &[u8]) -> Option<Vec<u8>> {
    let at = |level: Compression| {
        let mut encoder = DeflateEncoder::new(Vec::new(), level);
        encoder.write_all(data).ok()?;
        encoder.finish().ok()
    };
    let packed = at(Compression::default())?;
    let length = |bytes: &[u8]| u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if ratio_exceeded(length(data), length(&packed), RATIO_FLOOR, MAX_RATIO) {
        return at(Compression::none());
    }
    Some(packed)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/write/file/out/tests.rs"]
mod tests;
