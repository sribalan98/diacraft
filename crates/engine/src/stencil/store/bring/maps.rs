//! What a copy maps: the style of the source to the style of the target (`None`: no link), and the colour numbers that change.

use std::collections::{BTreeSet, HashMap};

use diacraft_doc::Links;

use super::StyleMap;

/// What a copy maps: the style of the source to the style of the target (`None`: no link), and the colour numbers that change.
pub(super) struct Maps {
    pub(super) styles: StyleMap,
    pub(super) colours: HashMap<u32, u32>,
    /// Whether any colour number changes.
    pub(super) recolours: bool,
}

impl Maps {
    /// The link as the copy has it.
    fn link(&self, link: Option<u32>) -> Option<u32> {
        match link {
            None => None,
            Some(0) => Some(0),
            Some(id) => self.styles.get(&id).copied().flatten(),
        }
    }

    pub(super) fn links(&self, links: Links) -> Links {
        Links { line: self.link(links.line), fill: self.link(links.fill), text: self.link(links.text) }
    }

    /// Whether the copy is the source's: no link and no colour changes.
    pub(super) fn is_identity(&self, roots: &BTreeSet<u32>) -> bool {
        !self.recolours && roots.iter().all(|r| self.link(Some(*r)) == Some(*r))
    }
}
