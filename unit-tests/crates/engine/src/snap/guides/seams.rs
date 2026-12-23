//! Guide seams that the tests call: the line guides of a page.

use diacraft_doc::Document;

use super::{GuideInfo, read_guides};

/// The line guides of a page, in paper inches, with how many guides were left out (not along an axis).
pub fn list_guides(doc: &Document, page: u32) -> Option<(Vec<GuideInfo>, usize)> {
    read_guides(doc, page).map(|g| (g.lines, g.left_out))
}
