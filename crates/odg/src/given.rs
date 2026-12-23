//! The names of groups that a file holds under another name (item 5): of several groups of a page that share a name, the first keeps it in
//! the file and each other is drawn as `<name>_<ID>`, so that its data can be found by a name of its own. The `group` entry of such a group says the name it was **given** beside the one it is
//! **drawn** with.
//!
//! **The writer works in the names of the file.** It puts them in the drawing before anything is made of it ([`take`]), as it takes the deleted-member markers out, so that the comparison with the file,
//! the keys of the entries and the stamps over the names of a group's members never meet a given name; the entries say the given names (`ext::docfile`). The reader puts them back once a page is read
//! ([`put_back`]) and keeps both names in the index, which is how the next save finds the name the file holds a group by.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Shape, ShapeList};

use crate::index::{PageShapes, ShapeIndex};

/// The two names of a group: the one the file draws it with (`draw:name`) and the one it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GivenName {
    /// The name the file holds the group by.
    pub drawn: Arc<str>,
    /// The name the drawing has for it.
    pub given: Arc<str>,
}

/// The walk of one page's groups.
struct Walk<'a> {
    page: u32,
    said: &'a GroupDrawn,
    names: Option<&'a PageShapes>,
    found: &'a mut Given,
}

/// The names to draw groups with in the place of their own, by the `ID` of the page and of the group ([`crate::WriteOptions::group_drawn`]).
pub type GroupDrawn = Arc<HashMap<(u32, u32), Arc<str>>>;

/// The groups of a drawing with two names, by the `ID` of the page and of the group.
pub(crate) type Given = HashMap<(u32, u32), GivenName>;

impl Walk<'_> {
    /// `list` with its groups, at any depth, under the names of the file; `None` when none changes. The depth is the model's own cap, and a list past it is left as it is.
    fn level(&mut self, list: &ShapeList, depth: usize) -> Option<ShapeList> {
        let mut out: Option<ShapeList> = None;
        for (at, shape) in list.iter().enumerate() {
            if shape.children.is_empty() {
                continue;
            }
            let children = if depth < MAX_SHAPE_DEPTH { self.level(&shape.children, depth.saturating_add(1)) } else { None };
            let drawn = self.drawn(shape);
            if children.is_none() && drawn.is_none() {
                continue;
            }
            let mut copy = Shape::clone(shape);
            if let Some(children) = children {
                copy.children = children;
            }
            if let Some(names) = drawn {
                rename(&mut copy, &names.given, &names.drawn);
            }
            // (The place is one of the list's own, so it is set.)
            let _ = out.get_or_insert_with(|| list.clone()).set(at, Arc::new(copy));
        }
        out
    }

    /// The names of the group `shape` when it takes the file's, with what is found of it noted.
    fn drawn(&mut self, shape: &Shape) -> Option<GivenName> {
        let given = shape.name_u.as_ref()?;
        let names = match self.said.get(&(self.page, shape.id)) {
            Some(drawn) => GivenName { drawn: Arc::clone(drawn), given: Arc::clone(given) },
            None => self.names?.given().get(&shape.id).filter(|names| names.given == *given)?.clone(),
        };
        if names.drawn == names.given {
            return None;
        }
        self.found.insert((self.page, shape.id), names.clone());
        Some(names)
    }
}

/// `doc` with each group under the name the file has for it, or is to have, and the groups that were given another. A group of `said` takes the name it is to be drawn with. One that the file of `index`
/// holds under another name than its given one takes that name, while it still has the name it was given: a person's change of the name is a change. `None` for the drawing when no name changes.
pub(crate) fn take(doc: &Document, index: Option<&ShapeIndex>, said: &GroupDrawn) -> (Option<Document>, Given) {
    let mut found = Given::new();
    let held: HashMap<u32, &PageShapes> = index
        .into_iter()
        .flat_map(|index| (0..index.pages()).filter_map(|at| index.page(at)))
        .filter(|page| !page.given().is_empty())
        .filter_map(|page| page.page_id().map(|id| (id, page)))
        .collect();
    if held.is_empty() && said.is_empty() {
        return (None, found);
    }
    let told: std::collections::HashSet<u32> = said.keys().map(|(page, _)| *page).collect();
    let mut out: Option<Document> = None;
    for (at, page) in doc.pages.iter().enumerate() {
        let names = held.get(&page.id).copied();
        if names.is_none() && !told.contains(&page.id) {
            continue;
        }
        let mut walk = Walk { page: page.id, said, names, found: &mut found };
        let Some(shapes) = walk.level(&page.shapes, 1) else { continue };
        if let Some(slot) = out.get_or_insert_with(|| doc.clone()).pages.get_mut(at) {
            Arc::make_mut(slot).shapes = shapes;
        }
    }
    (out, found)
}

/// Gives the groups of a page just read, by their `ID` in `names`, the names they were given: `Name` and `NameU`.
pub(crate) fn put_back(shapes: &mut [Arc<Shape>], names: &HashMap<u32, GivenName>) {
    if names.is_empty() {
        return;
    }
    for shape in shapes {
        put_back_in(shape, names, 1);
    }
}

fn put_back_in(shape: &mut Arc<Shape>, names: &HashMap<u32, GivenName>, depth: usize) {
    if shape.children.is_empty() {
        return;
    }
    if let Some(found) = names.get(&shape.id) {
        rename(Arc::make_mut(shape), &found.drawn, &found.given);
    }
    if depth >= MAX_SHAPE_DEPTH || !shape.children.iter().any(|member| !member.children.is_empty()) {
        return;
    }
    let members = &mut Arc::make_mut(shape).children;
    for at in 0..members.len() {
        if members.get(at).is_some_and(|member| !member.children.is_empty())
            && let Some(member) = members.get_mut(at)
        {
            put_back_in(member, names, depth.saturating_add(1));
        }
    }
}

/// Gives `shape` the name `to` in place of `from`, in `NameU` and in `Name` where it holds the same.
fn rename(shape: &mut Shape, from: &Arc<str>, to: &Arc<str>) {
    if shape.name.as_ref() == Some(from) {
        shape.name = Some(Arc::clone(to));
    }
    shape.name_u = Some(Arc::clone(to));
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/given/tests.rs"]
mod tests;
