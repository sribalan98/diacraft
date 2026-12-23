//! The phases of the plan of the lists of one page.

use std::collections::{HashMap, HashSet};

use crate::write::WriteError;
use crate::write::changes::compare::PageDiff;
use crate::write::changes::plan::{filled, longest_run};
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{ScanPage, ScanShape};
use crate::write::splice::shapes::regroup::{Item, ListAt, Tree, starved};

use super::{Lists, Put, element};

/// What a list of the file holds in file order, what is fixed in it, and the place of each element.
type FileList = (Vec<u32>, Vec<u32>, HashMap<u32, usize>);

/// The elements that stay in the lists the tree does not hold, the elements of the file by parent, and the home list of each element of the model.
type StayingLists = (Vec<Vec<u32>>, Vec<Vec<u32>>, HashMap<u32, ListAt>);

impl<'d> Lists<'_, '_, '_, 'd> {
    /// What the list holds in the file, in file order, and what of it stays in the list.
    pub(super) fn file_list_file(&mut self, list: u32, items: &'d [Item]) -> Result<FileList, WriteError> {
        let file: Vec<u32> = self.file_kids.get(list as usize).cloned().unwrap_or_default();
        self.ed.work.charge_steps(file.len().saturating_add(items.len()))?;
        let fixed: Vec<u32> = self.children.get(list as usize).cloned().unwrap_or_default();
        let place: HashMap<u32, usize> = file.iter().enumerate().map(|(i, o)| (*o, i)).collect();
        Ok((file, fixed, place))
    }

    /// The shapes of the model that are in this list in the file too, by the places they had: the longest run that keeps its order stays.
    pub(super) fn file_list_stay(items: &'d [Item], place: &HashMap<u32, usize>) -> HashSet<u32> {
        let own: Vec<(u32, usize)> = items
            .iter()
            .filter_map(|item| match item {
                Item::File(ord) => place.get(ord).map(|p| (*ord, *p)),
                Item::New(_) => None,
            })
            .collect();
        let positions: Vec<usize> = own.iter().map(|(_, p)| *p).collect();
        let run: HashSet<usize> = longest_run(&positions).into_iter().collect();
        own.iter().filter(|(_, p)| run.contains(p)).map(|(o, _)| *o).collect()
    }

    /// Where the list starts: before its first element, or, behind a face that is first, after it; an empty element is opened.
    pub(super) fn file_list_start(
        &self,
        list: u32,
        items: &'d [Item],
        group: Option<ScanShape>,
        (file, fixed): (&[u32], &[u32]),
        stay: &HashSet<u32>,
    ) -> Result<(bool, usize, usize), WriteError> {
        let scan = self.scan;
        let empty = group.is_some_and(|g| g.close_start == g.end);
        let face_first = list != 0 && self.faces.contains(&list.saturating_add(1)) && fixed.first().copied() == Some(list.saturating_add(1));
        let start = match group {
            None => file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or_else(|| scan.first_place.unwrap_or(scan.open.1)),
            Some(g) if empty => g.open.1.saturating_sub(2),
            Some(g) if face_first => element(scan, list + 1).map(|s| s.end).unwrap_or(g.close_start),
            Some(g) => file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or(g.close_start),
        };
        let first_stayer = items.iter().find_map(|item| match item {
            Item::File(ord) if stay.contains(ord) => Some(*ord),
            _ => None,
        });
        let before_first = match first_stayer {
            Some(ord) => element(scan, ord)?.lead,
            None => start,
        };
        Ok((empty, start, before_first))
    }

    /// A face added behind the members goes first.
    pub(super) fn file_list_behind(
        &mut self,
        list: u32,
        items: &'d [Item],
        group: Option<ScanShape>,
        empty: bool,
        (file, start): (&[u32], usize),
    ) -> Result<Vec<Put>, WriteError> {
        let scan = self.scan;
        let mut puts: Vec<Put> = Vec::new();
        if empty && !items.is_empty() {
            let g = group.ok_or(WriteError::Mismatch("a page has no group to open"))?;
            self.ed.splicer.insert(g.open.1.saturating_sub(2), ">".to_owned());
        }
        if let Some(edit) = self.added.get(&list).copied().filter(|e| e.now.as_ref().is_some_and(|n| n.face.behind)) {
            let at = if empty { start } else { file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or(start) };
            self.add_face(list, edit, at, &mut puts)?;
        }
        Ok(puts)
    }

    /// The kept elements that go in front of a shape, by the shape: found once, so that a list of many shapes does not look through all of them for each.
    pub(super) fn file_list_kept_forward(
        &mut self,
        list: u32,
        items: &'d [Item],
        kept_here: &[(Option<u32>, u32)],
        stay: &HashSet<u32>,
        before_first: usize,
        puts: &mut Vec<Put>,
    ) -> Result<Option<usize>, WriteError> {
        let scan = self.scan;
        self.ed.work.charge_steps(kept_here.len())?;
        let mut before_shape: HashMap<u32, Vec<u32>> = HashMap::new();
        for &(before, kept) in kept_here {
            if let Some(ord) = before {
                before_shape.entry(ord).or_default().push(kept);
            }
        }
        let mut anchor: Option<usize> = None;
        for item in items {
            if let Item::File(ord) = item
                && stay.contains(ord)
            {
                anchor = Some(scan.unit(element(scan, *ord)?).1);
                continue;
            }
            let at = anchor.unwrap_or(before_first);
            // The kept elements that go in front of this shape go where it does, before it.
            if let Item::File(ord) = item {
                for &kept in before_shape.get(ord).map_or(&[][..], Vec::as_slice) {
                    self.put(list, Item::File(kept), at, puts)?;
                }
            }
            self.put(list, *item, at, puts)?;
        }
        Ok(anchor)
    }

    /// The kept elements with no shape of theirs to go before, at the end of what the list is given.
    pub(super) fn file_list_kept_rest(
        &mut self,
        list: u32,
        kept_here: &[(Option<u32>, u32)],
        stay: &HashSet<u32>,
        (before_first, anchor): (usize, Option<usize>),
        puts: &mut Vec<Put>,
    ) -> Result<(), WriteError> {
        let scan = self.scan;
        for &(before, kept) in kept_here.iter().filter(|(b, _)| b.is_none_or(|o| stay.contains(&o))) {
            let at = match before {
                Some(o) => element(scan, o)?.lead,
                None => anchor.unwrap_or(before_first),
            };
            self.put(list, Item::File(kept), at, puts)?;
        }
        Ok(())
    }

    /// The elements of the list as the document will hold them: what stays where it is, and what is put among it.
    pub(super) fn file_list_order(&mut self, list: u32, fixed: &[u32], stay: &HashSet<u32>, puts: &[Put]) -> Result<(), WriteError> {
        let scan = self.scan;
        let mut order: Vec<(usize, u8, usize, u32)> = Vec::new();
        order.try_reserve_exact(fixed.len() + stay.len() + puts.len()).map_err(|_| starved(puts.len()))?;
        for ord in fixed.iter().copied().chain(stay.iter().copied()) {
            order.push((element(scan, ord)?.lead, 1, 0, ord));
        }
        order.extend(puts.iter().map(|p| (p.at, 0, p.seq, p.item)));
        order.sort_unstable();
        if let Some(slot) = self.children.get_mut(list as usize) {
            *slot = order.into_iter().map(|(_, _, _, ord)| ord).collect();
        }
        Ok(())
    }
}

