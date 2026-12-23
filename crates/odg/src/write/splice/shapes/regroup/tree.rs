//! The page's lists of shapes as the model has them, the page's own first and each group's after the list that holds the group.

use super::super::super::super::changes::compare::NewShape;
use super::super::super::super::{WriteError, WriteWork};
use crate::index::PageShapes;
use crate::write::splice::shapes::regroup::Item;
use crate::write::splice::shapes::regroup::ListAt;
use crate::write::splice::shapes::regroup::starved;
use diacraft_doc::{Page, ShapeList};
use std::collections::{HashMap, HashSet};

/// The page's lists of shapes as the model has them, the page's own first and each group's after the list that holds the group.
#[derive(Debug)]
pub(crate) struct Tree {
    pub(in crate::write) lists: Vec<(ListAt, Vec<Item>)>,
    /// The place of each list among `lists`.
    index: HashMap<ListAt, usize>,
}

impl Tree {
    /// The tree of `page` as the model has it: `held` the file's elements by `ID`, `new` the shapes the file lacks (those of `replaced` groups among them). One step for each shape.
    pub(crate) fn of(page: &Page, held: &PageShapes, replaced: &HashSet<u32>, new: &[NewShape], work: &mut WriteWork) -> Result<Tree, WriteError> {
        let new_at: HashMap<u32, usize> = new.iter().enumerate().map(|(k, n)| (n.shape.id, k)).collect();
        let mut lists: Vec<(ListAt, Vec<Item>)> = Vec::new();
        let mut pending: Vec<(ListAt, &ShapeList)> = vec![(ListAt::Page, &page.shapes)];
        while let Some((at, shapes)) = pending.pop() {
            work.charge_steps(shapes.len())?;
            let mut items = Vec::new();
            items.try_reserve_exact(shapes.len()).map_err(|_| starved(shapes.len()))?;
            for shape in shapes {
                let item = match (new_at.get(&shape.id), held.ordinal(shape.id).filter(|_| !replaced.contains(&shape.id))) {
                    (Some(k), _) => Item::New(*k),
                    (None, Some(ord)) => Item::File(ord),
                    (None, None) => return Err(WriteError::Mismatch("a shape of the drawing is neither the file's nor new")),
                };
                items.push(item);
                if !shape.children.is_empty() {
                    let list = match item {
                        Item::File(ord) => ListAt::File(ord),
                        Item::New(k) => ListAt::New(k),
                    };
                    pending.try_reserve(1).map_err(|_| starved(pending.len()))?;
                    pending.push((list, &shape.children));
                }
            }
            lists.try_reserve(1).map_err(|_| starved(lists.len()))?;
            lists.push((at, items));
        }
        let mut index = HashMap::new();
        index.try_reserve(lists.len()).map_err(|_| starved(lists.len()))?;
        index.extend(lists.iter().enumerate().map(|(i, (at, _))| (*at, i)));
        Ok(Tree { lists, index })
    }

    /// The list each element of the file that is a shape of the model is in, by its ordinal.
    pub(super) fn homes(&self) -> HashMap<u32, ListAt> {
        self.lists
            .iter()
            .flat_map(|(at, items)| {
                items.iter().filter_map(|item| match item {
                    Item::File(ord) => Some((*ord, *at)),
                    Item::New(_) => None,
                })
            })
            .collect()
    }

    pub(super) fn items(&self, at: ListAt) -> Option<&[Item]> {
        self.index.get(&at).and_then(|i| self.lists.get(*i)).map(|(_, items)| items.as_slice())
    }
}
