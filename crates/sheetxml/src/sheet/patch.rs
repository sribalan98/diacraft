//! Patching a part's tree: the edit is made at the edited nodes and nothing else is touched.
//!
//! The container's tree keeps attribute order, prefixes, declarations, text, comments and instructions, and the patch walks it with **two models,
//! the one the part was read into and the one the edit left**, changing a node only where they differ: an attribute only when the two give a
//! different one (the lists of `build.rs`), so `V="1.50"` of a cell nobody wrote stays `1.50`; a cell, section or row matched to its original
//! by the very allocation, else by its key, else by what it keeps ([`match_items_with`]); an added item made by `build.rs` after the item it
//! follows, and a removed one taken out with the white space before it. Everything else stays where it is: a node the reader did not model is a
//! trailer of the item before it ([`patch_list`]), told by the reader's own rules (`ns.rs`, `read.rs`). A change the patch cannot write is
//! [`PatchError::Unsupported`] and a tree that is not the baseline's is [`PatchError::Mismatch`]: nothing is written, and the tree is dropped.
//!
//! A `Geometry` section and a row that state no `IX` are numbered by their place, so a list the patch wrote states the number of an item whose place no longer gives it (`numbers.rs`).

mod attrs;
mod cells;
mod list;
mod numbers;

pub use attrs::{attribute_compares, set_attr, sync_attrs};

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Cell, CellPlace, Cells, Passthrough, Row, Section, SectionKey, Sheet};

use crate::sheet::build::{
    cell_children, cell_el, element_attrs, prefix_cell, prefix_row, prefix_section, row_attrs, row_el, section_attrs, section_el, sheet_is_empty,
    sheet_only_attrs, sheet_only_el, with_prefix_sheet,
};
use crate::sheet::ns::{Scope, Vocabulary};
use attrs::remove_attr;

/// How many comparisons of the items of two models [`match_items_with`] may make for each item, over the pairs the key put together and the unmatched items it pairs again.
pub const MOVED_COMPARES_PER_ITEM: usize = 64;

/// Why a part could not be patched.
///
/// **After an error the tree is to be discarded** (or a copy was the one patched, and the original is kept). Nothing is lost from it, since
/// [`patch_list`] puts every child back whatever the error, but it may be partly edited:
/// * an error found before the first edit leaves the tree as it was: a tree that does not hold the items the model was read from ([`patch_list`]
///   then puts the children back in the order it found them), an unsupported change to the unknown nodes of a sheet, and the cells of a sheet
///   that are not the model's;
/// * an error found after an edit leaves the edits made so far: the sections of a sheet are patched after its cells, a section's rows after
///   its cells, and an item that fails in the middle of a list (an unsupported change in a row, an item the caller cannot make) comes after the
///   items before it were patched in place, which the children put back keep patched.
///
/// Undoing them would need a copy of the part's subtree before every list is patched, on the path of every save of a page of a hundred thousand
/// shapes, to serve a caller that has no use for it: a save that fails writes nothing and drops its trees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchError {
    /// An edit to something the model keeps and the patch does not write.
    Unsupported(&'static str),
    /// The tree is not the one the baseline model was read from.
    Mismatch(&'static str),
}

// ------------------------------------------------------------------------------------------------------------------- the list

/// What `patch_list` needs to know of one kind of item. The item `k` of the model is the `k`th child that `modelled` says yes to, as the reader's own rules
/// (`ns.rs`, `read.rs`) read the part.
pub struct Items<'a, V: Vocabulary, T, K> {
    /// Whether a child of the parent is an element the reader read as one of these (given the scope inside it).
    pub modelled: &'a dyn Fn(&El, &Scope<V>) -> bool,
    /// What an item is called, to find the same item in the other model when the allocation is not the same. `None`: no name.
    pub key: &'a dyn Fn(&T) -> Option<K>,
    /// Where new items go when none of the items before them is there: an index into the nodes before the first item of the list.
    pub first_at: &'a dyn Fn(&[Node]) -> usize,
    /// Whether the element is the one the baseline item was read from (the same `ID`, the same name): a part that is not the file the model
    /// was read from fails here, and a wrong file is not written.
    pub is_it: &'a dyn Fn(&El, &T) -> bool,
}

