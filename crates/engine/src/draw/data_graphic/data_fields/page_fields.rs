//! The data fields of a page.

use super::{FieldNode, PageField, key_of};

/// The data fields of a page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageFields {
    /// A node for each data set, in the order of the tabs, then Shape Data when it has a field.
    pub nodes: Vec<FieldNode>,
    /// How many more fields there are than are listed.
    pub left_out: usize,
}

impl PageFields {
    /// The first field listed that is called `label`, in any letter case.
    pub fn find(&self, label: &str) -> Option<&PageField> {
        let wanted = key_of(label);
        self.nodes.iter().flat_map(|n| &n.fields).find(|f| key_of(&f.label) == wanted)
    }
}
