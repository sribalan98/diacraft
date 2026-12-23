//! The plan of the lists of one page.
mod phases;

use super::super::super::super::WriteError;

use super::super::super::super::changes::compare::{FaceEdit, PageDiff};

use super::super::super::super::elements::frame::Editor;

use super::super::super::super::changes::plan::{FacePlan, filled, write_face};

use super::super::super::super::markup::scan::{ScanPage, ScanShape};

use super::super::super::super::elements::shapes::NewWrote;

use super::super::super::attrs::TagEdit;

use crate::index::PageShapes;

use crate::read::values::names::Ns;

use crate::write::splice::shapes::regroup::Item;

use crate::write::splice::shapes::regroup::ListAt;

use crate::write::splice::shapes::regroup::Tree;

use crate::write::splice::shapes::regroup::starved;

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use std::collections::{HashMap, HashSet};

/// The words of a refusal of a move that would put an element where one of its XML prefixes names something else.
const WORDS_NAMESPACES: &str = "a shape moved into or out of a group that declares XML namespaces of its own that the shape's element uses";

/// The plan of the lists of one page.
struct Lists<'e, 'p, 's, 'd> {
    ed: &'e mut Editor<'p, 's>,
    pub(super) scan: &'d ScanPage,
    diff: &'d PageDiff,
    tree: &'d Tree,
    /// The list each element of the file that is a shape of the model is in.
    homes: HashMap<u32, ListAt>,
    /// The elements of the file by the element that holds them (0 the page), in file order.
    file_kids: Vec<Vec<u32>>,
    /// The faces of groups of the file that stay.
    faces: HashSet<u32>,
    /// The faces the save writes anew, by their group.
    added: HashMap<u32, &'d FaceEdit>,
    /// The text of each new shape (a new group with elements of the file in it: its start tag and what goes before its members).
    texts: Vec<Option<String>>,
    wrote: Vec<NewWrote>,
    /// The first place number of a new shape.
    pseudo: usize,
    /// The declarations each group of the file makes on its start tag, read once.
    declared: HashMap<u32, Vec<(String, String)>>,
    /// The declarations each group of the file makes once the save is done with it, by the group: its own, and those it is given for the groups it leaves, read once.
    bound: HashMap<u32, Vec<(String, String)>>,
    /// The list each new group stands in.
    new_homes: HashMap<usize, ListAt>,
    pub(super) children: Vec<Vec<u32>>,
    seq: usize,
}

/// The elements of the page as the save leaves them, by list: `children[0]` the page's top level, `children[ord]` the group of the file with that ordinal, `children[n + 1 + k]` the new group
/// at place `k`, and after them the faces added; and what was written of each new shape.
pub(in crate::write) struct Placed {
    pub children: Vec<Vec<u32>>,
    pub wrote: Vec<NewWrote>,
}

/// Where an element goes in a list of the file: before what stands at `at` in the source; `seq` keeps the order of those put at one place.
struct Put {
    at: usize,
    seq: usize,
    item: u32,
}

/// What is still to emit at a place.
enum Emit {
    Item(Item),
    Text(String),
}

/// The elements the model does not hold that move out of groups taken apart, by the list they go to: each with the element of the model it goes in front of, or `None` for the list's end.
type MovedKept = HashMap<u32, Vec<(Option<u32>, u32)>>;

