//! The picture of a tile of the callout gallery (ours).
//!
//! The gallery's tiles show the shapes themselves, as the specifications say ("14 tiles ... each shows the word Text"). A tile is **the callout the command makes, drawn by the renderer**:
//! the callout of the style is added to a drawing of its own (a blank one, a page of 2.4 by 1.4 inches, nothing tied, the end of the leader at its default place), the page is recalculated, and the page is drawn
//! on white paper. So a tile can never show a figure the command does not make, and a tile that fails to draw is a bug in a tile's geometry that a test finds. The drawing is thrown away; the session's
//! document is not touched.

use diacraft_doc::Document;
use diacraft_render::export::unpremultiply;
use diacraft_render::{Renderer, View};

use crate::draw::callouts::add_callouts;
use crate::draw::page_setup::{SizeChoice, set_size};
use crate::draw::{Problem, settle};
use crate::stencil::CalloutStyle;

/// The size of the page a basic tile is drawn from, in inches.
pub const PREVIEW_PAGE: (f64, f64) = (2.4, 1.4);

/// The size of the page a decorative design's tile is drawn from, in inches: its box, 160 by 90 pixels, with a little room round it. A whole number of pixels to each side when the width is a multiple
/// of 5 pixels.
pub const DESIGN_PAGE: (f64, f64) = (1.8, 1.08);

/// The pixels to a paper inch a picture may be drawn at (a whole number of pixels to each side of the page when it is a multiple of 5: 50 gives 120 by 70).
const PREVIEW_PPI: std::ops::RangeInclusive<f64> = 8.0..=240.0;

/// A tile's picture: `width` by `height` pixels of straight (not premultiplied) RGBA, row by row from the top, on white.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The size of the page the tile `style` is drawn from, in inches: [`PREVIEW_PAGE`] for a basic one and [`DESIGN_PAGE`] for a decorative design.
pub fn preview_page(style: &CalloutStyle) -> (f64, f64) {
    if style.collection() == "basic" { PREVIEW_PAGE } else { DESIGN_PAGE }
}

fn problem(p: Problem) -> String {
    p.message
}

/// The picture of the tile `style` at `ppi` pixels to an inch. An error in words when the tile cannot be drawn.
pub fn preview(style: &CalloutStyle, ppi: f64) -> Result<Preview, String> {
    if !(ppi.is_finite() && PREVIEW_PPI.contains(&ppi)) {
        return Err(format!("a tile is drawn at {} to {} pixels to the inch", PREVIEW_PPI.start(), PREVIEW_PPI.end()));
    }
    let mut doc = Document::new_blank();
    let page = doc.pages.iter().next().map(|p| p.id).ok_or("the blank drawing has no page")?;
    let (page_w, page_h) = preview_page(style);
    set_size(&mut doc, page, SizeChoice::Custom { width: page_w, height: page_h }).map_err(problem)?;
    let before = doc.clone();
    // A basic callout's box is placed so that the end of its leader, which is below and to the left of it, is on the page; a design is drawn in its box, in the middle.
    let (x, y) = if style.collection() == "basic" { (1.3, 0.95) } else { (page_w * 0.5, page_h * 0.5) };
    let k = crate::draw::units_per_inch(&doc, page);
    add_callouts(&mut doc, page, style, &[], Some((x * k, y * k)), crate::stencil::CALLOUT_TEXT, 0).map_err(problem)?;
    settle(&mut doc, &before, page, &[1], &[]).map_err(problem)?;
    let view = View::fit_page(&doc, page, ppi).ok_or("the page cannot be drawn at that size")?;
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let rendered = renderer.render(&doc, page, &view);
    if rendered.rgba_premul.is_empty() {
        return Err("the tile could not be drawn".to_owned());
    }
    Ok(Preview { width: rendered.width, height: rendered.height, rgba: unpremultiply(&rendered.rgba_premul) })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/callouts/callout_preview/tests.rs"]
mod tests;
