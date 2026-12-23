//! Equal sheets and sections are one allocation: a decode keeps one copy of each sheet and each section it reads and gives every later equal one
//! that copy, so that a thousand rectangles of one size hold one section of path rows and not a thousand.
//!
//! A unit (a `sheet` or a `Section` element) is equal to another **when their streams are the same bytes**: every name, attribute, text and node
//! of its subtree in order, each string after its length and a mark where each element ends, then the binding of every prefix its names use. The
//! key, a 128-bit hash of the stream (two SipHash 1-3 with keys made for each decode), only finds candidates, each compared byte for byte, so a
//! file that makes keys collide gets two units and never a wrong one; a key holds at most [`BUCKET_MAX`] units. A repeat is not decoded again: it
//! costs the items its first cost, [`SHARED_REF_BYTES`] and its count of unknown content. The first costs its entry, [`SHARE_ENTRY_BYTES`] and its
//! stream, within [`SHEET_STREAM_BYTES`] and [`SECTION_STREAM_BYTES`]. What an edit unshares is charged by the edit (the engine's `Session::edit_if`)
//! and not by the open. [`Sharing`] says whether a decode keeps the copies (an open) or only what they cost (the save's check).

mod any_def;
mod appending;
mod comparing;
mod defs;
mod hashing;
mod keyer;
pub(super) mod table;
mod units;

pub use table::BUCKET_MAX;
pub use units::SharedUnits;

use std::collections::BTreeSet;
use std::hash::RandomState;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::stamp::Stamp;
use diacraft_doc::{Section, Sheet, local_name};

use super::decode::Ours;
use crate::sheet::ns::Scope;

pub(super) use any_def::AnyDef;
use appending::Appending;
use comparing::Comparing;
pub(super) use defs::Defs;
use hashing::Hashing;
use keyer::Keyer;
pub(super) use table::Table;

/// What a reference to a unit that is shared costs the model, in bytes: the pointer in the list that holds it, and the room of the list.
pub const SHARED_REF_BYTES: u64 = 16;

/// **The most an open is charged at once for one chunk of the streams of a kind of unit**, when a unit does not fit the chunk before. An edit that changes the order in which equal
/// units are read may start one, which a caller that judges edits without a decode leaves over, for each of the two kinds.
pub const OPEN_CHUNK_BYTES: u64 = table::LAST_CHUNK_BYTES as u64;

/// What the entry of a unit in the table costs the model, in bytes, beside the bytes of its stream: the most it takes of the two arrays that hold it, each just after a doubling. Its
/// slot is 40 bytes and the array of slots at most twice as long as it is full, so 80; the map of keys holds a bucket of 32 bytes and a byte of control for it, and is at least seven
/// sixteenths full when it has just doubled, so 76: 156, and 160 with room for the part of a doubling that is not yet used.
pub const SHARE_ENTRY_BYTES: u64 = 160;

/// The most bytes of streams the entries of sheets and sections hold between them, once a sheet is entered: the sheets stop at `SHEET_STREAM_BYTES` and the sections,
/// which are what repeats, have the rest. 64 MiB, a tenth of the model.
pub const SECTION_STREAM_BYTES: u64 = 64 << 20;

/// The most bytes of streams the entries hold when a sheet is entered: 32 MiB. A sheet is what differs from shape to shape, and the sections it holds are what repeat.
pub(crate) const SHEET_STREAM_BYTES: u64 = 32 << 20;

const OPEN: u8 = 1;
const ATTR: u8 = 2;
const CLOSE: u8 = 3;
const TEXT: u8 = 4;
const CDATA: u8 = 5;
const COMMENT: u8 = 6;
const PI_TARGET: u8 = 7;
const PI_DATA: u8 = 8;
const PREFIX: u8 = 9;
const BOUND: u8 = 10;
const UNBOUND: u8 = 11;

/// What a decode does with the units it has read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sharing {
    /// Shares nothing: the memory tests of the prices measure the units one by one.
    Off,
    /// Keeps the copy of each unit, and gives it to every equal one (an open).
    Keep,
    /// Keeps the stream and the cost of each unit and nothing of the unit (the save's check), so that a save holds no copy of what the open will keep, and a hit
    /// is a placeholder that nothing reads. It spends the budget by the same steps as [`Sharing::Keep`], which is what makes a save that passes a package an open takes.
    Count,
}

/// What a decode knows of a unit it has read beside its stream: what reading it cost the items, what unknown content it counted and, when the decode keeps units, its copy.
pub(super) struct Made<T> {
    pub(super) items: u64,
    pub(super) unknown: u64,
    pub(super) value: Option<Arc<T>>,
}

/// An entry as the table keeps it: the cost, the copy, the place of the stream in the table's chunks and the place of the next unit under the same key.
pub(super) struct Slot<T> {
    pub(super) items: u64,
    pub(super) unknown: u64,
    pub(super) value: Option<Arc<T>>,
    /// The next unit under the key (the one entered before this one), or the table's `NO_UNIT`.
    next: u32,
    chunk: u32,
    start: u32,
    len: u32,
}

