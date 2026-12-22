//! What an automatic graphic style kept beyond the attributes of its graphic properties in ODF's namespaces: written where it stood, so that a visit gives the style back as it was.

use crate::read::values::names::Ns;
use crate::write::{markup, styling::styles::KeptAttr};
use std::sync::Arc;

/// What an automatic graphic style kept beyond the attributes of its graphic properties in ODF's namespaces: written where it stood, so that a
/// visit gives the style back as it was. Made once for the style's name, and every style made for a shape that names it has it (a clone of it included).
#[derive(Debug, Default)]
pub(crate) struct KeptRest {
    /// The attributes of the `style:style` element beyond its identity (its name, its family and its parent), with their prefixes.
    pub own: Vec<KeptAttr>,
    /// The attributes of the graphic properties in any other namespace than ODF's five.
    pub graphic_foreign: Vec<KeptAttr>,
    /// The children of the graphic properties element, written as they were, each with the declarations it needs.
    pub graphic_children: String,
    /// The style's other children after the properties: any element but the properties elements, in the order they stood, each with the declarations it needs.
    pub after: String,
    /// The paragraph and the text properties the style held, in that order, which is ODF's.
    pub properties: Vec<KeptProperties>,
    /// The declarations of the `style:style` element, which a properties element written for a shape may rest on.
    pub own_bound: markup::kept::Bindings,
}

/// The `style:paragraph-properties` or the `style:text-properties` of a kept automatic graphic style.
#[derive(Debug)]
pub(crate) struct KeptProperties {
    /// Whether it is the text properties.
    pub text: bool,
    /// The element as the style had it, with the declarations it needs.
    pub written: Arc<str>,
    /// The element as kept, when it states an attribute the cells read: it is written for the shapes that name the style, with what their cells say.
    pub said: Option<SaidElement>,
}

/// A properties element that states an attribute the cells read.
#[derive(Debug)]
pub(crate) struct SaidElement {
    /// The element as kept.
    pub element: diacraft_doc::RawElement,
    /// Its attributes that the cells read, in their order.
    pub read: Vec<ReadAttribute>,
}

/// An attribute of a kept properties element that the cells read.
#[derive(Debug)]
pub(crate) struct ReadAttribute {
    /// Its place among the element's attributes.
    pub at: usize,
    pub ns: Ns,
    /// Its local name.
    pub local: String,
    /// Its value as the style had it, held here so that a shape's is decided without a walk of the element's attributes.
    pub value: String,
    /// The cells of row 0 that feed it.
    pub cells: &'static [&'static str],
}

impl KeptRest {
    /// Whether it holds nothing to write.
    pub(crate) fn is_empty(&self) -> bool {
        self.own.is_empty()
            && self.graphic_foreign.is_empty()
            && self.graphic_children.is_empty()
            && self.after.is_empty()
            && self.properties.is_empty()
    }

    /// The bytes it comes to as written, at the most.
    pub(crate) fn bytes(&self) -> usize {
        let attrs = self.own.iter().chain(&self.graphic_foreign).fold(0usize, |sum, a| sum.saturating_add(a.bytes()));
        // An element written for each shape comes to about what it came to as kept.
        let properties = self.properties.iter().fold(0usize, |sum, p| sum.saturating_add(p.written.len()));
        attrs.saturating_add(self.graphic_children.len()).saturating_add(self.after.len()).saturating_add(properties)
    }
}
