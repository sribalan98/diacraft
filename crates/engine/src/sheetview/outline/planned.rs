//! What an outline plans for a section before it looks at its rows.

use diacraft_doc::{DisplaySection, SectionKey};

use super::{label_of, name_of};

/// What an outline plans for a section before it looks at its rows.
pub(super) enum Planned {
    Group(&'static DisplaySection),
    Rows { display: Option<&'static DisplaySection>, key: SectionKey },
    Other(Vec<String>),
}

impl Planned {
    pub(super) fn names(&self) -> (String, String) {
        match self {
            Planned::Group(d) => (d.label.to_owned(), d.label.to_owned()),
            Planned::Rows { display, key } => (name_of(*display, key), label_of(*display, key)),
            Planned::Other(_) => ("Other Cells".to_owned(), "Other Cells".to_owned()),
        }
    }
}