/// A named unit: its copy (when the decode keeps units), what reading it cost the items and what unknown content it counted, which each `same` that names it costs
/// again, as a unit that an equal one is the same as ([`Made`]), and its fingerprint ([`super::unitfp`]), which a `same` inside another unit is.
pub(super) struct Def<T> {
    pub(super) value: Option<Arc<T>>,
    pub(super) items: u64,
    pub(super) unknown: u64,
    pub(super) fp: Stamp,
}

/// What a decode shares: its mode, its keys and its tables.
pub(super) struct Share {
    pub(super) mode: Sharing,
    keyer: Keyer,
    pub(super) sections: Table<Section>,
    pub(super) sheets: Table<Sheet>,
    /// The bytes of the streams the entries hold.
    streams: u64,
    empty_sheet: Arc<Sheet>,
    empty_section: Arc<Section>,
}

/// A kind of unit: where its table is, what stands in for a copy a check does not keep, and how much stream its entries may hold.
pub(super) trait Unit: Sized {
    /// The most bytes of streams the entries hold between all kinds when a unit of this kind is entered.
    const STREAM_ROOM: u64;
    fn table(share: &mut Share) -> &mut Table<Self>;
    fn table_of(share: &Share) -> &Table<Self>;
    fn placeholder(share: &Share) -> Arc<Self>;
    /// A named unit of this kind, as a unit of either kind.
    fn named(def: Def<Self>) -> AnyDef;
    /// The unit of this kind that a name names, if it names one of this kind.
    fn of_kind(def: &AnyDef) -> Option<&Def<Self>>;
}

/// Where the stream of a unit goes: into the hashers that make its key, into a buffer, or against the bytes of a stream that was kept.
trait Sink {
    fn put(&mut self, bytes: &[u8]);
    /// The subtree says something that means what it means only where it stands in its part (a name it gives, or a `same` that names one): see [`walk`].
    fn relative(&mut self) {}
    /// Whether the rest of the stream is of no use (it has differed from the one it is compared with).
    fn done(&self) -> bool {
        false
    }
}

impl Share {
    pub(super) fn new(mode: Sharing) -> Share {
        Share {
            mode,
            keyer: Keyer { a: RandomState::new(), b: RandomState::new(), collide: false },
            sections: Table::new(),
            sheets: Table::new(),
            streams: 0,
            empty_sheet: Arc::new(Sheet::default()),
            empty_section: Arc::new(Section::new("", None)),
        }
    }

    /// The key of the unit `root`, in the scope `sc` inside it, the bytes of its stream, and whether it is relative to its part.
    pub(super) fn key_len(&self, root: &El, sc: &Scope<Ours>) -> (u128, u64, bool) {
        self.keyer.key_len(root, sc)
    }

    /// The entry of the unit `root` in its table, if a unit with its key **and its stream** was read before.
    pub(super) fn find<T: Unit>(&self, key: u128, root: &El, sc: &Scope<Ours>) -> Option<&Slot<T>> {
        T::table_of(self).find(key, |stream| same_stream(root, sc, stream))
    }

    /// Whether a unit whose stream is `len` bytes can be entered: its key holds room for another unit, and the streams held are not past what this kind keeps.
    pub(super) fn has_room<T: Unit>(&self, key: u128, len: u64) -> bool {
        T::table_of(self).has_room(key) && self.streams.saturating_add(len) <= T::STREAM_ROOM
    }

    /// What entering a unit of kind `T` whose stream is `len` bytes makes in the table beyond the stream itself, in bytes (the room of a chunk it has to make): to be charged first.
    pub(super) fn chunk_slack<T: Unit>(&self, len: u64) -> u64 {
        let slack = usize::try_from(len).map_or(0, |len| T::table_of(self).chunk_slack(len));
        u64::try_from(slack).unwrap_or(u64::MAX)
    }

    /// Enters a unit read, whose stream of `len` bytes (what [`Share::key_len`] said) is made in the table from `root` in the scope `sc`: [`Share::has_room`] said it could be.
    pub(super) fn enter_walked<T: Unit>(&mut self, key: u128, len: u64, (root, sc): (&El, &Scope<Ours>), made: Made<T>) {
        let Ok(bytes) = usize::try_from(len) else { return };
        if T::table(self).put_with(key, bytes, made, |chunk| walk(root, sc, &mut Appending(chunk))) {
            self.streams = self.streams.saturating_add(len);
        }
    }

    /// The sheet of a shape that has none of its own: the one empty sheet, when a decode shares, and one made for it when it does not.
    pub(super) fn default_sheet(&self) -> Arc<Sheet> {
        match self.mode {
            Sharing::Off => Arc::new(Sheet::default()),
            Sharing::Keep | Sharing::Count => Arc::clone(&self.empty_sheet),
        }
    }
}

