//! DiaCraft SVG export: a page of a document written as an SVG file.
//!
//! [`export_page`] draws a page through the same walk the window uses (`diacraft_render`) onto the renderer's `Target`, so the file shows what the window shows,
//! with the window's list of what was left out ([`Exported::skipped`]). Fills and outlines are `<path>`s in CSS pixels, gradients, clips and blurs are SVG's own,
//! pictures PNG data URIs and the paper a white rectangle; the grid, rulers, guides, selection and a hidden layer's shapes are left out. [`export_html`] writes
//! pages as inline SVG in one `.html` file. **Text is text where the font allows it** (`text.rs`), else outlines ([`TextMode::AsOutlines`] for all).
//! **Alt text**: a drawn shape is a `<g>` whose `<title>` and `<desc>` hold its alt text, or its name alone, and the root's hold the page's title
//! and description; text of white space alone is never written, and a shape with neither alt text nor a name writes no group.
//! **Hostile input.** The walk bounds shapes, rows, glyphs and time; every path is checked against the coordinates a file may hold, and cut or left out far past
//! the page; and the file is held to [`diacraft_render::export::MAX_EXPORT_BYTES`].
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the reader casts bounded colour channels and font weights"
)]

pub mod read;
pub mod shapes;

mod html;
mod num;
mod target;
mod text;

pub use diacraft_render::export::{ExportError, Exported, TextMode};
pub use html::{
    CONTENT_POLICY, DataRow, DataValue, HtmlExported, HtmlLinks, HtmlOptions, HtmlPage, MAX_CELL_CHARS, PageLink, allowed_href, export_html,
};

use diacraft_color::Rgba;
use diacraft_doc::{Document, SheetRef};
use diacraft_render::export::{MAX_EXPORT_BYTES, PageLayout, draw_page_within, export_limits};
use diacraft_render::{Limits, Renderer};

use crate::target::SvgTarget;

/// What [`export_page`] is asked.
#[derive(Clone, Debug, PartialEq)]
pub struct SvgOptions {
    /// CSS pixels to a paper inch: the file's size is the page's size in inches times this. 96 is CSS's own.
    pub px_per_inch: f64,
    /// The colour of the page's paper, drawn first; `None` leaves the page transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// The `<title>` of the file.
    pub title: Option<String>,
    /// The most bytes of the file: past it the export fails ([`ExportError::TooLarge`]) and stops growing. At most
    /// [`diacraft_render::export::MAX_EXPORT_BYTES`], which is the default.
    pub max_bytes: usize,
}

impl Default for SvgOptions {
    fn default() -> SvgOptions {
        SvgOptions { px_per_inch: 96.0, paper: Some(Rgba::WHITE), text: TextMode::AsText, title: None, max_bytes: MAX_EXPORT_BYTES }
    }
}

/// Writes `page` of `doc` as SVG.
///
/// The renderer is the caller's: it holds the fonts the text is laid out in and what it keeps between pages. Its paper colour and limits
/// are put back as they were. Never panics: a bug in drawing is an [`ExportError::Bug`], and nothing is written.
pub fn export_page(renderer: &mut Renderer, doc: &Document, page: u32, options: &SvgOptions) -> Result<Exported, ExportError> {
    export_page_within(renderer, doc, page, options, export_limits())
}

/// [`export_page`] drawn within `limits`.
pub fn export_page_within(renderer: &mut Renderer, doc: &Document, page: u32, options: &SvgOptions, limits: Limits) -> Result<Exported, ExportError> {
    let layout = PageLayout::of(doc, page, options.px_per_inch)?;
    // The page's alt text is the file's own title and description; a page with no title leaves the `<title>` to the option.
    let alt = diacraft_doc::alt_text::read_in(doc, &SheetRef::Page(page));
    let title = if alt.title.has_text() { Some(alt.title.text) } else { options.title.as_deref() };
    write(renderer, doc, page, layout, options, limits, (title, Some(alt.description.text)))
}

/// Writes the part of `page` that `layout` maps to the file (its `to_px` takes paper inches to CSS pixels and its size is the file's), drawn within `limits`.
/// `options.px_per_inch` is not used, and the file's title is `options.title` alone: the page's alt text is the page's, not a part's.
pub fn export_area(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    layout: PageLayout,
    options: &SvgOptions,
    limits: Limits,
) -> Result<Exported, ExportError> {
    if doc.page(page).is_none() {
        return Err(ExportError::NoSuchPage(page));
    }
    write(renderer, doc, page, layout, options, limits, (options.title.as_deref(), None))
}

/// The file of `page` through `layout`, with `said`, its title and description.
fn write(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    layout: PageLayout,
    options: &SvgOptions,
    limits: Limits,
    said: (Option<&str>, Option<&str>),
) -> Result<Exported, ExportError> {
    let cap = options.max_bytes.min(MAX_EXPORT_BYTES);
    let mut target = SvgTarget::new(layout.to_px, (layout.width, layout.height), options.text, cap);
    let (width, height) = layout.whole();
    let skipped = draw_page_within(renderer, doc, page, options.paper, &mut target, limits)?;
    let svg = target.finish(said.0, said.1)?;
    if svg.len() > cap {
        return Err(ExportError::TooLarge(format!("the file would pass {cap} bytes")));
    }
    Ok(Exported { bytes: svg.into_bytes(), width, height, skipped })
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/svg/src/lib/kani_proofs.rs"]
mod kani_proofs;
