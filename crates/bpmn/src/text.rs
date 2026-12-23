//! The text an element holds, read no further than the limit.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};

use crate::limits::MAX_TEXT_CHARS;

/// A text being gathered: the characters it may still take, and whether something was left out.
pub(crate) struct Gathered {
    text: String,
    left: usize,
    pub(crate) is_cut: bool,
}

impl Gathered {
    pub(crate) fn new() -> Gathered {
        Gathered { text: String::new(), left: MAX_TEXT_CHARS, is_cut: false }
    }

    pub(crate) fn push(&mut self, more: &str) {
        if self.is_cut {
            return;
        }
        match more.char_indices().nth(self.left) {
            Some((end, _)) => {
                self.text.push_str(more.get(..end).unwrap_or_default());
                self.is_cut = true;
                self.left = 0;
            }
            None => {
                self.text.push_str(more);
                self.left = self.left.saturating_sub(more.chars().count());
            }
        }
    }

    /// Adds the text of `el` and of the elements in it, in order. The tree is no deeper than the XML reader's limit.
    pub(crate) fn push_text_of(&mut self, el: &El) {
        for child in &el.children {
            match child {
                Node::Text(text) | Node::CData(text) => self.push(text),
                Node::El(inner) => self.push_text_of(inner),
                Node::Comment(_) | Node::Pi { .. } => {}
            }
            if self.is_cut {
                return;
            }
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn finish(self) -> Arc<str> {
        Arc::from(self.text)
    }
}

/// Whether `el` holds text that is more than white space.
pub(crate) fn says_something(el: &El) -> bool {
    el.children.iter().any(|child| match child {
        Node::Text(text) | Node::CData(text) => !text.trim().is_empty(),
        Node::El(inner) => says_something(inner),
        Node::Comment(_) | Node::Pi { .. } => false,
    })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/text/tests.rs"]
mod tests;
