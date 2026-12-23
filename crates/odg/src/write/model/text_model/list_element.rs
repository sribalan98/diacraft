//! A list or an item of a text as it is written.

use std::collections::VecDeque;

use super::Tags;

/// A list or an item: its tags, and the children of it that are no paragraph, as text, each with how many children of the file's stood before it that hold one.
pub(super) struct ListElement {
    pub(super) tags: Tags,
    pub(super) beside: VecDeque<(usize, String)>,
    /// How many children that hold a paragraph are written in it.
    written: usize,
}

impl ListElement {
    /// An element with nothing in it beside its paragraphs.
    pub(super) fn of(tags: Tags) -> ListElement {
        ListElement { tags, beside: VecDeque::new(), written: 0 }
    }

    /// What stood before the next child that holds a paragraph, which is about to be written.
    pub(super) fn next_child(&mut self, out: &mut String) {
        while let Some((_, text)) = self.beside.pop_front_if(|(before, _)| *before <= self.written) {
            out.push_str(&text);
        }
        self.written = self.written.saturating_add(1);
    }

    /// What is left of it, and its end. A child whose count is past the children written (an edit took some away, or a file states too many) is among what is left: it comes after the last of them.
    pub(super) fn close(self, out: &mut String) {
        for (_, text) in &self.beside {
            out.push_str(text);
        }
        out.push_str(&self.tags.close);
    }
}
