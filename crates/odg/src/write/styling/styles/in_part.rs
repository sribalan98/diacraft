//! Whether the part holds the style a save is about to write under the name the file gave it: an automatic style that markup kept as it was names is written whole with the document's own data
//! (`model/document.rs`), before the shapes are.

use diacraft_container::xml::{self, El, Node};

use crate::write::WriteError;
use crate::write::elements::shapes::Editor;
use crate::write::markup::scan::Fam;

/// What a part holds under the name a style is about to be written with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) enum InPart {
    /// No style of the family and name.
    No,
    /// The same style: it is named, and not written again.
    Same,
    /// A style that says something else: the one made takes another name.
    Other,
}

impl Editor<'_, '_> {
    /// What the part made for a drawing with no file holds of `family` under `name`, beside `made`, the style as it would be written. A save into a file has the file's styles, which its own
    /// rules answer for.
    pub(in crate::write) fn in_part(&mut self, family: Fam, name: &str, made: &str) -> Result<InPart, WriteError> {
        self.beside(family, name, Some(made), |held, made| made.is_some_and(|made| same(held, made)))
    }

    /// [`Editor::in_part`] of the paragraph properties alone of the paragraph style `name`, which is all that a shape says of the style its `draw:text-style-name` names (`None` for a style
    /// that says nothing): the text properties are its paragraphs' to say.
    pub(in crate::write) fn paragraph_in_part(&mut self, name: &str, made: Option<&str>) -> Result<InPart, WriteError> {
        let properties = |style: &El| {
            let is_properties = |node: &&Node| matches!(node, Node::El(el) if el.name.ends_with(":paragraph-properties"));
            said(style).into_iter().find(is_properties).cloned()
        };
        self.beside(Fam::Paragraph, name, made, |held, made| match (properties(held), made.and_then(properties)) {
            (Some(Node::El(held)), Some(Node::El(made))) => same(&held, &made),
            (held, made) => held.is_none() && made.is_none(),
        })
    }

    /// Whether the part holds an automatic style of `family` called `name`.
    pub(in crate::write) fn holds_style(&self, family: Fam, name: &str) -> bool {
        self.work.model_path && self.book.as_ref().is_some_and(|book| book.find_def(name, family).is_some())
    }

    /// Compares the style the part holds with `made`, both charged before they are read.
    fn beside(&mut self, family: Fam, name: &str, made: Option<&str>, is_same: impl Fn(&El, Option<&El>) -> bool) -> Result<InPart, WriteError> {
        if !self.holds_style(family, name) {
            return Ok(InPart::No);
        }
        let held = self.book.as_ref().and_then(|book| book.find_def(name, family).and_then(|at| book.defs.get(at)));
        let Some(held) = held.and_then(|def| self.bytes.get(def.open.0..def.end)) else { return Ok(InPart::No) };
        self.work.charge_copy(held.len().saturating_add(made.map_or(0, str::len)), self.limits)?;
        let made = made.map(|made| xml::parse(made.as_bytes())).transpose();
        let same = match (xml::parse(held), made) {
            (Ok(held), Ok(made)) => is_same(&held, made.as_ref()),
            _ => false,
        };
        Ok(if same { InPart::Same } else { InPart::Other })
    }
}

/// The children of `el` that say something: no white space, no comment, and no element without an attribute or a child.
fn said(el: &El) -> Vec<&Node> {
    let says = |node: &&Node| match node {
        Node::El(child) => !child.attrs.is_empty() || !child.children.is_empty(),
        Node::Text(text) | Node::CData(text) => !text.trim().is_empty(),
        Node::Comment(_) | Node::Pi { .. } => false,
    };
    el.children.iter().filter(says).collect()
}

/// Whether two styles say the same: the same elements in the same order, each with the same attributes, in whatever order they are written.
fn same(a: &El, b: &El) -> bool {
    let sorted = |el: &El| {
        let mut attrs = el.attrs.clone();
        attrs.sort_unstable();
        attrs
    };
    let mut pairs = vec![(a, b)];
    while let Some((a, b)) = pairs.pop() {
        let (inside_a, inside_b) = (said(a), said(b));
        if a.name != b.name || inside_a.len() != inside_b.len() || sorted(a) != sorted(b) {
            return false;
        }
        for nodes in inside_a.into_iter().zip(inside_b) {
            match nodes {
                (Node::El(a), Node::El(b)) => pairs.push((a, b)),
                (Node::Text(a) | Node::CData(a), Node::Text(b) | Node::CData(b)) if a == b => {}
                _ => return false,
            }
        }
    }
    true
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/styles/in_part/tests.rs"]
mod tests;