impl<'d> Lists<'_, '_, '_, 'd> {
    /// The elements the model does not hold that move out of a group taken apart, by the list they go to and the element of the file they go beside: `(list, before, element)`, where `before`
    /// is the element of the model they go in front of, or `None` for the end of the list.
    fn kept_moved_out(&mut self, held: &PageShapes, gone: &[bool]) -> Result<MovedKept, WriteError> {
        let is_gone = |ord: u32| gone.get(ord as usize).copied().unwrap_or(false);
        let mut out = MovedKept::new();
        let scan = self.scan;
        for &ord in held.kept() {
            let shape = element(scan, ord)?;
            if shape.parent == 0 || is_gone(ord) || !is_gone(shape.parent) {
                continue;
            }
            // The list it goes to: the first list up from the group that stays.
            let mut list = shape.parent;
            let mut steps = 0usize;
            while list != 0 && is_gone(list) {
                list = element(scan, list)?.parent;
                steps += 1;
                if steps > scan.shapes.len() {
                    return Err(WriteError::Mismatch("a kept element is inside no list"));
                }
            }
            let at = if list == 0 { ListAt::Page } else { ListAt::File(list) };
            // The sibling after it that goes to the same list: it goes in front of that one; else at the end.
            let siblings = self.file_kids.get(shape.parent as usize).map_or(&[][..], Vec::as_slice);
            let from = siblings.partition_point(|o| *o <= ord);
            let after = siblings.get(from..).unwrap_or_default();
            self.ed.work.charge_steps(after.len())?;
            let before = after.iter().copied().find(|o| self.homes.get(o) == Some(&at));
            out.entry(list).or_default().push((before, ord));
        }
        Ok(out)
    }

    /// The elements of a list of the file (`list` 0 for the page): what stays, what goes after what, and the face of the group.
    fn file_list(&mut self, list: u32, items: &'d [Item], moved_kept: &MovedKept) -> Result<(), WriteError> {
        let scan = self.scan;
        let group = if list == 0 { None } else { Some(*element(scan, list)?) };
        let (file, fixed, place) = self.file_list_file(list, items)?;
        let stay = Self::file_list_stay(items, &place);
        let (empty, start, before_first) = self.file_list_start(list, items, group, (&file, &fixed), &stay)?;
        let added = self.added.get(&list).copied();
        let mut puts = self.file_list_behind(list, items, group, empty, (&file, start))?;
        let kept_here = moved_kept.get(&list).map_or(&[][..], Vec::as_slice);
        let anchor = self.file_list_kept_forward(list, items, kept_here, &stay, before_first, &mut puts)?;
        self.file_list_kept_rest(list, kept_here, &stay, (before_first, anchor), &mut puts)?;
        if let Some(edit) = added.filter(|e| e.now.as_ref().is_some_and(|n| !n.face.behind)) {
            let at = if empty { start } else { group.map_or(start, |g| g.close_start) };
            self.add_face(list, edit, at, &mut puts)?;
        }
        if let Some(g) = group.filter(|_| empty && !items.is_empty()) {
            let name = self.qname(&g)?;
            let at = g.open.1.saturating_sub(2);
            self.ed.splicer.insert(at, format!("</{name}>"));
            self.ed.splicer.remove(at, g.open.1);
        }
        self.file_list_order(list, &fixed, &stay, &puts)
    }

    /// The qualified name of the element, as written.
    fn qname(&self, shape: &ScanShape) -> Result<String, WriteError> {
        let bytes = self.ed.bytes.get(shape.open.0.saturating_add(1)..shape.open.1).unwrap_or_default();
        let name: Vec<u8> = bytes.iter().copied().take_while(|b| !b.is_ascii_whitespace() && *b != b'/' && *b != b'>').collect();
        String::from_utf8(name).map_err(|_| WriteError::Mismatch("an element's name is not text"))
    }

    /// Puts `item` at `at` of the source, in the list `list` of the file, noting the element it is for the list's order.
    fn put(&mut self, list: u32, item: Item, at: usize, puts: &mut Vec<Put>) -> Result<(), WriteError> {
        let number = self.number(item);
        let chain = self.chain(list)?;
        self.emit(item, at, &chain)?;
        self.seq += 1;
        puts.try_reserve(1).map_err(|_| starved(puts.len()))?;
        puts.push(Put { at, seq: self.seq, item: number });
        Ok(())
    }

    fn number(&self, item: Item) -> u32 {
        match item {
            Item::File(ord) => ord,
            Item::New(k) => u32::try_from(self.pseudo + k).unwrap_or(u32::MAX),
        }
    }

    /// The groups of the file around an element in the list `list` of the file, the list's own among them.
    fn chain(&mut self, list: u32) -> Result<HashSet<u32>, WriteError> {
        let mut out = HashSet::new();
        let mut at = list;
        while at != 0 && out.insert(at) {
            at = match self.homes.get(&at) {
                Some(ListAt::File(up)) => *up,
                _ => 0,
            };
            self.ed.work.charge_steps(1)?;
        }
        Ok(out)
    }

    /// Emits `item` at `at`, where the groups of the file around it are `chain`: an element of the file is moved there, a new shape is written there, and a new group with elements of the file
    /// in it is written around them. A stack of what is still to emit, so no tree makes it recurse.
    fn emit(&mut self, item: Item, at: usize, chain: &HashSet<u32>) -> Result<(), WriteError> {
        let tree = self.tree;
        let mut stack: Vec<Emit> = vec![Emit::Item(item)];
        while let Some(next) = stack.pop() {
            match next {
                Emit::Text(text) => self.ed.splicer.insert(at, text),
                Emit::Item(Item::File(ord)) => {
                    let shape = *element(self.scan, ord)?;
                    self.declarations(&shape, chain)?;
                    self.ed.splicer.move_unit(self.scan.unit(&shape), at);
                }
                Emit::Item(Item::New(k)) => {
                    let text = self.texts.get_mut(k).and_then(Option::take).ok_or(WriteError::Mismatch("a new shape is put twice"))?;
                    self.ed.splicer.insert(at, text);
                    let Some(tail) = self.wrote.get_mut(k).and_then(|w| w.tail.take()) else { continue };
                    let members = tree.items(ListAt::New(k)).unwrap_or_default();
                    stack.try_reserve(members.len() + 1).map_err(|_| starved(members.len()))?;
                    stack.push(Emit::Text(tail));
                    stack.extend(members.iter().rev().map(|m| Emit::Item(*m)));
                }
            }
        }
        Ok(())
    }

    /// Declares on the element of the file `shape`, which moves to a place whose groups of the file are `chain`, the prefixes the groups it leaves declare for it; and refuses a move into a
    /// group that binds a prefix the element uses.
    fn declarations(&mut self, shape: &ScanShape, chain: &HashSet<u32>) -> Result<(), WriteError> {
        // The groups around the element in the file, the nearest first.
        let mut left: Vec<u32> = Vec::new();
        let mut old: HashSet<u32> = HashSet::new();
        let mut at = shape.parent;
        while at != 0 && old.insert(at) {
            if !chain.contains(&at) {
                left.push(at);
            }
            at = element(self.scan, at)?.parent;
        }
        let entered: Vec<u32> = chain.iter().copied().filter(|g| !old.contains(g)).collect();
        if left.is_empty() && entered.is_empty() {
            return Ok(());
        }
        // What moves is the element with the hyperlinks round it: the outermost element of them declares.
        let outermost = self.scan.links_round(shape).last();
        let open = outermost.map_or(shape.open, |link| link.open);
        let mut own: HashSet<String> = self.declarations_of(open)?.into_iter().map(|(p, _)| p).collect();
        let bytes = self.ed.bytes;
        let unit = bytes.get(open.0..self.scan.unit(shape).1).unwrap_or_default();
        let end = open.1.saturating_sub(if outermost.is_none() && shape.close_start == shape.end { 2 } else { 1 });
        for group in left {
            for (prefix, uri) in self.declared_by(group)? {
                if prefix.is_empty() {
                    return Err(WriteError::Unsupported(WORDS_NAMESPACES));
                }
                if own.insert(prefix.clone()) {
                    self.ed.splicer.declare(open.0, end, &prefix, &uri);
                }
            }
        }
        for group in entered {
            for (prefix, _) in self.bound_by(group)? {
                let named = format!("{prefix}:");
                self.ed.work.charge_copy(unit.len(), self.ed.limits)?;
                if !own.contains(&prefix) && (prefix.is_empty() || unit.windows(named.len()).any(|w| w == named.as_bytes())) {
                    return Err(WriteError::Unsupported(WORDS_NAMESPACES));
                }
            }
        }
        Ok(())
    }

    /// The prefixes the start tag `open` declares, each with its URI.
    fn declarations_of(&mut self, open: (usize, usize)) -> Result<Vec<(String, String)>, WriteError> {
        let bytes = self.ed.bytes;
        self.ed.work.charge_attribute_bytes(open.1.saturating_sub(open.0))?;
        let mut spans: Vec<AttrSpan> = Vec::new();
        if tag_attributes(bytes, open.0, open.1, &mut spans).is_none() {
            return Err(WriteError::Mismatch("a start tag the writer cannot read the attributes of"));
        }
        Ok(spans
            .iter()
            .filter_map(|a| {
                let name = std::str::from_utf8(bytes.get(a.name.0..a.name.1)?).ok()?;
                let prefix = if name == "xmlns" { "" } else { name.strip_prefix("xmlns:")? };
                Some((prefix.to_owned(), crate::package::unescape(bytes.get(a.value.0..a.value.1)?)))
            })
            .collect())
    }

    /// The prefixes the group of the file binds when the save is done: those its start tag declares, and those the save declares on it if it moves out of groups that declare others
    /// ([`Self::declarations`]), so that a shape put into it in the same save is held to what its members will see.
    fn bound_by(&mut self, group: u32) -> Result<Vec<(String, String)>, WriteError> {
        if let Some(held) = self.bound.get(&group) {
            return Ok(held.clone());
        }
        let mut bound = self.declared_by(group)?;
        if let Some(home) = self.homes.get(&group).copied() {
            let chain = self.chain_of(home)?;
            let mut old: HashSet<u32> = HashSet::new();
            let mut at = element(self.scan, group)?.parent;
            while at != 0 && old.insert(at) {
                self.ed.work.charge_steps(1)?;
                if !chain.contains(&at) {
                    for (prefix, uri) in self.declared_by(at)? {
                        if bound.iter().all(|(own, _)| *own != prefix) {
                            bound.push((prefix, uri));
                        }
                    }
                }
                at = element(self.scan, at)?.parent;
            }
        }
        self.bound.insert(group, bound.clone());
        Ok(bound)
    }

    /// The groups of the file around an element in the list `at` of the model: [`Self::chain`] of the nearest group of the file, a new group having none of its own.
    fn chain_of(&mut self, at: ListAt) -> Result<HashSet<u32>, WriteError> {
        let mut at = at;
        for _ in 0..=self.new_homes.len() {
            match at {
                ListAt::Page => return Ok(HashSet::new()),
                ListAt::File(group) => return self.chain(group),
                ListAt::New(k) => at = self.new_homes.get(&k).copied().unwrap_or(ListAt::Page),
            }
        }
        Err(WriteError::Mismatch("a new group is inside itself"))
    }

    /// The prefixes that the start tag of the group of the file declares, and those the hyperlinks round it do: the innermost declaration of each.
    fn declared_by(&mut self, group: u32) -> Result<Vec<(String, String)>, WriteError> {
        if let Some(held) = self.declared.get(&group) {
            return Ok(held.clone());
        }
        let scan = self.scan;
        let shape = element(scan, group)?;
        let mut found = self.declarations_of(shape.open)?;
        for link in scan.links_round(shape) {
            for (prefix, uri) in self.declarations_of(link.open)? {
                if found.iter().all(|(own, _)| *own != prefix) {
                    found.push((prefix, uri));
                }
            }
        }
        self.declared.insert(group, found.clone());
        Ok(found)
    }

    /// Writes the face `edit` adds to the group `list` at `at`, numbered past every other element, and notes it for the list's order.
    fn add_face(&mut self, list: u32, edit: &'d FaceEdit, at: usize, puts: &mut Vec<Put>) -> Result<(), WriteError> {
        let scope = element(self.scan, list)?.scope;
        let text = write_face(self.ed, self.scan, self.diff, edit, scope)?;
        let Some(text) = text else { return Ok(()) };
        self.ed.splicer.insert(at, text);
        let number = u32::try_from(self.children.len()).unwrap_or(u32::MAX);
        self.children.try_reserve(1).map_err(|_| starved(self.children.len()))?;
        self.children.push(Vec::new());
        self.seq += 1;
        puts.try_reserve(1).map_err(|_| starved(puts.len()))?;
        puts.push(Put { at, seq: self.seq, item: number });
        Ok(())
    }

    /// A new group's list: its members in the model's order, with the face it was written with first or last.
    fn new_list(&mut self, k: usize, items: &[Item]) -> Result<(), WriteError> {
        let mut order: Vec<u32> = items.iter().map(|item| self.number(*item)).collect();
        if let Some(behind) = self.wrote.get(k).and_then(|w| w.face) {
            let number = u32::try_from(self.children.len()).unwrap_or(u32::MAX);
            self.children.try_reserve(1).map_err(|_| starved(self.children.len()))?;
            self.children.push(Vec::new());
            if behind {
                order.insert(0, number);
            } else {
                order.push(number);
            }
        }
        let at = self.pseudo + k;
        if let Some(slot) = self.children.get_mut(at) {
            *slot = order;
        }
        Ok(())
    }
}

