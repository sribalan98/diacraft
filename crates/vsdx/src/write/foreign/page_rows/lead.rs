//! Where a row leads: its type, its target (for a row inside the package, the name of the part it reaches; for one outside it, the target as written), and whether it leads outside.

use diacraft_opc::name::fold;

use crate::write::from_model::held::IMAGE;
use crate::write::trees::parts::{RelRow, relative_target};

/// Where a row leads: its type, its target (for a row inside the package, the name of the part it reaches; for one outside it, the target as written), and whether it leads outside.
#[derive(Clone, Debug)]
pub(in crate::write) struct Lead {
    pub ty: String,
    pub target: String,
    pub external: bool,
}

impl Lead {
    /// The row to a picture's part.
    pub(super) fn picture(part: &str) -> Lead {
        Lead { ty: IMAGE.to_owned(), target: part.to_owned(), external: false }
    }

    /// The row to the part of an embedded object: a relationship of the type `oleObject`.
    pub(in crate::write) fn object(part: &str) -> Lead {
        Lead { ty: super::super::objects::ole_rel(), target: part.to_owned(), external: false }
    }

    /// What tells two leads apart: a part's name compared as a package compares names.
    pub(super) fn key(&self) -> (String, String, bool) {
        let target = if self.external { self.target.clone() } else { fold(&self.target) };
        (self.ty.clone(), target, self.external)
    }

    /// The row, from the part `source`.
    pub(in crate::write) fn row(&self, id: &str, source: &str) -> RelRow {
        let target = if self.external { self.target.clone() } else { relative_target(source, &self.target) };
        RelRow { id: id.to_owned(), ty: self.ty.clone(), target, external: self.external }
    }
}
