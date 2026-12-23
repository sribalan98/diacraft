//! What [`export_page`] is asked.

use craft_pdf::write::{self, Metadata, Writer, backend as krilla};
use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_render::export::{ExportError, Exported, MAX_EXPORT_BYTES, PageLayout, TextMode, draw_page_within, export_limits};
use diacraft_render::{Limits, Renderer};
use krilla::geom::Size;
use krilla::page::PageSettings;

use super::Failure;
use crate::target::{PdfTarget, Pictures};

/// Points to a paper inch: a PDF's own unit.
pub const POINTS_PER_INCH: f64 = 72.0;

/// What [`export_page`] is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct PdfOptions {
    /// The colour of the page's paper, drawn first; `None` leaves the page without a ground.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// The document's title.
    pub title: Option<String>,
    /// Compress the page's content (small files). Off, the content is plain operators: for looking at a file, and for the tests.
    pub compress: bool,
    /// The most bytes of drawing the file may hold, counted as a print's are; past it, or for a file larger than it, the export fails
    /// ([`ExportError::TooLarge`]). At most [`MAX_EXPORT_BYTES`], which is the default.
    pub max_bytes: usize,
}

impl Default for PdfOptions {
    fn default() -> PdfOptions {
        PdfOptions { paper: Some(Rgba::WHITE), text: TextMode::AsText, title: None, compress: true, max_bytes: MAX_EXPORT_BYTES }
    }
}

/// Writes `page` of `doc` as a one-page PDF.
///
/// The renderer is the caller's: it holds the fonts the text is laid out in and what it keeps between pages. Its paper colour and limits
/// are put back as they were. Never panics: a bug in drawing is an [`ExportError::Bug`], a panic in the PDF writer is an
/// [`ExportError::Encode`], and nothing is written.
pub fn export_page(renderer: &mut Renderer, doc: &Document, page: u32, options: &PdfOptions) -> Result<Exported, ExportError> {
    export_page_within(renderer, doc, page, options, export_limits())
}

/// [`export_page`] drawn within `limits`.
pub fn export_page_within(renderer: &mut Renderer, doc: &Document, page: u32, options: &PdfOptions, limits: Limits) -> Result<Exported, ExportError> {
    let layout = PageLayout::of(doc, page, POINTS_PER_INCH)?;
    export_area(renderer, doc, page, layout, options, limits)
}

/// Writes the part of `page` that `layout` maps to the PDF's one page (its `to_px` takes paper inches to points and its size is the page's), drawn within
/// `limits`.
pub fn export_area(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    layout: PageLayout,
    options: &PdfOptions,
    limits: Limits,
) -> Result<Exported, ExportError> {
    if doc.page(page).is_none() {
        return Err(ExportError::NoSuchPage(page));
    }
    let (width, height) = layout.whole();
    let size = Size::from_wh(layout.width as f32, layout.height as f32)
        .ok_or_else(|| ExportError::TooLarge(format!("a page of {} by {} points", layout.width, layout.height)))?;
    let (bytes, skipped) = write::guard(|| -> Result<_, Failure> {
        let settings = krilla::SerializeSettings { compress_content_streams: options.compress, ..Default::default() };
        let metadata = Metadata {
            creator: "DiaCraft".to_owned(),
            producer: "DiaCraft".to_owned(),
            title: options.title.clone().filter(|t| !t.trim().is_empty()),
            ..Metadata::default()
        };
        let mut writer = Writer::new(settings, metadata);
        let mut pdf_page = writer.document_mut().start_page_with(PageSettings::new(size));
        let skipped = {
            let mut pictures = Pictures::default();
            let mut target = PdfTarget::new(pdf_page.surface(), layout.to_px, (layout.width, layout.height), options.text, &mut pictures)
                .with_max_bytes(options.max_bytes);
            let skipped = draw_page_within(renderer, doc, page, options.paper, &mut target, limits)?;
            target.finish()?;
            skipped
        };
        pdf_page.finish();
        // What the count could not see (fonts, the file's own structure) is judged by the file.
        let bytes = writer.finish()?;
        let cap = options.max_bytes.min(MAX_EXPORT_BYTES);
        if bytes.len() > cap {
            return Err(ExportError::TooLarge(format!("the file would pass {cap} bytes")).into());
        }
        Ok((bytes, skipped))
    })
    .map_err(|Failure(e)| e)?;
    Ok(Exported { bytes, width, height, skipped })
}
