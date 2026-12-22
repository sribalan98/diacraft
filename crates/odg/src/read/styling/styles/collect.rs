//! What the walk of the properties elements of a **style sheet's** style collects for the style's own slot: what no cell reads, and the lengths that no cell spells in the unit they were written in.

use crate::read::values::names::Names;
use diacraft_container::xml::El;
use std::collections::{HashMap, HashSet};

/// What the walk of the properties elements of a **style sheet's** style collects for the style's own slot: what no cell reads, and the lengths that no
/// cell spells in the unit they were written in. Borrowed from the tree, and charged before any of it is copied ([`odf_style`]).
#[derive(Default)]
pub(super) struct Collect<'t> {
    /// The properties element's name, the attribute's name and its value, of each attribute no cell reads (DiaCraft's own, which its writer writes again, are not among them),
    /// and of those a style's remainder keeps besides, each once ([`Collect::hold`]).
    pub(super) unmapped: Vec<(&'t str, &'t str, &'t str)>,
    /// The properties element's name and the attribute's, of each attribute of `unmapped`.
    pub(super) held: HashSet<(&'t str, &'t str)>,
    /// The names of the mapped length attributes written in `px`, which no cell has a unit for.
    pub(super) px: Vec<&'t str>,
    /// The children of a properties element that nothing reads: the properties element and the child.
    pub(super) children: Vec<(&'t El, &'t El)>,
    /// Unknown children identified in their own namespace scope by the same walk that read the properties.
    pub(super) other: Vec<&'t El>,
    /// Depth of the style's bindings. A property can shadow the style by restoring the document's binding.
    pub(super) style_depth: usize,
    /// Local declarations used by each properties element's name and retained attributes, in encounter order.
    pub(super) declared: HashMap<&'t str, Vec<(&'t str, &'t str)>>,
}

impl<'t> Collect<'t> {
    /// Holds `value` for the attribute `attribute` of the properties element named `holder`, **once**: `true` the first time, and the first value stays. The elements of one name come to
    /// one element in a style's remainder, which is XML only while it names an attribute once; and one attribute is met twice, by the values the cells only approximate and by those no
    /// cell reads (an underline's colour and width), or in two properties elements of one name.
    pub(super) fn hold(&mut self, holder: &'t str, attribute: &'t str, value: &'t str) -> bool {
        let first = self.held.insert((holder, attribute));
        if first {
            self.unmapped.push((holder, attribute, value));
        }
        first
    }

    /// Collects the attribute `attribute` of the properties element named `holder` that no cell reads, with the declaration of its prefix when the model does not hold it.
    pub(super) fn unmapped(&mut self, names: &Names<'t>, holder: &'t str, attribute: &'t str, value: &'t str) {
        if !self.hold(holder, attribute, value) {
            return;
        }
        let Some((prefix, _)) = attribute.split_once(':') else { return };
        self.declare(names, holder, prefix);
    }

    pub(super) fn declare(&mut self, names: &Names<'t>, holder: &'t str, prefix: &'t str) {
        if prefix == "xml" || prefix == "xmlns" {
            return;
        }
        if let Some(uri) = names.binding_since(prefix, self.style_depth).or_else(|| names.local_binding(prefix))
            && crate::write::markup::kept::declaration_ok(prefix, uri)
        {
            let bindings = self.declared.entry(holder).or_default();
            if !bindings.iter().any(|(seen, _)| *seen == prefix) {
                bindings.push((prefix, uri));
            }
        }
    }
}
