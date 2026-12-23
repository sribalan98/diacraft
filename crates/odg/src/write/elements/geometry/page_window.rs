//! The page a shape stands on: the map of the shape's own frame to the page (inches, y up), and the page's size.

use crate::read::Affine;
use diacraft_doc::Sheet;

/// The page a shape stands on: the map of the shape's own frame to the page (inches, y up), and the page's size.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PageWindow {
    pub to_page: Affine,
    pub size: (f64, f64),
}

impl PageWindow {
    /// The window of the shape of the sheet `sheet` in a frame whose map to the page is `outer`, on a page of `size`; `None` for a sheet with no frame of numbers.
    pub(crate) fn of(sheet: &Sheet, outer: &Affine, size: (f64, f64)) -> Option<PageWindow> {
        Some(PageWindow { to_page: super::super::own::compose(outer, &super::super::own::local_to_parent(sheet)?), size })
    }
}