/// Which elements of the page go: those of shapes the model deleted, the faces taken out (`faces`) and what is inside an element that goes, but for the elements that move out of it: the
/// shapes of the model and the elements it does not hold (`held`'s kept elements) of a group that is taken apart. Index 0 is the page, never gone.
pub(in crate::write) fn gone(
    scan: &ScanPage,
    diff: &PageDiff,
    held: &PageShapes,
    tree: &Tree,
    faces: &[FacePlan<'_>],
) -> Result<Vec<bool>, WriteError> {
    let homes = tree.homes();
    let mut gone = filled(scan.shapes.len() + 1, false)?;
    for &ord in &diff.deleted {
        if let Some(slot) = gone.get_mut(ord as usize) {
            *slot = true;
        }
    }
    for face in faces {
        if let FacePlan::Out(face) = face
            && let Some(slot) = gone.get_mut(*face as usize)
        {
            *slot = true;
        }
    }
    // A group taken apart: it is deleted, and shapes of the model are inside it. One pass from the last element to the first (a member comes after its group).
    let mut live_inside = filled(scan.shapes.len() + 1, false)?;
    for (i, shape) in scan.shapes.iter().enumerate().rev() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let live = homes.contains_key(&ord) || live_inside.get(i + 1).copied().unwrap_or(false);
        if live && let Some(slot) = live_inside.get_mut(shape.parent as usize) {
            *slot = true;
        }
    }
    let kept: HashSet<u32> = held.kept().iter().copied().collect();
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let parent = shape.parent as usize;
        if !gone.get(parent).copied().unwrap_or(false) || homes.contains_key(&ord) {
            continue;
        }
        // An element the model does not hold moves out of a group taken apart; anything else inside what goes goes too.
        let moves_out = kept.contains(&ord) && live_inside.get(parent).copied().unwrap_or(false);
        if !moves_out && let Some(slot) = gone.get_mut(i + 1) {
            *slot = true;
        }
    }
    Ok(gone)
}