/// What tells the item that an edit numbered again from the one that took its number: [`match_items_with`] gives each item the element that held *the same item*.
pub struct Identity<'a, T> {
    /// Whether two items are the same for what the patch keeps: what the file holds of each that the model has no field for (its unknown attributes and unknown nodes), which
    /// an edit does not write. The key, the cells and what they hold are what an edit writes and are not compared; nor is the held data, which the main part does not carry.
    pub same: &'a dyn Fn(&T, &T) -> bool,
    /// A number that two items that are `same` share, to find the candidates for an item without a comparison with every unmatched item of the other model.
    pub fingerprint: &'a dyn Fn(&T) -> u64,
}

/// What [`patch_list`] calls to bring the element of an item that is in both models, and differs, from the baseline item to the new one.
pub(crate) type PatchFn<'a, V, T, E> = dyn FnMut(&mut El, &Scope<V>, &T, &T) -> Result<(), E> + 'a;

impl std::fmt::Display for PatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PatchError::Unsupported(what) => write!(f, "saving does not yet write this change: {what}"),
            PatchError::Mismatch(what) => write!(f, "the file on record is not the one this drawing was opened from: {what}"),
        }
    }
}

impl std::error::Error for PatchError {}

fn unsupported_unless(same: bool, what: &'static str) -> Result<(), PatchError> {
    if same { Ok(()) } else { Err(PatchError::Unsupported(what)) }
}

/// Matches each item of `now` to an item of `base`: the same allocation first (what an edit did not copy), then the same key, first come
/// first served. → for each item of `now` the index of its match, and for each item of `base` whether it was matched.
pub fn match_items<T, K: Hash + Eq>(base: &[&T], now: &[&T], key: &dyn Fn(&T) -> Option<K>) -> (Vec<Option<usize>>, Vec<bool>) {
    let n = base.len();
    let mut used = vec![false; n];
    let mut matched: Vec<Option<usize>> = vec![None; now.len()];
    let mut by_ptr: HashMap<*const T, usize> = HashMap::with_capacity(n);
    for (i, b) in base.iter().enumerate() {
        by_ptr.entry(std::ptr::from_ref(*b)).or_insert(i);
    }
    for (j, item) in now.iter().enumerate() {
        if let Some(&i) = by_ptr.get(&std::ptr::from_ref(*item))
            && let Some(slot) = used.get_mut(i)
            && !*slot
        {
            *slot = true;
            if let Some(m) = matched.get_mut(j) {
                *m = Some(i);
            }
        }
    }
    let mut by_key: HashMap<K, VecDeque<usize>> = HashMap::new();
    for (i, b) in base.iter().enumerate() {
        if !used.get(i).copied().unwrap_or(true)
            && let Some(k) = key(b)
        {
            by_key.entry(k).or_default().push_back(i);
        }
    }
    for (j, item) in now.iter().enumerate() {
        if matched.get(j).copied().flatten().is_some() {
            continue;
        }
        if let Some(k) = key(item)
            && let Some(queue) = by_key.get_mut(&k)
            && let Some(i) = queue.pop_front()
        {
            if let Some(slot) = used.get_mut(i) {
                *slot = true;
            }
            if let Some(m) = matched.get_mut(j) {
                *m = Some(i);
            }
        }
    }
    (matched, used)
}

