//! Which fields a refresh looks at.

use diacraft_doc::ShapeRef;

/// Which fields a refresh looks at.
#[derive(Clone, Copy, Debug)]
pub enum Scope<'a> {
    /// Every page.
    All,
    /// Every page, and of the fields only those that show the name of a page (`PAGENAME()`, `BKGPAGENAME()`): what a save that gave a page another name works out.
    PageNames,
    /// One page.
    Page(u32),
    /// These shapes of a page.
    Shapes(u32, &'a [u32]),
    /// These shapes of a page, where they are.
    Refs(u32, &'a [ShapeRef]),
}

impl Scope<'_> {
    /// Whether the refresh is for the fields that show the name of a page only ([`Scope::PageNames`]).
    pub(super) fn shows_names_only(&self) -> bool {
        matches!(self, Scope::PageNames)
    }
}
