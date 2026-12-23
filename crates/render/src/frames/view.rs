//! How a frame is seen: where paper goes on the screen, and how big the screen is.

use diacraft_doc::{Document, SheetRef};
use kurbo::Affine;

use crate::cells::read::{Cx, eval_ctx};
use crate::frames::limits::{MAX_VIEW_PIXELS, MAX_VIEW_SIDE};
use crate::{PageId, Rendered};

/// How a frame is seen: where paper goes on the screen, and how big the screen is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Paper inches (origin at the page's lower-left corner, y up) to device pixels (origin at the top-left corner, y down).
    pub to_px: Affine,
    pub width: u32,
    pub height: u32,
}

impl View {
    pub(crate) fn raster_size(&self) -> Result<(u16, u16), Rendered> {
        let pixels = u64::from(self.width) * u64::from(self.height);
        if self.width == 0 || self.height == 0 || self.width > MAX_VIEW_SIDE || self.height > MAX_VIEW_SIDE || pixels > MAX_VIEW_PIXELS {
            return Err(Rendered::refused(format!("a view of {} by {} pixels", self.width, self.height)));
        }
        if !self.to_px.as_coeffs().iter().all(|c| c.is_finite()) {
            return Err(Rendered::refused("a view transform that is not a number".to_owned()));
        }
        match (u16::try_from(self.width), u16::try_from(self.height)) {
            (Ok(w), Ok(h)) => Ok((w, h)),
            _ => Err(Rendered::refused("a view too wide for the rasteriser".to_owned())),
        }
    }

    /// The view of a whole page at `px_per_inch` pixels to a paper inch, the page's top-left corner at the pixel origin: the transform
    /// flips y. `None` for a page the document lacks, or one without a size. The size is the page's, rounded up.
    pub fn fit_page(doc: &Document, page: PageId, px_per_inch: f64) -> Option<View> {
        let (w, h) = page_paper_size(doc, page)?;
        if !(px_per_inch.is_finite() && px_per_inch > 0.0) {
            return None;
        }
        let (width, height) = ((w * px_per_inch).ceil(), (h * px_per_inch).ceil());
        if !(width.is_finite() && height.is_finite() && width <= f64::from(MAX_VIEW_SIDE) && height <= f64::from(MAX_VIEW_SIDE)) {
            return None;
        }
        let to_px = Affine::new([px_per_inch, 0.0, 0.0, -px_per_inch, 0.0, h * px_per_inch]);
        Some(View { to_px, width: width.max(1.0) as u32, height: height.max(1.0) as u32 })
    }
}

/// A page's size on paper, in inches: `PageWidth` and `PageHeight` (in drawing units) times the page's scale.
/// `None` for a page the document lacks or one whose size is not a positive number.
pub fn page_paper_size(doc: &Document, page: PageId) -> Option<(f64, f64)> {
    doc.page(page)?;
    let mut ctx = eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    let sheet = SheetRef::Page(page);
    let positive = |name: &str| {
        let n = cx.num(&sheet, name);
        if n.is_finite() && n > 0.0 { n } else { 1.0 }
    };
    let s = positive("PageScale") / positive("DrawingScale");
    let (w, h) = (cx.num(&sheet, "PageWidth") * s, cx.num(&sheet, "PageHeight") * s);
    (w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0).then_some((w, h))
}