/// Puts the elements of the page into the lists the model has: removes what goes, writes the new shapes, moves the elements and writes the faces. `gone` is
/// [`gone`]'s, `faces` the plan of the groups' figures and `z` whether the page's top-level shapes carry `draw:z-index`.
pub(in crate::write) fn place<'d>(
    ed: &mut Editor<'_, '_>,
    scan: &'d ScanPage,
    diff: &'d PageDiff,
    held: &PageShapes,
    tree: &'d Tree,
    (gone, faces): (&[bool], &[FacePlan<'d>]),
    z: bool,
) -> Result<Placed, WriteError> {
    remove_gone(ed, scan, gone)?;
    let pseudo = scan.shapes.len() + 1;
    let zs = phases::top_level_places(ed, tree, diff, z)?;
    let (texts, wrote) = if diff.new.is_empty() {
        // No new shape: what is left is the glue of connectors of the file, which names the shapes it is glued to and writes the glue points.
        if diff.glue.iter().any(|g| g.to.is_some()) {
            ed.new_shapes(scan, diff, held, &[])?;
        }
        (Vec::new(), Vec::new())
    } else {
        ed.new_shapes(scan, diff, held, &zs)?
    };
    renumber_levels(ed, scan, tree, z)?;

    let (children, file_kids, homes) = phases::staying_lists(scan, tree, gone, diff.new.len())?;
    let stays = |ord: u32| !gone.get(ord as usize).copied().unwrap_or(false);
    let mut new_homes: HashMap<usize, ListAt> = HashMap::new();
    for (at, items) in &tree.lists {
        for item in items {
            if let Item::New(k) = item {
                new_homes.insert(*k, *at);
            }
        }
    }
    let mut lists = Lists {
        ed,
        scan,
        diff,
        tree,
        homes,
        file_kids,
        faces: held.faces().iter().map(|(face, _)| *face).filter(|face| stays(*face)).collect(),
        added: faces
            .iter()
            .filter_map(|f| match f {
                FacePlan::New(edit) => Some((edit.group, *edit)),
                _ => None,
            })
            .collect(),
        texts: texts.into_iter().map(Some).collect(),
        wrote,
        pseudo,
        declared: HashMap::new(),
        bound: HashMap::new(),
        new_homes,
        children,
        seq: 0,
    };
    let moved_kept = lists.kept_moved_out(held, gone)?;
    for (at, items) in &tree.lists {
        match *at {
            ListAt::Page => lists.file_list(0, items, &moved_kept)?,
            ListAt::File(ord) => lists.file_list(ord, items, &moved_kept)?,
            ListAt::New(k) => lists.new_list(k, items)?,
        }
    }
    let Lists { children, wrote, .. } = lists;
    Ok(Placed { children, wrote })
}

/// Takes the elements that go out of the part: each element that goes and whose parent stays, with what is inside it but for what moves out of it. The styles lose the references of the bytes
/// taken out, and a style nothing names after the save goes.
fn remove_gone(ed: &mut Editor<'_, '_>, scan: &ScanPage, gone: &[bool]) -> Result<(), WriteError> {
    let is_gone = |ord: usize| gone.get(ord).copied().unwrap_or(false);
    // The element at the root of what goes that each element that goes is inside (pre-order: a parent before its members).
    let mut root = filled(scan.shapes.len() + 1, 0u32)?;
    // The elements that move out of each root, in file order.
    let mut out_of: HashMap<u32, Vec<u32>> = HashMap::new();
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let parent = shape.parent as usize;
        if is_gone(i + 1) {
            let top = if is_gone(parent) { root.get(parent).copied().unwrap_or(ord) } else { ord };
            if let Some(slot) = root.get_mut(i + 1) {
                *slot = top;
            }
        } else if is_gone(parent) {
            let top = root.get(parent).copied().unwrap_or(0);
            out_of.entry(top).or_default().push(ord);
        }
    }
    ed.work.charge_steps(scan.shapes.len())?;
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        if !is_gone(i + 1) || is_gone(shape.parent as usize) {
            continue;
        }
        let inside = out_of.get(&ord).map_or(&[][..], Vec::as_slice);
        let unit = scan.unit(shape);
        if inside.is_empty() {
            ed.splicer.remove(unit.0, unit.1);
        } else {
            ed.splicer.drop_unit(unit);
        }
        if ed.book.is_some() {
            let mut from = unit.0;
            for &member in inside {
                let (lead, end) =
                    scan.shape(member).map(|s| scan.unit(s)).ok_or(WriteError::Mismatch("a shape of the model has no element in the part"))?;
                if let Some(book) = ed.book.as_mut() {
                    book.unit_removed(from, lead, ed.work);
                }
                from = end;
            }
            if let Some(book) = ed.book.as_mut() {
                book.unit_removed(from, unit.1, ed.work);
            }
        }
    }
    Ok(())
}

