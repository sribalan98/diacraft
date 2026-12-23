//! An element kept whole: its name as written (prefix included), its attributes (the `xmlns` declarations among them) and
//! everything inside it.

use std::sync::Arc;

use super::RawNode;
use crate::sheet::raw::RawAttrs;

/// An element kept whole: its name as written (prefix included), its attributes (the `xmlns` declarations among them) and
/// everything inside it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RawElement {
    pub name: Arc<str>,
    pub attrs: RawAttrs,
    pub children: Vec<RawNode>,
}

impl RawElement {
    /// The text of its text children, joined in order.
    pub fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|node| match node {
                RawNode::Text(text) => Some(&**text),
                _ => None,
            })
            .collect()
    }
}