/// [`match_items`], and then each pair the key put together that is not the same item ([`Identity::same`]) is undone, and the items left over, of `now` and of `base`, are paired again
/// by identity, the lowest unused item of `base` first. A pair made by the very allocation is never undone, and a pair of items that are the same stays as the key made it (the content
/// of the element is made right by the patch, and the trailers stay with the item the key says), so **only an item whose key moved onto a different item is matched again**. An item
/// that finds no partner is made anew and the element that found none is taken out, with what it held that the model no longer holds: a row that took the number of a row that was
/// deleted is not an edit of the deleted row. The comparisons are bounded by [`MOVED_COMPARES_PER_ITEM`] times the items, after which the key's pairs stand (and a change to the unknown
/// nodes of such a pair is refused by the patch).
pub fn match_items_with<T, K: Hash + Eq>(
    base: &[&T],
    now: &[&T],
    key: &dyn Fn(&T) -> Option<K>,
    identity: Option<&Identity<'_, T>>,
) -> (Vec<Option<usize>>, Vec<bool>) {
    let (mut matched, mut used) = match_items(base, now, key);
    let Some(identity) = identity else { return (matched, used) };
    let mut budget = MOVED_COMPARES_PER_ITEM.saturating_mul(base.len().saturating_add(now.len()).max(1));
    let mut undone = false;
    for (j, slot) in matched.iter_mut().enumerate() {
        let (Some(i), Some(item)) = (*slot, now.get(j)) else { continue };
        let Some(old) = base.get(i) else { continue };
        if std::ptr::eq(*old, *item) {
            continue;
        }
        let Some(left) = budget.checked_sub(1) else { break };
        budget = left;
        if !(identity.same)(old, item) {
            *slot = None;
            if let Some(u) = used.get_mut(i) {
                *u = false;
            }
            undone = true;
        }
    }
    if !undone {
        return (matched, used);
    }
    let mut free: HashMap<u64, VecDeque<usize>> = HashMap::new();
    for (i, old) in base.iter().enumerate() {
        if !used.get(i).copied().unwrap_or(true) {
            free.entry((identity.fingerprint)(old)).or_default().push_back(i);
        }
    }
    for (j, item) in now.iter().enumerate() {
        if matched.get(j).copied().flatten().is_some() {
            continue;
        }
        let Some(queue) = free.get_mut(&(identity.fingerprint)(item)) else { continue };
        let mut found = None;
        for (at, &i) in queue.iter().enumerate() {
            let Some(left) = budget.checked_sub(1) else { break };
            budget = left;
            if base.get(i).is_some_and(|old| (identity.same)(old, item)) {
                found = Some(at);
                break;
            }
        }
        if let Some(at) = found
            && let Some(i) = queue.remove(at)
        {
            if let Some(m) = matched.get_mut(j) {
                *m = Some(i);
            }
            if let Some(u) = used.get_mut(i) {
                *u = true;
            }
        }
    }
    (matched, used)
}

/// Whether two lists of unknown nodes hold the same nodes in the same order, **wherever each says it stood**. The place a node says is the count of typed children before it when the
/// file was read ([`diacraft_doc::Placed::after`]); the patcher keeps every node where the tree has it, attached to the item before it, and never reads the count, so a difference of the
/// count alone is no change to write (and no change to refuse). The counts differ where the nodes do not: an insert before a node leaves its count, and the
/// file read back after a save counts again, so the second save of a session, whose baseline is that file, would see a change in every such node.
#[must_use]
pub fn same_unknown_nodes(a: &Passthrough, b: &Passthrough) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.node == y.node)
}

