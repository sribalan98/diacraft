//! An element: its name as written, its attributes in the order written, and its children in order.

use super::Node;

/// An element: its name as written, its attributes in the order written, and its children in order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct El {
    /// The qualified name as written (`x:note`, `Cell`).
    pub name: String,
    /// Every attribute, `xmlns` declarations included, as `(name as written, value)`, in the order written. Values are unescaped
    /// and normalised as XML 1.0 section 3.3.3 says (a literal line break reads as a space; `&#10;` stays a line feed).
    pub attrs: Vec<(String, String)>,
    /// The children, in order: elements, text (whitespace between elements included), and the rest.
    pub children: Vec<Node>,
}

/// A parsed document: its root element, which holds the rest. [`parse`](crate::xml::parse) gives one, and [`to_bytes`](crate::xml::to_bytes) writes one back.
pub type Tree = El;

impl El {
    /// The part of the name before the first colon, or nothing.
    pub fn prefix(&self) -> &str {
        self.name.split_once(':').map_or("", |(prefix, _)| prefix)
    }

    /// The part of the name after the first colon, or all of it.
    pub fn local(&self) -> &str {
        self.name.split_once(':').map_or(self.name.as_str(), |(_, local)| local)
    }

    /// Whether the local part of the name is `local`.
    pub fn is(&self, local: &str) -> bool {
        self.local() == local
    }

    /// The value of the attribute written as `name` (`r:id`, `N`), the first if it is written twice (which a parsed tree never has).
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// The value of the first attribute, in the order written, whose local part is `local` whatever its prefix. Namespace
    /// declarations (`xmlns`, `xmlns:x`) are not attributes of this kind and are not found.
    pub fn attr_local(&self, local: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k != "xmlns" && !k.starts_with("xmlns:") && k.split_once(':').map_or(k.as_str(), |(_, l)| l) == local)
            .map(|(_, v)| v.as_str())
    }

    /// Sets the attribute `name`, in its place if the element has it, else last.
    pub fn set_attr(&mut self, name: &str, value: &str) {
        match self.attrs.iter_mut().find(|(k, _)| k == name) {
            Some(slot) => slot.1 = value.to_owned(),
            None => self.attrs.push((name.to_owned(), value.to_owned())),
        }
    }

    /// The child elements, in order.
    pub fn elements(&self) -> impl Iterator<Item = &El> {
        self.children.iter().filter_map(|n| match n {
            Node::El(e) => Some(e),
            _ => None,
        })
    }

    /// The first child element whose local name is `local`.
    pub fn child(&self, local: &str) -> Option<&El> {
        self.elements().find(|e| e.is(local))
    }

    /// The child elements whose local name is `local`, in order.
    pub fn children_named<'a>(&'a self, local: &'a str) -> impl Iterator<Item = &'a El> + 'a {
        self.elements().filter(move |e| e.is(local))
    }

    /// The text and CDATA that are direct children, joined. (Not the text of descendants.)
    pub fn text(&self) -> String {
        let mut out = String::new();
        for node in &self.children {
            if let Node::Text(t) | Node::CData(t) = node {
                out.push_str(t);
            }
        }
        out
    }

    /// The text of the element when it holds text and nothing else: no attribute (a namespace declaration is one) and no child but text and CDATA.
    pub fn plain_text(&self) -> Option<String> {
        if !self.attrs.is_empty() || !self.children.iter().all(|n| matches!(n, Node::Text(_) | Node::CData(_))) {
            return None;
        }
        Some(self.text())
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/container/src/xml/el/tests.rs"]
mod tests;
