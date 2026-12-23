//! One sheet of paper, and where its page lands on it.

use std::sync::Arc;

use kurbo::{Affine, BezPath, Rect, Shape as _};

use crate::PageId;

use super::header_footer;

/// One sheet of paper, and where its page lands on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// The page this sheet shows a part of.
    pub page: PageId,
    /// Which sheet of the print this is, from 0. Set by [`plan_job`](crate::output::print::plan_job); [`plan_page`](crate::output::print::plan_page) numbers from 0 within the page.
    pub number: usize,
    /// Which sheet of its page, from 0, and the tile: the column and the row.
    pub index: usize,
    pub col: u32,
    pub row: u32,
    /// The sheet in inches as it comes out, across and down.
    pub width: f64,
    pub height: f64,
    /// The sheet inside its margins, in sheet inches (origin at the sheet's top left, y down): the border a preview shows. Ink is not cut at it.
    pub printable: Rect,
    /// Page paper inches (the page's lower left corner is the origin, y up, [`crate::View::to_px`]'s space) to sheet inches (y down).
    pub to_sheet: Affine,
    /// **Current View** ([`plan_view`](crate::output::print::plan_view)): the part of the page the print keeps, in page paper inches (y up). What lies outside it is not drawn,
    /// though the sheet has room for it. `None`: the whole page.
    pub area: Option<Rect>,
    /// **Print Selection**: the top shapes of the page (by `ID`) the sheet draws, each with what is in it. Every other shape of the page and
    /// the background pages behind it are left off. `None`: every shape. A list that names a shape the page does not have draws nothing for
    /// it.
    pub shapes: Option<Arc<[u32]>>,
    pub(super) labels: Option<Arc<header_footer::Labels>>,
}

impl Sheet {
    pub(super) fn sheet_to_page(&self) -> Option<Affine> {
        let area_scale = self.to_sheet.determinant().abs();
        (area_scale.is_finite() && area_scale > 1.0e-18).then(|| self.to_sheet.inverse())
    }

    /// What the drawing on a sheet is clipped to, in page paper inches: the sheet's paper, and for a print of a view the part in view.
    pub fn clip_in_page(&self) -> BezPath {
        self.clip_rect_in_page().to_path(0.1)
    }

    /// The same as a rectangle: a sheet's transform only scales and moves, so the paper is still a rectangle in page paper inches.
    pub fn clip_rect_in_page(&self) -> Rect {
        let back = if self.to_sheet.determinant().abs() > 1.0e-18 { self.to_sheet.inverse() } else { Affine::IDENTITY };
        let paper = back.transform_rect_bbox(Rect::new(0.0, 0.0, self.width, self.height));
        match self.area {
            Some(area) => paper.intersect(area),
            None => paper,
        }
    }
}
