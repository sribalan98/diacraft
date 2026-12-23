//! What a fingerprint of a sheet is made of, how many nodes it visited and how many bytes of text it hashed.

use std::hash::{Hash, Hasher};

use diacraft_doc::{Cell, Passthrough, RawAttrs, RawNode, Value};

/// What a fingerprint of a sheet is made of, how many nodes it visited and how many bytes of text it hashed.
pub(super) struct Fingerprint<H: Hasher> {
    pub(super) h: H,
    pub(super) nodes: usize,
    pub(super) bytes: usize,
}

impl<H: Hasher> Fingerprint<H> {
    /// Hashes a piece of text, and counts its bytes.
    pub(super) fn text(&mut self, text: &str) {
        text.hash(&mut self.h);
        self.bytes = self.bytes.saturating_add(text.len());
    }

    /// Hashes a piece of text that may be there, and counts its bytes.
    pub(super) fn maybe(&mut self, text: Option<&str>) {
        text.hash(&mut self.h);
        self.bytes = self.bytes.saturating_add(text.map_or(0, str::len));
    }

    pub(super) fn attrs(&mut self, raw: &RawAttrs) {
        for (name, value) in raw.iter() {
            self.text(name);
            self.text(value);
            self.nodes += 1;
        }
    }

    /// The kept elements, text, comments and instructions, in order, each by what it holds: iterative, and counted.
    pub(super) fn kept(&mut self, kept: &Passthrough) {
        let mut work: Vec<&RawNode> = Vec::new();
        for placed in kept.iter() {
            placed.after.hash(&mut self.h);
            work.push(&placed.node);
            while let Some(node) = work.pop() {
                self.nodes += 1;
                match node {
                    RawNode::Element(element) => {
                        0_u8.hash(&mut self.h);
                        self.text(&element.name);
                        self.attrs(&element.attrs);
                        element.children.len().hash(&mut self.h);
                        work.extend(element.children.iter().rev());
                    }
                    RawNode::Text(text) => {
                        1_u8.hash(&mut self.h);
                        self.text(text);
                    }
                    RawNode::Comment(text) => {
                        2_u8.hash(&mut self.h);
                        self.text(text);
                    }
                    RawNode::Pi { target, data } => {
                        3_u8.hash(&mut self.h);
                        self.text(target);
                        self.text(data);
                    }
                }
            }
        }
    }

    pub(super) fn cell(&mut self, name: &str, cell: &Cell) {
        self.text(name);
        self.maybe(cell.formula.text());
        self.maybe(cell.value.as_ref().map(Value::text));
        self.maybe(cell.unit.as_deref());
        self.maybe(cell.error.as_deref());
        self.attrs(&cell.raw);
        if let Some(extra) = &cell.extra {
            self.maybe(extra.text.as_deref());
            self.kept(&extra.passthrough);
        }
        self.nodes += 1;
    }
}