/// Brings the items among the children of `parent` from the `base` model to the `now` one: items in both and equal are left alone, items in
/// both and different are patched by `patch`, items only in `now` are made by `make`, items only in `base` are taken out. `sc` is the scope
/// inside `parent`.
///
/// The children of `parent` that are not items (`Items::modelled` says no) are **trailers**: each belongs to the item before it, and moves
/// with it; the ones before the first item belong to the start. An item taken out leaves its trailer with the item before it. A new item
/// goes right after the item before it in `now`, ahead of that item's trailer (so a new `Section` comes before the `Text` that followed the
/// last one), and a new item with none before it goes at `Items::first_at`.
///
/// **On an error, every child of `parent` is still there.** When the tree does not hold the items of `base` (nothing has been touched), the
/// children are back in the order they were found. When `patch` or `make` fails, or an item is matched twice, the items before it have been
/// patched and stay patched, the one that failed is as `patch` left it, the items not reached are as they were, and the children are in the
/// order the list had reached (new items that were made are not put in): the tree is then to be discarded ([`PatchError`]).
///
/// It is not about sheets: a format patches its own lists (pages, masters, shapes) with it, [`Items`] and [`match_items`], and gives its own error type, which only
/// has to be made from a [`PatchError`].
pub fn patch_list<V: Vocabulary, T: PartialEq, K: Hash + Eq, E: From<PatchError>>(
    parent: &mut El,
    sc: &Scope<V>,
    kind: &Items<'_, V, T, K>,
    base: &[&T],
    now: &[&T],
    patch: &mut PatchFn<'_, V, T, E>,
    make: &mut dyn FnMut(&T) -> Result<El, E>,
) -> Result<(), E> {
    patch_list_with(parent, sc, kind, None, base, now, patch, make)
}

/// [`patch_list`] for items that an edit may number again: each item is matched to its element by [`match_items_with`] and `identity`, so that the element of a row whose number
/// moved goes on holding that row. With `None` it is [`patch_list`].
#[expect(clippy::too_many_arguments, reason = "one list has a parent, a scope, its items, identity, both models, a patch and a maker")]
pub(crate) fn patch_list_with<V: Vocabulary, T: PartialEq, K: Hash + Eq, E: From<PatchError>>(
    parent: &mut El,
    sc: &Scope<V>,
    kind: &Items<'_, V, T, K>,
    identity: Option<&Identity<'_, T>>,
    base: &[&T],
    now: &[&T],
    patch: &mut PatchFn<'_, V, T, E>,
    make: &mut dyn FnMut(&T) -> Result<El, E>,
) -> Result<(), E> {
    let mut list = list::ListPatch { parent, sc, kind, base, now, patch, make, items: Vec::new(), trailers: Vec::new() };
    list.split_items()?;
    let (matched, used) = match_items_with(base, now, kind.key, identity);
    list.emit_patched(&matched, &used)
}

/// Puts the trailers still in `trailers` and the items still in `items` after what is in `out`, in the order they were found: the trailer before
/// item `k` is `trailers[k]`.
fn put_back(out: &mut Vec<Node>, items: &mut [Option<El>], trailers: &mut [Vec<Node>]) {
    for (k, trailer) in trailers.iter_mut().enumerate() {
        out.append(trailer);
        if let Some(slot) = items.get_mut(k)
            && let Some(e) = slot.take()
        {
            out.push(Node::El(e));
        }
    }
}

/// Index after the last of `names` among the nodes, or 0: where new items go after the elements of these kinds.
#[must_use]
pub fn after_last(nodes: &[Node], names: &[&str]) -> usize {
    nodes.iter().rposition(|n| matches!(n, Node::El(e) if names.iter().any(|name| e.is(name)))).map_or(0, |i| i + 1)
}

/// The end of the nodes: where new items go after everything.
#[must_use]
pub fn at_end(nodes: &[Node]) -> usize {
    nodes.len()
}

/// Whether `el`, which `sc` was entered for, is an element called `local` in a namespace the vocabulary reads.
#[must_use]
pub fn is_ours<V: Vocabulary>(el: &El, sc: &Scope<V>, local: &str) -> bool {
    sc.is_ours(el) && el.is(local)
}

/// Whether `el` has a name the reader would have taken as one: an `N` that is not empty.
#[must_use]
pub fn has_name(el: &El) -> bool {
    el.attr("N").is_some_and(|n| !n.is_empty())
}

// ----------------------------------------------------------------------------------------------------------------- sheets

