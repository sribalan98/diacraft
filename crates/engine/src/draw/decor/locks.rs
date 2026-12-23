//! What a design command asks once it has made its change: whether a shape it wrote is on a locked layer.

use std::collections::HashMap;

use diacraft_doc::{Document, Shape, ShapeList};

use super::host_of;
use crate::draw::{Problem, layers};

/// The shapes of `list`, a group's members at any depth among them.
fn all(list: &ShapeList) -> Vec<&Shape> {
    let mut found = Vec::new();
    let mut lists = vec![list];
    while let Some(list) = lists.pop() {
        for shape in list.iter() {
            lists.push(&shape.children);
            found.push(shape.as_ref());
        }
    }
    found
}

/// Refuses in words, naming the shape, a change that removed or rewrote a shape of `page`'s design page that is on a locked layer. `before` is the drawing as it was and
/// `after` as the change left it. A shared design is changed on a copy that keeps its shapes' `ID`s: the original's shapes are judged by what the copy holds.
pub(crate) fn refuse_written(before: &Document, after: &Document, page: u32) -> Result<(), Problem> {
    let Some(host) = host_of(before, page) else { return Ok(()) };
    let copy = after.page(page).and_then(|p| p.back_page).filter(|back| before.page(*back).is_none());
    let kept: HashMap<u32, &Shape> =
        after.page(copy.unwrap_or(host)).map_or_else(HashMap::new, |p| all(&p.shapes).into_iter().map(|s| (s.id, s)).collect());
    let written: Vec<u32> =
        before.page(host).map_or_else(Vec::new, |p| all(&p.shapes).into_iter().filter(|s| kept.get(&s.id) != Some(s)).map(|s| s.id).collect());
    match layers::first_locked(before, host, &written)? {
        Some((id, layer)) => Err(Problem::bad(layers::locked_words(id, &layer))),
        None => Ok(()),
    }
}
