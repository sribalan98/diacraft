//! The kinds of sheet a section can be inserted on and deleted from.

use crate::sheet::sheet_ref::SheetRef;

/// The kinds of sheet a section can be inserted on and deleted from. A master's page sheet holds what a page's does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SheetKind {
    /// A shape: a group, a guide, a foreign object, a master's shape.
    Shape,
    /// A page, or a master's page sheet.
    Page,
    /// The document.
    Document,
    /// A style.
    Style,
}

impl SheetKind {
    /// The kind of the sheet `sheet` names.
    pub fn of(sheet: &SheetRef) -> SheetKind {
        match sheet {
            SheetRef::Shape(_) => SheetKind::Shape,
            SheetRef::Page(_) | SheetRef::Master(_) => SheetKind::Page,
            SheetRef::Document => SheetKind::Document,
            SheetRef::Style(_) => SheetKind::Style,
        }
    }
}