/// Patches the `Cell` children of `el` (the sheet's, a section's, a row's, as `place` says): where the two models give a different cell, its attributes and
/// content are patched, a cell that is gone is taken out with the white space before it, and a new cell goes where puts it:
/// one of the ten transform cells of a sheet among the ten the element begins with, any other after the last cell there. The cells the element holds stay
/// where they stand.
fn patch_cells<V: Vocabulary>(el: &mut El, sc: &Scope<V>, base: &Cells, now: &Cells, place: CellPlace<'_>, prefix: &str) -> Result<(), PatchError> {
    if base == now {
        return Ok(());
    }
    let first = cells::modelled_cells(el, sc, base)?;
    let mut remove: HashSet<usize> = HashSet::new();
    for (name, b) in base {
        let Some(&at) = first.get(name.as_str()) else { continue };
        match now.get(name) {
            Some(n) if n == b => {}
            Some(n) => {
                if let Some(Node::El(c)) = el.children.get_mut(at) {
                    patch_cell(c, name.as_str(), b, n);
                }
            }
            None => {
                remove.insert(at);
            }
        }
    }
    // The new cells, in the order a writer writes them (the ten transform cells first and in their order, the others after).
    let added: Vec<(&str, Node)> = now
        .written(place)
        .into_iter()
        .filter(|(name, _)| !base.contains_key(*name))
        .map(|(name, c)| {
            let mut made = cell_el(name.as_str(), c);
            prefix_cell(&mut made, prefix);
            (name.as_str(), Node::El(made))
        })
        .collect();
    if remove.is_empty() && added.is_empty() {
        return Ok(());
    }
    let at = cells::new_cell_places(&el.children, &first, &remove, added, place);
    cells::rebuild_cell_children(el, &remove, at);
    Ok(())
}

/// A cell that is in both models and differs.
fn patch_cell(el: &mut El, name: &str, base: &Cell, now: &Cell) {
    sync_attrs(el, &element_attrs(name, base), &element_attrs(name, now));
    if base.extra != now.extra {
        el.children = cell_children(now);
    }
}

/// The cells and sections of a sheet, among the children of `el` (a `Shape`, a `StyleSheet`, a `PageSheet`, a `DocumentSheet`). The cells, rows and sections it
/// makes have bare names: for a tree whose elements carry the prefix of their namespace, [`patch_sheet_children_prefixed`].
pub fn patch_sheet_children<V: Vocabulary, E: From<PatchError>>(el: &mut El, sc: &Scope<V>, base: &Sheet, now: &Sheet) -> Result<(), E> {
    patch_sheet_children_prefixed(el, sc, base, now, "")
}

/// [`patch_sheet_children`] with `prefix` on every cell, row and section it makes (an empty prefix gives none), for a tree whose elements carry the prefix of their
/// namespace: a vocabulary that reads one namespace and no other would not read a bare name back. Only what it makes takes the prefix; a kept unknown node, in or out
/// of what is made, is left as it is ([`with_prefix_sheet`]).
pub fn patch_sheet_children_prefixed<V: Vocabulary, E: From<PatchError>>(
    el: &mut El,
    sc: &Scope<V>,
    base: &Sheet,
    now: &Sheet,
    prefix: &str,
) -> Result<(), E> {
    Ok(patch_sheet(el, sc, base, now, prefix)?)
}

