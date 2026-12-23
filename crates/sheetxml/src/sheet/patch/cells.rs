//! The modelled cells of an element, the places new cells go, and the element's rebuilt children.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_container::xml::{El, Node};
use diacraft_doc::{CellPlace, Cells, first_ten_rank};

use super::{PatchError, is_ours};
use crate::sheet::ns::{Scope, Vocabulary};
use crate::sheet::passthrough::is_blank;

/// The cell elements the reader modelled: a `Cell` of this vocabulary with a name, the first of that name, checked against the cells of the baseline model.
pub(super) fn modelled_cells<V: Vocabulary>(el: &El, sc: &Scope<V>, base: &Cells) -> Result<HashMap<String, usize>, PatchError> {
    let mut first: HashMap<String, usize> = HashMap::new();
    for (i, node) in el.children.iter().enumerate() {
        if let Node::El(c) = node {
            let csc = sc.enter(c);
            if is_ours(c, &csc, "Cell")
                && let Some(name) = c.attr("N").filter(|n| !n.is_empty())
            {
                first.entry(name.to_owned()).or_insert(i);
            }
        }
    }
    if first.len() != base.len() || !base.keys().all(|k| first.contains_key(k.as_str())) {
        return Err(PatchError::Mismatch("a sheet does not hold the cells the model was read from"));
    }
    Ok(first)
}

/// Where each new cell goes, as the index of the child it goes before: the cells that stay are the modelled cells not removed, in the order of the element.
pub(super) fn new_cell_places(
    children: &[Node],
    first: &HashMap<String, usize>,
    remove: &HashSet<usize>,
    added: Vec<(&str, Node)>,
    place: CellPlace<'_>,
) -> BTreeMap<usize, Vec<Node>> {
    let mut kept: Vec<(usize, &str)> = first.iter().filter(|(_, i)| !remove.contains(*i)).map(|(name, i)| (*i, name.as_str())).collect();
    kept.sort_unstable_by_key(|(i, _)| *i);
    let first_section = children.iter().position(|n| matches!(n, Node::El(e) if e.is("Section")));
    // Ahead of every cell: before the first one, and with none before the first section; with none, first.
    let ahead = kept.first().map(|(i, _)| *i).or(first_section).unwrap_or(0);
    // After the last cell that stays.
    let after = kept.last().map_or(ahead, |(i, _)| i + 1);
    // The cells of the ten that the element begins with.
    let leading: Vec<(usize, usize)> = match place {
        CellPlace::Sheet => kept.iter().map_while(|(i, name)| first_ten_rank(name).map(|rank| (*i, rank))).collect(),
        CellPlace::Section | CellPlace::Row(_) => Vec::new(),
    };
    let mut at: BTreeMap<usize, Vec<Node>> = BTreeMap::new();
    for (name, node) in added {
        let rank = first_ten_rank(name).filter(|_| place == CellPlace::Sheet);
        let before = match rank {
            Some(rank) => leading.iter().rfind(|(_, held)| *held < rank).map_or(ahead, |(i, _)| i + 1),
            None => after,
        };
        at.entry(before).or_default().push(node);
    }
    at
}

/// Rebuilds the children of `el`: new cells go before the child at their place, removed cells go with the white space before them, and the others keep their order.
pub(super) fn rebuild_cell_children(el: &mut El, remove: &HashSet<usize>, mut at: BTreeMap<usize, Vec<Node>>) {
    let old = std::mem::take(&mut el.children);
    let mut out: Vec<Node> = Vec::with_capacity(old.len() + at.values().map(Vec::len).sum::<usize>());
    for (i, node) in old.into_iter().enumerate() {
        if let Some(new) = at.remove(&i) {
            out.extend(new);
        }
        if remove.contains(&i) {
            if matches!(out.last(), Some(Node::Text(t)) if is_blank(t)) {
                out.pop();
            }
            continue;
        }
        out.push(node);
    }
    out.extend(at.into_values().flatten());
    el.children = out;
}
