//! The pages of a list by the name a link names them by, and the names they have now, by position (the two lists are in the same order).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;

/// The pages of a list by the name a link names them by, and the names they have now, by position (the two lists are in the same order).
pub(super) struct Targets {
    /// By `Name`: the first page that has it.
    by_name: HashMap<Arc<str>, usize>,
    /// By `NameU`: the first page that has it.
    by_universal: HashMap<Arc<str>, usize>,
    /// The `Name` and `NameU` each page has now.
    now: Vec<(Arc<str>, Option<Arc<str>>)>,
    /// The `Name` and `NameU` each page had.
    was: Vec<(Arc<str>, Option<Arc<str>>)>,
}

impl Targets {
    pub(super) fn of(was: &Document, now: &Document) -> Targets {
        let (mut by_name, mut by_universal) = (HashMap::new(), HashMap::new());
        let names =
            |doc: &Document| -> Vec<(Arc<str>, Option<Arc<str>>)> { doc.pages.iter().map(|p| (Arc::clone(&p.name), p.name_u.clone())).collect() };
        let was_names = names(was);
        for (at, (name, universal)) in was_names.iter().enumerate() {
            by_name.entry(Arc::clone(name)).or_insert(at);
            if let Some(u) = universal {
                by_universal.entry(Arc::clone(u)).or_insert(at);
            }
        }
        Targets { by_name, by_universal, now: names(now), was: was_names }
    }

    /// The new name of the page that `name` names as the link of a drawing does (by its `Name`, else by its `NameU`); `None` when no page is named so, or the page has the name still.
    fn new_name(&self, name: &str) -> Option<Arc<str>> {
        if let Some(&at) = self.by_name.get(name) {
            let (was, now) = (self.was.get(at)?, self.now.get(at)?);
            return (was.0 != now.0).then(|| Arc::clone(&now.0));
        }
        let at = *self.by_universal.get(name)?;
        let (was, now) = (self.was.get(at)?.1.as_ref()?, self.now.get(at)?.1.as_ref()?);
        (was != now).then(|| Arc::clone(now))
    }

    /// `text`, the `SubAddress` of a link of this drawing, with the page it names given its new name; `None` when it names no page that was renamed. The page is the whole text, else the text up
    /// to a slash (the first that names a page: a page's name may hold a slash), as a click finds it, and the blanks round the text stay.
    pub(super) fn followed(&self, text: &str) -> Option<String> {
        let lead = text.len() - text.trim_start().len();
        let body = text.trim();
        if body.is_empty() {
            return None;
        }
        let ends = std::iter::once(body.len()).chain(body.match_indices('/').map(|(at, _)| at).take(64));
        for end in ends {
            let name = body.get(..end)?;
            let found = self.by_name.contains_key(name) || self.by_universal.contains_key(name);
            if !found {
                continue;
            }
            let new = self.new_name(name)?;
            let mut out = String::with_capacity(text.len() + new.len());
            out.push_str(text.get(..lead)?);
            out.push_str(&new);
            out.push_str(text.get(lead + end..)?);
            return Some(out);
        }
        None
    }
}
