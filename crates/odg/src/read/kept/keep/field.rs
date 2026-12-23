//! The fields of `meta.xml` both formats say, in the order of [`Meta::set`]'s slots.

use crate::read::values::names::Ns;

/// The fields of `meta.xml` both formats say, in the order of [`Meta::set`]'s slots.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Title,
    Description,
    Subject,
    Keyword,
    InitialCreator,
    Creator,
    CreationDate,
    Date,
    PrintDate,
    Language,
}

impl Field {
    pub(super) const COUNT: usize = 10;

    pub(super) fn of(ns: Ns, local: &str) -> Option<Field> {
        Some(match (ns, local) {
            (Ns::Dc, "title") => Field::Title,
            (Ns::Dc, "description") => Field::Description,
            (Ns::Dc, "subject") => Field::Subject,
            (Ns::Meta, "keyword") => Field::Keyword,
            (Ns::Meta, "initial-creator") => Field::InitialCreator,
            (Ns::Dc, "creator") => Field::Creator,
            (Ns::Meta, "creation-date") => Field::CreationDate,
            (Ns::Dc, "date") => Field::Date,
            (Ns::Meta, "print-date") => Field::PrintDate,
            (Ns::Dc, "language") => Field::Language,
            _ => return None,
        })
    }

    pub(super) fn slot(self) -> usize {
        self as usize
    }
}
