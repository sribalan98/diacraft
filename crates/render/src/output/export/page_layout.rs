//! Where a page goes on a target: paper inches (y up) to output units (y down), and the size in them.

use diacraft_doc::Document;
use kurbo::Affine;

use crate::{PageId, page_paper_size};

use super::ExportError;

/// The largest page an export writes, in output units (pixels, points) along a side. A page of 1,000,000 points is 13,888 inches: far past
/// any drawing, and short of the sizes where a coordinate loses its fractions in a 32-bit float.
pub(crate) const MAX_EXPORT_UNITS: f64 = 1.0e6;

/// Where a page goes on a target: paper inches (y up) to output units (y down), and the size in them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageLayout {
    pub to_px: Affine,
    pub width: f64,
    pub height: f64,
}

impl PageLayout {
    /// The layout of `page` at `units_per_inch` output units to a paper inch (96 for CSS pixels, 72 for points), its top-left corner at the
    /// origin. The size is the page's own, not rounded (a vector file may be any size).
    pub fn of(doc: &Document, page: PageId, units_per_inch: f64) -> Result<PageLayout, ExportError> {
        if doc.page(page).is_none() {
            return Err(ExportError::NoSuchPage(page));
        }
        if !(units_per_inch.is_finite() && units_per_inch > 0.0) {
            return Err(ExportError::BadResolution);
        }
        let (w, h) = page_paper_size(doc, page).ok_or(ExportError::NoPageSize)?;
        let (width, height) = (w * units_per_inch, h * units_per_inch);
        if !(width.is_finite() && height.is_finite() && width <= MAX_EXPORT_UNITS && height <= MAX_EXPORT_UNITS) {
            return Err(ExportError::TooLarge(format!("a page of {w:.1} by {h:.1} inches at {units_per_inch} to the inch")));
        }
        let to_px = Affine::new([units_per_inch, 0.0, 0.0, -units_per_inch, 0.0, height]);
        Ok(PageLayout { to_px, width, height })
    }

    /// The size in whole output units, rounded up, and at least 1.
    pub fn whole(&self) -> (u32, u32) {
        (self.width.ceil().max(1.0) as u32, self.height.ceil().max(1.0) as u32)
    }
}