/// The places of the top level, which a page with `draw:z-index` numbers its shapes by.
pub(super) fn top_level_places(ed: &mut Editor<'_, '_>, tree: &Tree, diff: &PageDiff, z: bool) -> Result<Vec<Option<i64>>, WriteError> {
    let top = tree.items(ListAt::Page).unwrap_or_default();
    ed.work.charge_steps(top.len())?;
    let mut place_of: HashMap<usize, i64> = HashMap::new();
    for (i, item) in top.iter().enumerate() {
        if let (Item::New(k), true) = (item, z) {
            place_of.insert(*k, i64::try_from(i).unwrap_or(i64::MAX));
        }
    }
    Ok((0..diff.new.len()).map(|k| place_of.get(&k).copied()).collect())
}

/// The elements that stay in the lists the tree does not hold, in file order: a kept wrapper's, and the lists of groups that are gone.
pub(super) fn staying_lists(scan: &ScanPage, tree: &Tree, gone: &[bool], new_shapes: usize) -> Result<StayingLists, WriteError> {
    let pseudo = scan.shapes.len() + 1;
    let mut children: Vec<Vec<u32>> = filled(pseudo + new_shapes, Vec::new())?;
    let homes = tree.homes();
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        if gone.get(i + 1).copied().unwrap_or(false) || homes.contains_key(&ord) {
            continue;
        }
        if let Some(list) = children.get_mut(shape.parent as usize) {
            list.try_reserve(1).map_err(|_| starved(scan.shapes.len()))?;
            list.push(ord);
        }
    }
    let mut file_kids: Vec<Vec<u32>> = filled(scan.shapes.len() + 1, Vec::new())?;
    for (i, shape) in scan.shapes.iter().enumerate() {
        if let Some(list) = file_kids.get_mut(shape.parent as usize) {
            list.try_reserve(1).map_err(|_| starved(scan.shapes.len()))?;
            list.push(u32::try_from(i + 1).unwrap_or(u32::MAX));
        }
    }
    Ok((children, file_kids, homes))
}