/// [`patch_sheet_children_prefixed`] with the patcher's own error.
fn patch_sheet<V: Vocabulary>(el: &mut El, sc: &Scope<V>, base: &Sheet, now: &Sheet, prefix: &str) -> Result<(), PatchError> {
    unsupported_unless(same_unknown_nodes(&base.passthrough, &now.passthrough), "a change to the unknown elements of a sheet")?;
    patch_cells(el, sc, &base.cells, &now.cells, CellPlace::Sheet, prefix)?;
    if base.sections.is_empty() && now.sections.is_empty() {
        return Ok(());
    }
    let b: Vec<&Section> = base.sections.iter().map(|s| &**s).collect();
    let n: Vec<&Section> = now.sections.iter().map(|s| &**s).collect();
    let kind = Items {
        modelled: &|c: &El, csc: &Scope<V>| is_ours(c, csc, "Section") && has_name(c),
        key: &|s: &Section| Some(SectionKey { name: s.name.clone(), ix: s.ix }),
        first_at: &|lead: &[Node]| after_last(lead, &["Cell"]),
        is_it: &|e: &El, s: &Section| e.attr("N") == Some(s.name.as_str()),
    };
    let identity = Identity { same: &same_section, fingerprint: &section_fingerprint };
    patch_list_with(el, sc, &kind, Some(&identity), &b, &n, &mut |e, esc, b, n| patch_section(e, esc, b, n, prefix), &mut |s| {
        let mut made = section_el(s);
        prefix_section(&mut made, prefix);
        Ok::<_, PatchError>(made)
    })?;
    numbers::state_section_numbers(el, sc, &n);
    Ok(())
}

fn patch_section<V: Vocabulary>(el: &mut El, sc: &Scope<V>, base: &Section, now: &Section, prefix: &str) -> Result<(), PatchError> {
    sync_attrs(el, &section_attrs(base), &section_attrs(now));
    // **A section a save writes has no `IX` but `Geometry`'s** (no `Connection` section of the oracle files has one). The model keeps the attribute a file wrote on another section, as
    // it keeps every attribute it has no field for, so a visit gives it back; but a section an edit reaches is written anew, and the edit takes it off. A section no edit reaches is not patched,
    // and keeps what the file has.
    if now.name.as_str() != "Geometry" {
        remove_attr(el, "IX");
    }
    unsupported_unless(same_unknown_nodes(&base.passthrough, &now.passthrough), "a change to the unknown elements of a section")?;
    patch_cells(el, sc, &base.cells, &now.cells, CellPlace::Section, prefix)?;
    if base.rows.is_empty() && now.rows.is_empty() {
        return Ok(());
    }
    let b: Vec<&Row> = base.rows.iter().map(|r| &**r).collect();
    let n: Vec<&Row> = now.rows.iter().map(|r| &**r).collect();
    let name = now.name.as_str();
    let kind = Items {
        modelled: &|c: &El, csc: &Scope<V>| is_ours(c, csc, "Row"),
        key: &|r: &Row| r.key(name),
        first_at: &at_end,
        is_it: &|_: &El, _: &Row| true,
    };
    let identity = Identity { same: &same_row, fingerprint: &row_fingerprint };
    patch_list_with(el, sc, &kind, Some(&identity), &b, &n, &mut |e, esc, b, n| patch_row(e, esc, name, b, n, prefix), &mut |r| {
        let mut made = row_el(name, r);
        prefix_row(&mut made, prefix);
        Ok::<_, PatchError>(made)
    })?;
    numbers::state_row_numbers(el, sc, name, &n);
    Ok(())
}

/// Whether two rows hold the same of what the file has and the model has no field for: the unknown attributes and the unknown nodes (wherever each says it stood). **This is what
/// makes a row the row an element holds**: its number, its cells and their values are what an edit writes, and the patch brings the element to them; the unknown content is what the patch
/// keeps, so a row that took the number of another is paired with the element that holds its own unknown content, and a row that holds none with one that holds none.
fn same_row(a: &Row, b: &Row) -> bool {
    a.raw == b.raw && same_unknown_nodes(&a.passthrough, &b.passthrough)
}

/// What two rows that are [`same_row`] share, for finding the candidates.
fn row_fingerprint(r: &Row) -> u64 {
    let mut h = DefaultHasher::new();
    unknown_fingerprint(&r.raw, &r.passthrough, &mut h);
    h.finish()
}

