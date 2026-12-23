//! The pictures of a copy.

use super::super::Clipboard;
use super::Area;
use super::Made;
use super::PICTURE_PPI;
use super::PictureBudget;
use super::Raster;
use super::Scope;
use super::Shared;
use super::complete;
use super::picture_error::PictureError;
use super::taken::Taken;
use super::until;
use diacraft_doc::Document;
use diacraft_render::Limits;
use diacraft_render::Renderer;
use diacraft_render::export::ExportError;
use diacraft_render::export::Exported;
use diacraft_render::export::TextMode;
use diacraft_render::export::encode_png;
use std::fmt;
use std::sync::Arc;
use std::sync::Mutex;

/// The longest side of a PDF's page, in inches: 14,400 units of 1/72 inch.
const MAX_PDF_INCHES: f64 = 200.0;

/// The pictures of a copy. Cheap to clone; the clones share what has been made.
#[derive(Clone)]
pub struct ClipboardPicture(pub(super) Arc<Shared>);

impl ClipboardPicture {
    pub(in crate::draw::copy::clipboard) fn of(clipboard: &Clipboard) -> Option<ClipboardPicture> {
        let taken = Arc::clone(clipboard.contents.taken.as_ref()?);
        Some(ClipboardPicture::from_taken(taken))
    }

    fn from_taken(taken: Arc<Taken>) -> ClipboardPicture {
        ClipboardPicture(Arc::new(Shared { taken, made: Mutex::new(Made::default()) }))
    }

    /// The pictures of the whole page `page` of `doc` (Copy Page as Picture): the page on its paper with the backgrounds behind it, as a copy of the
    /// whole page makes them, for **any** page: a page with no shape, a background page, a page that is not on view. No copy is made and nothing
    /// of the drawing changes; the pictures are of the page as it is now, and a later change to the drawing does not reach them. `None` when no page has the id.
    pub fn of_page(doc: &Document, page: u32) -> Option<ClipboardPicture> {
        Taken::of_page(doc, page).map(|taken| ClipboardPicture::from_taken(Arc::new(taken)))
    }

    /// Whether a bitmap of the copy can be made at all, as its own boxes say, without drawing anything.
    pub fn check_raster(&self) -> Result<(), PictureError> {
        self.0.estimate()
    }

    /// The paper the pictures cover, in inches from the page's lower-left corner: (left, bottom, right, top).
    pub fn area(&self, budget: &PictureBudget) -> Result<(f64, f64, f64, f64), PictureError> {
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let a = self.0.area(&mut made, until)?;
        Ok((a.left, a.bottom, a.right, a.top))
    }

    /// The bitmap of the copy, at 96 pixels to the inch, refused when its pixels, 4 bytes each, are past the budget's bytes: for a format that holds them
    /// as they are.
    pub fn raster(&self, budget: &PictureBudget) -> Result<Arc<Raster>, PictureError> {
        let raster = self.bitmap(budget)?;
        within_bytes(raster.rgba.as_slice(), budget)?;
        Ok(raster)
    }

    /// The bitmap of [`ClipboardPicture::raster`] with its pixels not held to the budget's bytes: for what is encoded from it, or only measures it, and
    /// holds its own bytes to them. It is within [`MAX_PICTURE_PIXELS`](crate::draw::copy::clipboard::picture::MAX_PICTURE_PIXELS) all the same.
    pub fn bitmap(&self, budget: &PictureBudget) -> Result<Arc<Raster>, PictureError> {
        let mut made = self.0.made();
        self.0.raster(&mut made, budget)
    }

    /// The PNG of the copy.
    pub fn png(&self, budget: &PictureBudget) -> Result<Arc<[u8]>, PictureError> {
        let mut made = self.0.made();
        if let Some(png) = &made.png {
            return within_bytes(Arc::clone(png), budget);
        }
        let raster = self.0.raster(&mut made, budget)?;
        // The bitmap may have been made for an earlier format or write: no encoding starts after this write's time.
        until(&mut made, budget)?;
        let png: Arc<[u8]> = encode_png(raster.width, raster.height, &raster.rgba, Some(PICTURE_PPI)).map_err(from_export)?.into();
        let png = within_bytes(png, budget)?;
        made.png = Some(Arc::clone(&png));
        Ok(png)
    }

