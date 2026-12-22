//! One attribute a style kept that is written where it stood.

use crate::read::values::names::Ns;

/// One attribute a style kept that is written where it stood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeptAttr {
    /// An attribute of ODF's own namespaces (the five the writer has a prefix for), written under the prefix the place binds.
    Odf(Ns, String, String),
    /// Any other, under the prefix the file had and with a declaration of that prefix on its element, which the file bound where it was read.
    Foreign { prefix: String, uri: String, local: String, value: String },
}

impl KeptAttr {
    /// The bytes the attribute comes to as written, at the most (its name, its value and a declaration).
    pub(super) fn bytes(&self) -> usize {
        match self {
            KeptAttr::Odf(_, local, value) => local.len().saturating_add(value.len()).saturating_add(8),
            KeptAttr::Foreign { prefix, uri, local, value } => {
                prefix.len().saturating_add(uri.len()).saturating_add(local.len()).saturating_add(value.len()).saturating_add(24)
            }
        }
    }
}