/// Whether two sections hold the same of what the file has and the model has no field for (see [`same_row`]): the same name, and the same unknown attributes and nodes. The rows
/// are told by themselves.
fn same_section(a: &Section, b: &Section) -> bool {
    a.name == b.name && a.raw == b.raw && same_unknown_nodes(&a.passthrough, &b.passthrough)
}

/// What two sections that are [`same_section`] share.
fn section_fingerprint(s: &Section) -> u64 {
    let mut h = DefaultHasher::new();
    s.name.as_str().hash(&mut h);
    unknown_fingerprint(&s.raw, &s.passthrough, &mut h);
    h.finish()
}

/// Hashes what an item holds that the file has no field for: that it holds any, and what each node says.
fn unknown_fingerprint(raw: &diacraft_doc::RawAttrs, passthrough: &Passthrough, h: &mut DefaultHasher) {
    if !raw.is_empty() {
        raw.hash(h);
    }
    passthrough.len().hash(h);
    for placed in passthrough.iter() {
        placed.node.hash(h);
    }
}

fn patch_row<V: Vocabulary>(el: &mut El, sc: &Scope<V>, section: &str, base: &Row, now: &Row, prefix: &str) -> Result<(), PatchError> {
    sync_attrs(el, &row_attrs(base), &row_attrs(now));
    unsupported_unless(same_unknown_nodes(&base.passthrough, &now.passthrough), "a change to the unknown elements of a row")?;
    patch_cells(el, sc, &base.cells, &now.cells, CellPlace::Row(section), prefix)
}

/// An element that is only a sheet (`PageSheet`, `DocumentSheet`), found among the children of `parent` by its name, made if the new sheet has
/// anything and the old one had no element, and left alone if neither holds anything. `before` names the child a new one is put before.
pub fn patch_sheet_only<V: Vocabulary, E: From<PatchError>>(
    parent: &mut El,
    sc: &Scope<V>,
    name: &str,
    before: &[&str],
    base: &Sheet,
    now: &Sheet,
) -> Result<(), E> {
    patch_sheet_only_prefixed(parent, sc, name, before, base, now, "")
}

/// [`patch_sheet_only`] with `prefix` on the sheet element it makes and on every cell, row and section it makes, as [`patch_sheet_children_prefixed`] puts it.
pub fn patch_sheet_only_prefixed<V: Vocabulary, E: From<PatchError>>(
    parent: &mut El,
    sc: &Scope<V>,
    name: &str,
    before: &[&str],
    base: &Sheet,
    now: &Sheet,
    prefix: &str,
) -> Result<(), E> {
    Ok(patch_sheet_element(parent, sc, name, before, base, now, prefix)?)
}

fn patch_sheet_element<V: Vocabulary>(
    parent: &mut El,
    sc: &Scope<V>,
    name: &str,
    before: &[&str],
    base: &Sheet,
    now: &Sheet,
    prefix: &str,
) -> Result<(), PatchError> {
    if base == now {
        return Ok(());
    }
    let found = parent.children.iter().position(|n| matches!(n, Node::El(e) if is_ours(e, &sc.enter(e), name)));
    match found {
        Some(at) => {
            if let Some(Node::El(e)) = parent.children.get_mut(at) {
                let esc = sc.enter(e);
                sync_attrs(e, &sheet_only_attrs(base), &sheet_only_attrs(now));
                patch_sheet(e, &esc, base, now, prefix)?;
            }
            Ok(())
        }
        None if sheet_is_empty(now) => Ok(()),
        None => {
            // The reader found no such element, so the old sheet was empty: the new one is made whole.
            unsupported_unless(sheet_is_empty(base), "a part that lacks the sheet the model was read from")?;
            let at = parent.children.iter().position(|n| matches!(n, Node::El(e) if before.iter().any(|b| e.is(b)))).unwrap_or(parent.children.len());
            let mut made = sheet_only_el(name, now);
            with_prefix_sheet(&mut made, prefix);
            parent.children.insert(at, Node::El(made));
            Ok(())
        }
    }
}