    /// The SVG of the copy: CSS pixels, 96 to the inch.
    pub fn svg(&self, budget: &PictureBudget) -> Result<Vec<u8>, PictureError> {
        self.export(budget, |renderer, view, area, limits| {
            let options = diacraft_svg::SvgOptions {
                paper: self.0.paper(),
                text: TextMode::AsText,
                title: self.0.title(view),
                max_bytes: budget.max_bytes,
                ..diacraft_svg::SvgOptions::default()
            };
            let exported: Result<Exported, ExportError> = match self.0.taken.scope {
                Scope::Page => diacraft_svg::export_page_within(renderer, view, self.0.taken.page, &options, limits),
                Scope::Shapes { .. } => {
                    let options = diacraft_svg::SvgOptions { title: None, ..options };
                    diacraft_svg::export_area(renderer, view, self.0.taken.page, area.layout(PICTURE_PPI), &options, limits)
                }
            };
            exported.map_err(from_export)
        })
    }

    /// The EMF of the copy: twips on a reference device of 96 to the inch, so its frame is the PNG's size, and EMF+ Dual: EMF+
    /// records beside the GDI records, so that a reader of EMF+ keeps each line's exact caps and joins and each see-through fill. Refused in the
    /// writer's words past one of its caps; [`PictureError::Nothing`] when nothing is drawn.
    pub fn emf(&self, budget: &PictureBudget) -> Result<Vec<u8>, PictureError> {
        self.export(budget, |renderer, view, area, limits| {
            let options = diacraft_emf::EmfOptions {
                paper: self.0.paper(),
                text: TextMode::AsText,
                max_bytes: budget.max_bytes.min(diacraft_emf::limits::MAX_BYTES),
                // EMF+ records beside the GDI records, always on the clipboard.
                dual: true,
            };
            let emf_area = diacraft_emf::EmfArea { left: area.left, bottom: area.bottom, right: area.right, top: area.top };
            diacraft_emf::export_area(renderer, view, self.0.taken.page, &emf_area, &options, limits)
                .map_err(|why| if diacraft_emf::is_nothing_drawn(&why) { PictureError::Nothing } else { from_export(why) })
        })
    }

    /// The PDF of the copy.
    pub fn pdf(&self, budget: &PictureBudget) -> Result<Vec<u8>, PictureError> {
        self.export(budget, |renderer, view, area, limits| {
            let (width, height) = (area.right - area.left, area.top - area.bottom);
            if !(width <= MAX_PDF_INCHES && height <= MAX_PDF_INCHES) {
                return Err(PictureError::TooLarge(format!("{width:.0} by {height:.0} inches are past the {MAX_PDF_INCHES:.0} of a PDF page")));
            }
            let options = diacraft_pdf::PdfOptions {
                paper: self.0.paper(),
                text: TextMode::AsText,
                title: self.0.title(view),
                ..diacraft_pdf::PdfOptions::default()
            };
            let exported: Result<Exported, ExportError> = match self.0.taken.scope {
                Scope::Page => diacraft_pdf::export_page_within(renderer, view, self.0.taken.page, &options, limits),
                Scope::Shapes { .. } => {
                    let options = diacraft_pdf::PdfOptions { title: None, ..options };
                    let layout = area.layout(diacraft_pdf::POINTS_PER_INCH);
                    diacraft_pdf::export_area(renderer, view, self.0.taken.page, layout, &options, limits)
                }
            };
            exported.map_err(from_export)
        })
    }

    /// Exports a picture of the copy with `export`, given the view, its area, the renderer and the limits.
    fn export(
        &self,
        budget: &PictureBudget,
        export: impl FnOnce(&mut Renderer, &Document, Area, Limits) -> Result<Exported, PictureError>,
    ) -> Result<Vec<u8>, PictureError> {
        let mut made = self.0.made();
        let until = until(&mut made, budget)?;
        let area = self.0.area(&mut made, until)?;
        let view = self.0.view(&mut made)?;
        let (mut renderer, limits) = Shared::renderer(&mut made, self.0.paper(), until);
        let exported = export(&mut renderer, &view, area, limits)?;
        complete(&exported.skipped)?;
        within_bytes(exported.bytes, budget)
    }
}

impl fmt::Debug for ClipboardPicture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClipboardPicture").field("page", &self.0.taken.page).finish_non_exhaustive()
    }
}

fn from_export(why: ExportError) -> PictureError {
    match why {
        ExportError::TooLarge(what) => PictureError::TooLarge(what),
        other => PictureError::Failed(other.to_string()),
    }
}

/// `bytes` within the budget's bytes.
fn within_bytes<T: AsRef<[u8]>>(bytes: T, budget: &PictureBudget) -> Result<T, PictureError> {
    let len = bytes.as_ref().len();
    if len > budget.max_bytes {
        return Err(PictureError::TooLarge(format!("{len} bytes are past the {} the clipboard takes", budget.max_bytes)));
    }
    Ok(bytes)
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/picture/clipboard_picture/fixtures.rs"]
mod fixtures;
