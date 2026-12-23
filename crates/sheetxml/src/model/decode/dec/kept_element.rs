//! Opening and walking a kept unknown element, with the declarations its names use and the blobs it names.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{RawAttrs, RawElement, RawNode};

use super::super::{Ours, limit};
use super::Dec;
use crate::model::CodecError;
use crate::model::cost::{
    ATTR_BYTES, UNKNOWN_ATTR_BYTES, UNKNOWN_COMMENT_BYTES, UNKNOWN_ELEMENT_BYTES, UNKNOWN_PI_BYTES, UNKNOWN_TEXT_BYTES, text_bytes,
};
use crate::model::encode::MAX_KEPT_DEPTH;
use crate::model::escape::{ATTR_WRITTEN_MAX, attr_written_len, comment_writable, pi_writable};
use crate::sheet::ns::Scope;

impl Dec<'_> {
    /// Charges one frame of a kept element and gives its name and attributes, noting every prefix its name and attributes use.
    pub(super) fn open_kept_frame(&mut self, e: &El, used: &mut BTreeSet<String>) -> Result<(String, RawAttrs), CodecError> {
        let attrs = u64::try_from(e.attrs.len()).unwrap_or(u64::MAX);
        self.budget.charge_items(1u64.saturating_add(attrs))?;
        self.budget.charge_bytes(UNKNOWN_ELEMENT_BYTES.saturating_add(attrs.saturating_mul(UNKNOWN_ATTR_BYTES + ATTR_BYTES)))?;
        self.budget.charge_text(e.name.len())?;
        self.charge_children(e.children.len())?;
        used.insert(e.name.split_once(':').map_or(String::new(), |(p, _)| p.to_owned()));
        let mut attrs = RawAttrs::new();
        for (k, v) in &e.attrs {
            if attr_written_len(v) > ATTR_WRITTEN_MAX {
                return Err(limit("bytes of an unknown attribute as written", ATTR_WRITTEN_MAX));
            }
            self.budget.charge_text(k.len().saturating_add(v.len()))?;
            if k != "xmlns"
                && !k.starts_with("xmlns:")
                && let Some((p, _)) = k.split_once(':')
                && p != "xml"
            {
                used.insert(p.to_owned());
            }
            self.push_attr(&mut attrs, k, v)?;
        }
        Ok((e.name.clone(), attrs))
    }

    /// Walks `root` and all that is in it, keeping every element, text run, comment and instruction in order.
    pub(super) fn walk_kept(&mut self, root: &El, used: &mut BTreeSet<String>) -> Result<RawElement, CodecError> {
        struct Frame<'a> {
            name: String,
            attrs: RawAttrs,
            children: Vec<RawNode>,
            /// The characters read since the last node that is kept: text and CDATA, and what a dropped comment or instruction leaves between them, are one run,
            /// as a parse of what is written gives them back (two texts side by side are one when the part is read again). Made a node when another node comes.
            text: String,
            rest: std::slice::Iter<'a, Node>,
        }
        impl Frame<'_> {
            fn flush(&mut self) {
                if !self.text.is_empty() {
                    let run = std::mem::take(&mut self.text);
                    self.children.push(RawNode::Text(Arc::from(run.as_str())));
                }
            }
        }
        let (name, attrs) = self.open_kept_frame(root, used)?;
        let mut stack: Vec<Frame<'_>> = vec![Frame { name, attrs, children: Vec::new(), text: String::new(), rest: root.children.iter() }];
        loop {
            let step = match stack.last_mut() {
                None => return Err(self.bad("an unknown element with no frame")),
                Some(top) => top.rest.next(),
            };
            match step {
                Some(Node::El(c)) => {
                    if stack.len() >= MAX_KEPT_DEPTH {
                        return Err(CodecError::Limit { what: "levels of a kept element", max: u64::try_from(MAX_KEPT_DEPTH).unwrap_or(u64::MAX) });
                    }
                    let (name, attrs) = self.open_kept_frame(c, used)?;
                    if let Some(top) = stack.last_mut() {
                        top.flush();
                    }
                    stack.push(Frame { name, attrs, children: Vec::new(), text: String::new(), rest: c.children.iter() });
                }
                Some(Node::Text(t) | Node::CData(t)) => {
                    self.budget.charge_items(1)?;
                    self.budget.charge_bytes(UNKNOWN_TEXT_BYTES.saturating_add(text_bytes(t.len())))?;
                    if let Some(top) = stack.last_mut() {
                        top.text.push_str(t);
                    }
                }
                Some(Node::Comment(c)) => {
                    self.budget.charge_items(1)?;
                    if !comment_writable(c) {
                        // The reader took what the writer cannot write: kept, the drawing would open and could not be saved. It is counted as lost.
                        self.saw_unknown();
                        continue;
                    }
                    self.budget.charge_bytes(UNKNOWN_COMMENT_BYTES.saturating_add(text_bytes(c.len())))?;
                    if let Some(top) = stack.last_mut() {
                        top.flush();
                        top.children.push(RawNode::Comment(Self::arc(c)));
                    }
                }
                Some(Node::Pi { target, data }) => {
                    self.budget.charge_items(1)?;
                    if !pi_writable(target, data) {
                        // An instruction with no target (`<??>`) or a target that is no name (`<?1a d?>`), which a tree made by other means than a read can
                        // hold: the writer cannot write it. It is counted as lost, and the drawing saves.
                        self.saw_unknown();
                        continue;
                    }
                    self.budget.charge_bytes(UNKNOWN_PI_BYTES.saturating_add(text_bytes(target.len().saturating_add(data.len()))))?;
                    if let Some(top) = stack.last_mut() {
                        top.flush();
                        top.children.push(RawNode::Pi { target: Self::arc(target), data: Self::arc(data) });
                    }
                }
                None => {
                    let Some(mut done) = stack.pop() else { return Err(self.bad("an unknown element with no frame")) };
                    done.flush();
                    let raw = RawElement { name: Arc::from(done.name.as_str()), attrs: done.attrs, children: done.children };
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(RawNode::Element(raw)),
                        None => return Ok(raw),
                    }
                }
            }
        }
    }

    /// The declarations the names used in a kept element need from `sc` that `root` does not declare itself: the prefixes in the order of their names, and the
    /// default namespace for a name with no prefix.
    pub(super) fn declarations_for(&mut self, root: &El, used: &BTreeSet<String>, sc: &Scope<Ours>) -> Result<Vec<(String, String)>, CodecError> {
        let own: HashSet<&str> = root.attrs.iter().map(|(k, _)| k.as_str()).collect();
        let mut declarations: Vec<(String, String)> = Vec::new();
        for prefix in used {
            let key = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
            if own.contains(key.as_str()) {
                continue;
            }
            if let Some(uri) = sc.bound(prefix) {
                // Copied from the scope as the reader read it, and written as the writer spells it (a quote is six bytes): held to the reader's cap as written.
                if attr_written_len(&uri) > ATTR_WRITTEN_MAX {
                    return Err(limit("bytes of an unknown attribute as written", ATTR_WRITTEN_MAX));
                }
                self.budget.charge_text(uri.len())?;
                declarations.push((key, uri));
            }
        }
        Ok(declarations)
    }

    /// Holds every blob that the kept element `done` names.
    pub(super) fn hold_kept_blobs(&mut self, done: &RawElement) -> Result<(), CodecError> {
        self.hold_named_by_element(done)
    }
}