/// `draw:z-index` after the moves (R61 item 1): an element of the file that lands inside a `draw:g` loses it; on a page whose top-level shapes carry it, each top-level shape of the file whose
/// number is not its place gets it (the new ones are written with theirs). An element that moves to the top level of a page that carries none loses one it brought.
fn renumber_levels(ed: &mut Editor<'_, '_>, scan: &ScanPage, tree: &Tree, z: bool) -> Result<(), WriteError> {
    for (at, items) in &tree.lists {
        ed.work.charge_steps(items.len())?;
        for (i, item) in items.iter().enumerate() {
            let Item::File(ord) = item else { continue };
            let shape = element(scan, *ord)?;
            let moved = match at {
                ListAt::Page => shape.parent != 0,
                ListAt::File(group) => shape.parent != *group,
                ListAt::New(_) => true,
            };
            if *at == ListAt::Page && z {
                let place = i64::try_from(i).unwrap_or(i64::MAX);
                let tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
                let held = tag.find(&mut ed.scopes, Ns::Draw, "z-index", ed.work).and_then(|a| crate::read::values::units::integer(&tag.text(a)));
                if held != Some(place) {
                    ed.set_z(shape, place)?;
                }
            } else if moved {
                let tag = TagEdit::new(ed.bytes, shape.open, shape.scope, ed.work)?;
                if let Some(a) = tag.find(&mut ed.scopes, Ns::Draw, "z-index", ed.work) {
                    ed.work.charge_attribute(ed.limits)?;
                    tag.remove(&mut ed.splicer, a)?;
                }
            }
        }
    }
    Ok(())
}

fn element(scan: &ScanPage, ord: u32) -> Result<&ScanShape, WriteError> {
    scan.shape(ord).ok_or(WriteError::Mismatch("a shape of the model has no element in the part"))
}