impl Unit for Sheet {
    const STREAM_ROOM: u64 = SHEET_STREAM_BYTES;
    fn table(share: &mut Share) -> &mut Table<Sheet> {
        &mut share.sheets
    }
    fn table_of(share: &Share) -> &Table<Sheet> {
        &share.sheets
    }
    fn placeholder(share: &Share) -> Arc<Sheet> {
        Arc::clone(&share.empty_sheet)
    }
    fn named(def: Def<Sheet>) -> AnyDef {
        AnyDef::Sheet(def)
    }
    fn of_kind(def: &AnyDef) -> Option<&Def<Sheet>> {
        match def {
            AnyDef::Sheet(d) => Some(d),
            AnyDef::Section(_) => None,
        }
    }
}

impl Unit for Section {
    const STREAM_ROOM: u64 = SECTION_STREAM_BYTES;
    fn table(share: &mut Share) -> &mut Table<Section> {
        &mut share.sections
    }
    fn table_of(share: &Share) -> &Table<Section> {
        &share.sections
    }
    fn placeholder(share: &Share) -> Arc<Section> {
        Arc::clone(&share.empty_section)
    }
    fn named(def: Def<Section>) -> AnyDef {
        AnyDef::Section(def)
    }
    fn of_kind(def: &AnyDef) -> Option<&Def<Section>> {
        match def {
            AnyDef::Section(d) => Some(d),
            AnyDef::Sheet(_) => None,
        }
    }
}

fn tag<S: Sink>(out: &mut S, tag: u8) {
    out.put(&[tag]);
}

/// A string, with its length before it, so that where one ends and the next begins is part of the stream.
fn text<S: Sink>(out: &mut S, mark: u8, text: &str) {
    tag(out, mark);
    out.put(&u64::try_from(text.len()).unwrap_or(u64::MAX).to_le_bytes());
    out.put(text.as_bytes());
}

/// An element's name and attributes, and the prefixes they use that are bound outside the element (an attribute with no prefix is in no namespace). **A name a unit
/// gives (`def`) and a `same` that names one mean what they mean where they stand in their part** (the part's names are the part's own, and the next part gives the
/// same names to other units), so a subtree that holds one is said to be relative to its part, and no unit of the table is the same as it.
fn open<'a, S: Sink>(out: &mut S, e: &'a El, prefixes: &mut BTreeSet<&'a str>) {
    let local = local_name(&e.name);
    if local == super::vocab::el::SAME
        || (local == super::vocab::el::LONG && e.attrs.iter().any(|(k, v)| k == super::vocab::at::N_LONG && v == super::vocab::at::DEF))
        || e.attrs.iter().any(|(k, _)| k == super::vocab::at::DEF || k.strip_suffix(super::vocab::at::B64_SUFFIX) == Some(super::vocab::at::DEF))
    {
        out.relative();
    }
    text(out, OPEN, &e.name);
    prefixes.insert(e.name.split_once(':').map_or("", |(p, _)| p));
    out.put(&u64::try_from(e.attrs.len()).unwrap_or(u64::MAX).to_le_bytes());
    for (k, v) in &e.attrs {
        text(out, ATTR, k);
        text(out, ATTR, v);
        if k != "xmlns"
            && !k.starts_with("xmlns:")
            && let Some((p, _)) = k.split_once(':')
            && p != "xml"
        {
            prefixes.insert(p);
        }
    }
}

/// The stream of `root`: its subtree, in order, and the namespace each prefix its names use is bound to in `sc`. Not recursive: the stack is at most as deep as the
/// tree, which the container holds to its ceiling.
fn walk<S: Sink>(root: &El, sc: &Scope<Ours>, out: &mut S) {
    // The prefixes the names of the subtree use, sorted and once each; "" is the default namespace, which a name with no prefix is in.
    let mut prefixes: BTreeSet<&str> = BTreeSet::new();
    open(out, root, &mut prefixes);
    let mut stack: Vec<(&El, usize)> = vec![(root, 0)];
    while let Some((e, at)) = stack.pop() {
        if out.done() {
            return;
        }
        let Some(node) = e.children.get(at) else {
            tag(out, CLOSE);
            continue;
        };
        stack.push((e, at + 1));
        match node {
            Node::El(child) => {
                open(out, child, &mut prefixes);
                stack.push((child, 0));
            }
            Node::Text(t) => text(out, TEXT, t),
            Node::CData(t) => text(out, CDATA, t),
            Node::Comment(t) => text(out, COMMENT, t),
            Node::Pi { target, data } => {
                text(out, PI_TARGET, target);
                text(out, PI_DATA, data);
            }
        }
    }
    for prefix in prefixes {
        text(out, PREFIX, prefix);
        match sc.bound(prefix) {
            Some(uri) => text(out, BOUND, &uri),
            None => tag(out, UNBOUND),
        }
    }
}

/// Whether the stream of `root` is `kept`, byte for byte.
fn same_stream(root: &El, sc: &Scope<Ours>, kept: &[u8]) -> bool {
    let mut out = Comparing { rest: kept, same: true };
    walk(root, sc, &mut out);
    out.same && out.rest.is_empty()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/share/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/share/fixtures.rs"]
mod fixtures;
