//! A named unit of either kind.

use diacraft_doc::stamp::Stamp;
use diacraft_doc::{Section, Sheet};

use super::Def;

/// A named unit of either kind.
pub(in crate::model) enum AnyDef {
    Sheet(Def<Sheet>),
    Section(Def<Section>),
}

impl AnyDef {
    pub(super) fn fp(&self) -> Stamp {
        match self {
            AnyDef::Sheet(d) => d.fp,
            AnyDef::Section(d) => d.fp,
        }
    }
}
