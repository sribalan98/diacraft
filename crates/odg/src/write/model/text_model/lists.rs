//! The lists round the paragraphs of a text as they are opened, continued and closed, and what stood in them beside the paragraphs.

use diacraft_container::xml::escape::minimal_text;
use diacraft_doc::{OdfListLevel, RawElement, RawNode, count_read_here};

use super::list_element::ListElement;
use super::{MAX_LIST_LEVELS, WORDS_LIST_DEPTH, WORDS_LIST_LEVELS, bare, refuse};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::{MOST_KEPT_PER_SHAPE, WORDS_KEPT_BIG};
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::model::bounded;

/// How the lists round a paragraph are written: the elements it opens at a depth.
pub(super) struct Want {
    pub(super) list: Option<ListElement>,
    pub(super) item: Option<ListElement>,
}

/// One level of the lists open.
pub(super) struct Level {
    list: ListElement,
    /// The item open at this level.
    item: Option<ListElement>,
}

impl Level {
    /// What stood in the open item before the paragraph about to be written in it.
    pub(super) fn next_paragraph(&mut self, out: &mut String) {
        if let Some(item) = &mut self.item {
            item.next_child(out);
        }
    }
}

impl Editor<'_, '_> {
    /// The lists a held paragraph was in, as they are written.
    pub(super) fn held_levels(&mut self, levels: &[OdfListLevel], page: &ScanPage, pfx: &Pfx, limit: usize) -> Result<Vec<Want>, WriteError> {
        if levels.len() > MAX_LIST_LEVELS {
            return refuse(WORDS_LIST_LEVELS);
        }
        if levels.len() > limit {
            return refuse(WORDS_LIST_DEPTH);
        }
        self.work.charge_steps(levels.len().saturating_mul(2))?;
        let mut out: Vec<Want> = Vec::with_capacity(levels.len());
        for level in levels {
            let list = level.list.as_deref().map(|shell| self.list_element(shell, "list", page, pfx)).transpose()?;
            let item = level.item.as_deref().map(|shell| self.list_element(shell, "list-item", page, pfx)).transpose()?;
            out.push(Want { list, item });
        }
        Ok(out)
    }

    /// The held element `shell` of a list or an item (`local`), and what it holds beside its paragraphs. A child of a namespace that is not known here is said.
    fn list_element(&mut self, shell: &RawElement, local: &str, page: &ScanPage, pfx: &Pfx) -> Result<ListElement, WriteError> {
        let tags = self.shell_tags(shell, None, page, pfx)?.unwrap_or_else(|| bare(&pfx.text, local));
        let mut made = ListElement::of(tags);
        if shell.children.is_empty() {
            return Ok(made);
        }
        self.work.charge_steps(shell.children.len())?;
        if !bounded(shell.children.iter(), MOST_KEPT_PER_SHAPE) {
            return refuse(WORDS_KEPT_BIG);
        }
        let mut before = 0usize;
        for node in &shell.children {
            if let Some(read) = count_read_here(node) {
                before = before.saturating_add(read);
            } else if let Some(text) = self.beside_markup(node, page, pfx)? {
                made.beside.push_back((before, text));
            }
        }
        Ok(made)
    }

    /// The markup of a node held in an element of the text, `None` for one that is none (white space, or a node said to be left out).
    fn beside_markup(&mut self, node: &RawNode, page: &ScanPage, pfx: &Pfx) -> Result<Option<String>, WriteError> {
        let text = match node {
            RawNode::Element(el) => self.kept_element(el, page, pfx)?.map(|(text, _)| text),
            RawNode::Text(text) if text.trim().is_empty() => return Ok(None),
            _ => None,
        };
        if text.is_none() {
            self.texts.unbound = self.texts.unbound.saturating_add(1);
        }
        Ok(text)
    }

    /// What is inside the held element `shell` of a field or of white space, as markup, when the element holds its children; `None` for one that holds none. `shown` is what the model shows there: where
    /// it is not the characters the element holds, it is written in place of them, before the elements.
    pub(super) fn inside_of(&mut self, shell: &RawElement, shown: Option<&str>, page: &ScanPage, pfx: &Pfx) -> Result<Option<String>, WriteError> {
        if shell.children.is_empty() {
            return Ok(None);
        }
        self.work.charge_steps(shell.children.len())?;
        if !bounded(shell.children.iter(), MOST_KEPT_PER_SHAPE) {
            return refuse(WORDS_KEPT_BIG);
        }
        let characters = || shell.children.iter().filter_map(|node| if let RawNode::Text(text) = node { Some(&**text) } else { None });
        self.work.charge_copy(characters().map(str::len).fold(shown.map_or(0, str::len), usize::saturating_add), self.limits)?;
        let other = shown.filter(|shown| characters().collect::<String>() != *shown);
        let mut out = other.map(|shown| minimal_text(shown).to_string()).unwrap_or_default();
        for node in &shell.children {
            match node {
                RawNode::Text(text) if other.is_none() => out.push_str(&minimal_text(text)),
                RawNode::Text(_) => {}
                _ => out.push_str(&self.beside_markup(node, page, pfx)?.unwrap_or_default()),
            }
        }
        Ok(Some(out))
    }

    /// Opens and closes the lists between the paragraph just written and the next, so that the open ones are `want` (see [`Want`]).
    pub(super) fn lists(&mut self, out: &mut String, stack: &mut Vec<Level>, want: Vec<Want>, text_prefix: &str) -> Result<(), WriteError> {
        let depth = want.len();
        for (i, Want { list, item }) in want.into_iter().enumerate() {
            self.work.charge_steps(1)?;
            if stack.len() > i && list.is_none() {
                let Some(item) = item else { continue };
                // A new item of the list open at this depth: what is deeper goes, and the item before it.
                close_down(out, stack, i + 1);
                if let Some(level) = stack.get_mut(i) {
                    if let Some(open) = level.item.take() {
                        open.close(out);
                    }
                    level.list.next_child(out);
                    out.push_str(&item.tags.open);
                    level.item = Some(item);
                }
                continue;
            }
            close_down(out, stack, i);
            // Open the list at this depth, a child of the item round it, and its item.
            let mut list = list.unwrap_or_else(|| ListElement::of(bare(text_prefix, "list")));
            let item = item.unwrap_or_else(|| ListElement::of(bare(text_prefix, "list-item")));
            if let Some(round) = stack.last_mut() {
                round.next_paragraph(out);
            }
            out.push_str(&list.tags.open);
            list.next_child(out);
            out.push_str(&item.tags.open);
            stack.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the lists of a text", max: depth as u64 })?;
            stack.push(Level { list, item: Some(item) });
        }
        close_down(out, stack, depth);
        Ok(())
    }
}

/// Closes the lists open deeper than `to`.
fn close_down(out: &mut String, stack: &mut Vec<Level>, to: usize) {
    while stack.len() > to {
        if let Some(level) = stack.pop() {
            if let Some(item) = level.item {
                item.close(out);
            }
            level.list.close(out);
        }
    }
}

/// How many children the lists `levels` of a held paragraph hold beside the paragraphs: what a paragraph written without them leaves out.
pub(super) fn beside_paragraphs(levels: &[OdfListLevel]) -> usize {
    let shells = levels.iter().flat_map(|level| [level.list.as_deref(), level.item.as_deref()]).flatten();
    shells.map(|shell| shell.children.iter().filter(|node| count_read_here(node).is_none()).count()).sum()
}
