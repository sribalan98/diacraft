//! The sheets a change to a cell is read through, by what a formula names them by: the sheets of one page (`Pages[..]`), the document's, the styles' or the masters'.

use diacraft_doc::{Owner, SheetRef};

/// The sheets a change to a cell is read through, by what a formula names them by: the sheets of one page (`Pages[..]`), the document's, the styles' or the masters'.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Target {
    Page(u32),
    Doc,
    Styles,
    Masters,
}

impl Target {
    /// The target a sheet is one of.
    pub(crate) fn of(sheet: &SheetRef) -> Target {
        match sheet {
            SheetRef::Page(id) => Target::Page(*id),
            SheetRef::Shape(at) => match at.owner {
                Owner::Page(id) => Target::Page(id),
                Owner::Master(_) => Target::Masters,
            },
            SheetRef::Document => Target::Doc,
            SheetRef::Style(_) => Target::Styles,
            SheetRef::Master(_) => Target::Masters,
        }
    }
}
