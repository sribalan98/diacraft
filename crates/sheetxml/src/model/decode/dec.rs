//! One decode of the vocabulary's trees into the model, within its budget, with the blobs it reads and the notes it makes.

mod document;
mod kept_element;

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::XmlLimits;
use diacraft_container::limits::XML_DEPTH_CEILING;
use diacraft_container::xml::{El, Node, ParseOptions, Pull, PullLimits, XmlError, XmlText, parse_size};
use diacraft_doc::{
    Cell, CellExtra, CellName, Cells, ColorEntry, Connect, Connects, DocProps, Ext, FaceName, ForeignData, FormulaSlot, INHERIT_MARKER, Kept, Links,
    MAX_CELLS_PER_CONTAINER, MAX_NAME_BYTES, MAX_ROWS_PER_SECTION, MAX_SECTIONS_PER_SHEET, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, Media,
    NO_FORMULA_MARKER, Page, Passthrough, RawAttrs, RawElement, RawNode, Row, Rows, Section, SectionName, Shape, ShapeList, Sheet, Style, Text,
    TextPart, Theme, Value,
};

use super::super::cost::{
    ATTR_BYTES, ATTR_PAIR_BYTES, PLACED_BYTES, RAW_NODE_BYTES, TEXT_PART_BYTES, UNKNOWN_ATTR_BYTES, cells_bytes, element_bytes, order_bytes,
    push_bytes, text_bytes, tree_text_bytes, vec_bytes,
};
use super::super::escape::{ATTR_WRITTEN_MAX, attr_written_len, base64_string};
use super::super::kept::Rest;
use super::super::share::{Def, Defs, Made, SHARE_ENTRY_BYTES, SHARED_REF_BYTES, Share, Sharing, Unit};
use super::super::stamp::stamp_of_bytes;
use super::super::unitfp::fingerprint;
use super::super::vocab::{at, el};
use super::super::{
    BlobId, BlobRecord, BlobSource, Budget, CodecError, DecodeNote, FORMAT_PART_ITEMS, FORMULA_NODE_BYTES, OPEN_ELEMENT_ITEMS, OPEN_PART_BYTES,
    PREFIX, URN,
};
use crate::sheet::ns::Scope;
use crate::sheet::orders::Orders;
use crate::sheet::price::ORDER_ENTRY_BYTES;

use super::{ChildLoop, DecodeUnit, KeyedList, ONCE, Ours, ShapeFields, frame_charge, limit, part_scope};

/// What the entry of a named unit costs the model beside its name: the name's `String`, the pointer to the copy and the table's room.
pub const DEF_ENTRY_BYTES: u64 = 96;
/// The most nodes the formula crate lets one formula have: below it a budget is what refused a formula.
const FORMULA_MAX_NODES: u64 = diacraft_formula::MAX_NODES as u64;
/// How many pictures of one blob (each of its own part name and content type) a decode keeps to share between shapes: more than a handful would make
/// the search for one quadratic, and a blob named with a different part name by each of a million shapes is not worth sharing.
const MEDIA_SHARED_PER_BLOB: usize = 8;

/// What came of giving a unit the name it wrote ([`Dec::define`]).
enum Named {
    /// The name is the unit's.
    Yes,
    /// The unit has no name: it is read, and no `same` can take it. (The name is empty, or is another unit's already: a second unit of one name is read as a unit of
    /// no name, its shape keeps its sheet, and a `same` that names the name takes the first.)
    Unnamed,
}

/// What the reading of a unit can leave beside it ([`Dec::footprint`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Footprint {
    pub(super) notes: usize,
    pub(super) blobs: u64,
    pub(super) keyed: (usize, usize),
}

pub(crate) struct Dec<'b> {
    pub(in crate::model) budget: &'b mut Budget,
    pub(super) notes: &'b mut Vec<DecodeNote>,
    blobs: &'b dyn BlobSource,
    /// What the document part states of each blob, when a document is being decoded: a blob is checked against its record. `None` for a fragment.
    pub(in crate::model) records: Option<Arc<HashMap<u32, BlobRecord>>>,
    cache: HashMap<u32, Option<Arc<[u8]>>>,
    /// The blobs that content this build keeps without reading names (5.3), by number: the media type of its record and its bytes ([`Dec::hold_named_by_element`]).
    pub(in crate::model) kept_blobs: BTreeMap<u32, (String, Arc<[u8]>)>,
    media: HashMap<u32, Vec<Arc<Media>>>,
    noted: HashSet<u32>,
    pub(super) unknown: u64,
    shapes: usize,
    part: &'static str,
    /// The attributes the last [`Dec::fields`] did not know, as written: the object that was read takes them ([`Dec::native_attrs`]), or the next call
    /// of `fields` counts them as lost.
    pending: Vec<(String, String)>,
    /// The unknown content of the records read since the owner that collects them began, each as a kept element named by its record's kind and key
    /// (`docs/diacraft-format.md` 5.3). The owner (the document, a shape, a row) takes them into its native slot when it is done.
    pub(in crate::model) keyed: KeyedList,
    /// The sheets and sections read so far, so that an equal one is the copy of the first ([`share`](crate::model::share)).
    pub(super) share: Share,
    /// The sheets and sections of the part in hand that its elements named.
    defs: Defs,
    /// The name the unit being read gave itself, until the unit is done ([`Dec::shared`]).
    pending_def: Option<String>,
    /// The orders the places read so far held their cells in, each shared by the places that hold it ([`Dec::build_cells`]).
    orders: Orders,
    /// The names of the place being built, in the order of the file: kept to be made again.
    order: Vec<CellName>,
}

/// The cells of one place as they are read, to be built into a map when the place is done ([`Dec::build_cells`]).
#[derive(Default)]
struct CellList(Vec<(CellName, Cell)>);

/// What gives the next child of a part's root, for [`Dec::page_with`] and [`Dec::master_with`]: it is given the decode, so that a stream can hold back the room of a child's
/// tree while the child is read, and gives `None` when there are no more.
pub(in crate::model) type NextChild<'k> = dyn FnMut(&mut Dec<'_>) -> Result<Option<Cow<'k, El>>, CodecError> + 'k;
/// What reads the fields an `s` child of an element holds, for a part read as a stream: the child, and the scope inside it.
pub(in crate::model) type LongField<'a> = dyn FnMut(&mut Dec<'_>, &El, &Scope<Ours>) -> Result<(), CodecError> + 'a;

impl<'b> Dec<'b> {
    pub(crate) fn new(budget: &'b mut Budget, notes: &'b mut Vec<DecodeNote>, blobs: &'b dyn BlobSource) -> Dec<'b> {
        let share = Share::new(if budget.shares() { Sharing::Keep } else { Sharing::Off });
        Dec {
            budget,
            notes,
            blobs,
            records: None,
            cache: HashMap::new(),
            kept_blobs: BTreeMap::new(),
            media: HashMap::new(),
            noted: HashSet::new(),
            unknown: 0,
            shapes: 0,
            part: "document",
            pending: Vec::new(),
            keyed: KeyedList::default(),
            share,
            defs: Defs::default(),
            pending_def: None,
            orders: Orders::default(),
            order: Vec::new(),
        }
    }

    /// This decode, sharing as `mode` says: the save's check keeps no copy of what it reads ([`Sharing::Count`]).
    pub(crate) fn sharing(mut self, mode: Sharing) -> Dec<'b> {
        if self.share.mode != Sharing::Off {
            self.share = Share::new(mode);
        }
        self
    }

    pub(in crate::model) fn part(&self) -> &'static str {
        self.part
    }

    pub(super) fn begin_part(&mut self, part: &'static str) {
        self.part = part;
        self.shapes = 0;
        // The names of the units of a part are the part's own.
        self.defs.clear();
        self.pending_def = None;
    }

    pub(in crate::model) fn saw_unknown(&mut self) {
        self.unknown = self.unknown.saturating_add(1);
    }

    pub(in crate::model) fn bad(&self, why: &'static str) -> CodecError {
        CodecError::malformed(self.part, why)
    }

    // ------------------------------------------------------------------------------------------------------------ charges and fields

    /// An element the codec reads: its items (itself and each attribute), and the bytes of the model it builds, by its kind and its attributes, charged before
    /// anything is built. The text of its attributes is charged by [`Dec::fields`].
    pub(super) fn charge_el(&mut self, e: &El) -> Result<(), CodecError> {
        let attrs = u64::try_from(e.attrs.len()).unwrap_or(u64::MAX);
        self.budget.charge_items(1u64.saturating_add(attrs))?;
        self.budget.charge_bytes(element_bytes(e.local()).saturating_add(attrs.saturating_mul(ATTR_BYTES)))
    }

    /// Pushes a kept node onto the list of one element's kept nodes, charging what the push adds to the list (the room of four at the first, and the header).
    pub(in crate::model) fn push_kept(&mut self, list: &mut Passthrough, after: u32, node: RawNode) -> Result<(), CodecError> {
        self.budget.charge_bytes(push_bytes(list.len(), PLACED_BYTES))?;
        list.push(after, node);
        Ok(())
    }

    /// Pushes an attribute onto the kept attributes of one element, charging what the push adds to the list.
    pub(in crate::model) fn push_attr(&mut self, raw: &mut RawAttrs, name: &str, value: &str) -> Result<(), CodecError> {
        self.budget.charge_bytes(push_bytes(raw.len(), ATTR_PAIR_BYTES))?;
        raw.push(name, value);
        Ok(())
    }

    /// The list of the nodes inside a kept element of `n` children: the room it makes for them, charged where the element is opened.
    pub(in crate::model) fn charge_children(&mut self, n: usize) -> Result<(), CodecError> {
        self.budget.charge_bytes(vec_bytes(n, RAW_NODE_BYTES))
    }

    /// The scope inside `e`, `sc` being the one outside it. **What its namespace declarations make is charged first**, and an element that declares more
    /// prefixes than [`MAX_PREFIXES_PER_ELEMENT`](crate::sheet::ns::MAX_PREFIXES_PER_ELEMENT) is refused before anything is made of them: a frame is a table of the prefixes,
    /// hundreds of bytes for each (`PREFIX_BYTES`), and a part can declare millions.
    pub(in crate::model) fn enter(&mut self, sc: &Scope<Ours>, e: &El) -> Result<Scope<Ours>, CodecError> {
        if let Some(bytes) = frame_charge(e)? {
            self.budget.charge_bytes(bytes)?;
        }
        Ok(sc.enter(e))
    }

    /// An element nothing keeps: its items are charged, and it is counted. It builds nothing.
    pub(in crate::model) fn unknown_el(&mut self, e: &El) -> Result<(), CodecError> {
        self.budget.charge_items(1u64.saturating_add(u64::try_from(e.attrs.len()).unwrap_or(u64::MAX)))?;
        self.saw_unknown();
        Ok(())
    }

    /// Counts the attributes the last `fields` left that nobody took.
    pub(super) fn flush_pending(&mut self) {
        let lost = u64::try_from(self.pending.len()).unwrap_or(u64::MAX);
        self.unknown = self.unknown.saturating_add(lost);
        self.pending.clear();
    }

    /// Reads the fields `e` holds in its attributes and in its `s` children, calling `apply` with each field's name and text (base64 already
    /// undone): `apply` says whether it knew the field. An attribute it did not know is set aside, as written, for [`Dec::native_attrs`]. The element's
    /// items and the bytes of every value are charged before a value is copied. `sc` is the scope inside `e`, which the `s` children are read in.
    pub(in crate::model) fn fields<F>(&mut self, e: &El, sc: &Scope<Ours>, mut apply: F) -> Result<(), CodecError>
    where
        F: FnMut(&mut Dec<'_>, &str, Cow<'_, str>) -> Result<bool, CodecError>,
    {
        self.fields_attrs(e, sc, &mut apply)?;
        for child in e.elements() {
            if !child.is(el::LONG) {
                continue;
            }
            let csc = self.enter(sc, child)?;
            if !csc.is_ours(child) {
                continue;
            }
            self.long_field(child, &csc, &mut apply)?;
        }
        Ok(())
    }

    /// The attributes of `e` as [`Dec::fields`] reads them, and `e` itself charged: its items and the bytes of every value, before a value is copied. A part of a
    /// stream reads its root's attributes here and each `s` child of the root, when it comes, with [`Dec::long_field`].
    pub(super) fn fields_attrs<F>(&mut self, e: &El, _sc: &Scope<Ours>, apply: &mut F) -> Result<(), CodecError>
    where
        F: FnMut(&mut Dec<'_>, &str, Cow<'_, str>) -> Result<bool, CodecError>,
    {
        self.flush_pending();
        self.charge_el(e)?;
        for (key, value) in &e.attrs {
            if key == "xmlns" || key.starts_with("xmlns:") {
                continue;
            }
            self.budget.charge_text(value.len())?;
            let known = match key.strip_suffix(at::B64_SUFFIX) {
                Some(base) => {
                    let text = base64_string(value).ok_or_else(|| self.bad("base64 text that is not base64 of text"))?;
                    apply(self, base, Cow::Owned(text))?
                }
                None => apply(self, key, Cow::Borrowed(value.as_str()))?,
            };
            if !known {
                // Kept, so its name is charged as its value was.
                self.budget.charge_text(key.len())?;
                self.pending.push((key.clone(), value.clone()));
            }
        }
        Ok(())
    }

    /// One field held in an `s` child (a text too long for an attribute): `child` is the element, `csc` the scope inside it, and it is the codec's own.
    pub(super) fn long_field<F>(&mut self, child: &El, _csc: &Scope<Ours>, apply: &mut F) -> Result<(), CodecError>
    where
        F: FnMut(&mut Dec<'_>, &str, Cow<'_, str>) -> Result<bool, CodecError>,
    {
        let (mut name, mut b64) = (String::new(), false);
        self.charge_el(child)?;
        for (k, v) in &child.attrs {
            if k == at::N_LONG {
                name.clone_from(v);
            } else if k == at::B64 {
                b64 = self.flag(v)?;
            }
        }
        let text = self.element_text(child)?;
        let text = if b64 { base64_string(&text).ok_or_else(|| self.bad("base64 text that is not base64 of text"))? } else { text };
        if !apply(self, &name, Cow::Owned(text))? {
            // A long field this build does not know: it cannot be kept as an attribute, and is counted.
            self.saw_unknown();
        }
        Ok(())
    }

    /// The direct text of `e`, charged by its bytes (and one item for each node of it) before it is joined.
    pub(in crate::model) fn element_text(&mut self, e: &El) -> Result<String, CodecError> {
        let mut total = 0usize;
        let mut nodes = 0u64;
        for node in &e.children {
            if let Node::Text(t) | Node::CData(t) = node {
                total = total.saturating_add(t.len());
                nodes = nodes.saturating_add(1);
            }
        }
        self.budget.charge_items(nodes)?;
        self.budget.charge_text(total)?;
        let mut out = String::new();
        out.try_reserve(total).map_err(|_| limit("bytes of the model in memory", total))?;
        for node in &e.children {
            if let Node::Text(t) | Node::CData(t) = node {
                out.push_str(t);
            }
        }
        Ok(out)
    }

    pub(in crate::model) fn u32(&self, text: &str) -> Result<u32, CodecError> {
        text.parse::<u32>().map_err(|_| self.bad("a number that is not a number"))
    }

    pub(in crate::model) fn flag(&self, text: &str) -> Result<bool, CodecError> {
        match text {
            "1" | "true" => Ok(true),
            "0" | "false" => Ok(false),
            _ => Err(self.bad("a flag that is neither 1 nor 0")),
        }
    }

    pub(in crate::model) fn arc(text: &str) -> Arc<str> {
        Arc::from(text)
    }

    /// The attributes the last `fields` did not know, as the model keeps them: as written, each prefixed name after the declaration of its prefix, taken
    /// from the scope, so that they are written back as the XML they were. `sc` is the scope inside the element they were on. Call it right after `fields`.
    pub(in crate::model) fn native_attrs(&mut self, sc: &Scope<Ours>) -> Result<RawAttrs, CodecError> {
        let mut raw = RawAttrs::new();
        let mut declared: BTreeSet<String> = BTreeSet::new();
        let pending = std::mem::take(&mut self.pending);
        self.hold_named_by_attrs(&pending)?;
        for (key, value) in pending {
            // What is kept is written back as it stands, and the writer's cap is the reader's: a value that would be too long once it is spelled the way the
            // writer spells it (a quote is six bytes) is refused here, so that a drawing that opens is one that saves.
            if attr_written_len(&value) > ATTR_WRITTEN_MAX {
                return Err(limit("bytes of an unknown attribute as written", ATTR_WRITTEN_MAX));
            }
            self.budget.charge_bytes(UNKNOWN_ATTR_BYTES)?;
            if let Some((prefix, _)) = key.split_once(':')
                && prefix != "xml"
                && declared.insert(prefix.to_owned())
                && let Some(uri) = sc.bound(prefix)
            {
                if prefix == PREFIX {
                    // The codec's own prefix is declared by every part it writes, for its own namespace: kept, it would be declared twice. Bound to another
                    // namespace it could not be written back at all, and every element of the part would change namespace with it.
                    if uri != URN {
                        return Err(self.bad("the codec's own prefix bound to another namespace on an attribute"));
                    }
                } else {
                    // The declaration is copied from the scope, where the reader read it as written in the file: a namespace of quotes is spelled longer by the
                    // writer than it was in the file, and one the writer cannot spell within the reader's cap would be a part that does not open.
                    if attr_written_len(&uri) > ATTR_WRITTEN_MAX {
                        return Err(limit("bytes of an unknown attribute as written", ATTR_WRITTEN_MAX));
                    }
                    self.budget.charge_text(uri.len())?;
                    self.push_attr(&mut raw, &format!("xmlns:{prefix}"), &uri)?;
                }
            }
            self.push_attr(&mut raw, &key, &value)?;
        }
        Ok(raw)
    }

    /// An object's native content in the making: its unknown attributes, taken from the last `fields`, and no nodes yet.
    pub(super) fn start_native(&mut self, sc: &Scope<Ours>) -> Result<Kept, CodecError> {
        Ok(Kept { raw: self.native_attrs(sc)?, kept: Passthrough::new() })
    }

    /// Calls `each` with every child element of `e` that is the codec's own and is not an `s` (those are fields): `each` says whether it took the
    /// element. An element of another namespace, and one `each` did not take, is what a newer build wrote: with a `native` list it is kept there, with
    /// the number of known children before it, and without one it is charged and counted. `sc` is the scope inside `e`.
    pub(in crate::model) fn children<F>(
        &mut self,
        e: &El,
        sc: &Scope<Ours>,
        mut native: Option<&mut Passthrough>,
        mut each: F,
    ) -> Result<(), CodecError>
    where
        F: FnMut(&mut Dec<'_>, &El, &str, &Scope<Ours>) -> Result<bool, CodecError>,
    {
        let mut state = ChildLoop::new();
        for child in e.elements() {
            self.child_step(&mut state, child, sc, native.as_deref_mut(), &mut each, None)?;
        }
        Ok(())
    }

    /// One child of an element, as [`Dec::children`] treats each: `state` is what the elements before it left (how many known children, and which of the once-only
    /// ones were seen). A part that is read as a stream calls this for each child as it comes, with `long` to read the fields an `s` child holds (the elements of a
    /// tree have those read before, by [`Dec::fields`]).
    pub(super) fn child_step<F>(
        &mut self,
        state: &mut ChildLoop,
        child: &El,
        sc: &Scope<Ours>,
        native: Option<&mut Passthrough>,
        each: &mut F,
        long: Option<&mut LongField<'_>>,
    ) -> Result<(), CodecError>
    where
        F: FnMut(&mut Dec<'_>, &El, &str, &Scope<Ours>) -> Result<bool, CodecError>,
    {
        let csc = self.enter(sc, child)?;
        let consumed = if !csc.is_ours(child) {
            false
        } else if child.local() == el::LONG {
            if let Some(read) = long {
                read(self, child, &csc)?;
            }
            true
        } else {
            match ONCE.iter().position(|once| *once == child.local()) {
                // A second of what an element holds one of is not read: the unknown content that the records of the first kept would be left with
                // none (their entries are in the owner's list under keys the second's records would not take back).
                Some(i) if state.seen.get(i).copied().unwrap_or(false) => {
                    self.unknown_el(child)?;
                    true
                }
                Some(i) => {
                    if let Some(flag) = state.seen.get_mut(i) {
                        *flag = true;
                    }
                    each(self, child, child.local(), &csc)?
                }
                None => each(self, child, child.local(), &csc)?,
            }
        };
        if consumed {
            state.known = state.known.saturating_add(1);
            return Ok(());
        }
        match native {
            Some(list) => {
                let raw = self.unknown_element(child, sc)?;
                self.push_kept(list, state.known, RawNode::Element(raw))?;
            }
            None => self.unknown_el(child)?,
        }
        Ok(())
    }

    /// An unknown element and all that is in it, as a kept element that writes back as XML that is well-formed where it stands: every namespace declaration
    /// its names use that it does not declare itself is taken from `sc` (the scope it was read in) and put on it. The copy keeps its own stack, at most
    /// [`MAX_KEPT_DEPTH`](crate::model::encode::MAX_KEPT_DEPTH) levels deep, and every element and string is charged before it is stored.
    pub(in crate::model) fn unknown_element(&mut self, root: &El, sc: &Scope<Ours>) -> Result<RawElement, CodecError> {
        let mut used: BTreeSet<String> = BTreeSet::new();
        let mut done = self.walk_kept(root, &mut used)?;
        let mut declarations = self.declarations_for(root, &used, sc)?;
        if !declarations.is_empty() {
            let own: Vec<(String, String)> = done.attrs.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
            declarations.extend(own);
            done.attrs = RawAttrs::from_pairs(declarations);
        }
        // A blob that only this content names is held with the drawing, so that a save writes it under the number the content names (5.3).
        self.hold_kept_blobs(&done)?;
        Ok(done)
    }

    // ------------------------------------------------------------------------------------------------------------ blobs

    /// The bytes of blob `id`: from the cache, or charged by the size its record states and fetched. `None` when they are lost: there is no record,
    /// the source has none, or what it gave is not what the record states. A fragment has no records and is charged by what the source gave.
    pub(in crate::model) fn blob(&mut self, id: u32) -> Result<Option<Arc<[u8]>>, CodecError> {
        if let Some(held) = self.cache.get(&id) {
            return Ok(held.clone());
        }
        let found = match &self.records {
            Some(records) => match records.get(&id) {
                None => None,
                Some(record) => {
                    self.budget.charge_blob(record.size)?;
                    self.blobs
                        .get(BlobId(id))
                        .filter(|bytes| u64::try_from(bytes.len()).ok() == Some(record.size) && stamp_of_bytes(bytes) == record.stamp)
                }
            },
            None => match self.blobs.get(BlobId(id)) {
                Some(bytes) => {
                    self.budget.charge_blob(u64::try_from(bytes.len()).unwrap_or(u64::MAX))?;
                    Some(bytes)
                }
                None => None,
            },
        };
        self.cache.insert(id, found.clone());
        Ok(found)
    }

    /// The note of a picture whose bytes are lost: one for each blob.
    pub(in crate::model) fn lost_picture(&mut self, id: u32) -> Result<(), CodecError> {
        if self.noted.insert(id) {
            self.budget.charge_items(1)?;
            self.notes.push(DecodeNote::PictureLost { blob: BlobId(id) });
        }
        Ok(())
    }

    /// The note of a part whose bytes are lost.
    pub(in crate::model) fn lost_part(&mut self, name: &str) -> Result<(), CodecError> {
        self.budget.charge_items(1)?;
        self.notes.push(DecodeNote::PartLost { name: name.to_owned() });
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------------------ the document

    fn props(&mut self, e: &El, sc: &Scope<Ours>) -> Result<DocProps, CodecError> {
        let mut p = DocProps::default();
        self.fields(e, sc, |_, n, v| {
            let slot = match n {
                at::SUBJECT => &mut p.subject,
                at::CREATOR => &mut p.creator,
                at::LAST_MODIFIED_BY => &mut p.last_modified_by,
                at::KEYWORDS => &mut p.keywords,
                at::DESCRIPTION => &mut p.description,
                at::CATEGORY => &mut p.category,
                at::COMPANY => &mut p.company,
                at::MANAGER => &mut p.manager,
                at::HYPERLINK_BASE => &mut p.hyperlink_base,
                at::APP_VERSION => &mut p.app_version,
                at::CREATED => &mut p.created,
                at::MODIFIED => &mut p.modified,
                at::LAST_PRINTED => &mut p.last_printed,
                at::LANGUAGE => &mut p.language,
                _ => return Ok(false),
            };
            *slot = Some(Self::arc(&v));
            Ok(true)
        })?;
        let mut custom = Vec::new();
        self.children(e, sc, None, |d, child, local, csc| {
            if local == el::CUSTOM {
                custom.push(d.custom_prop(child, csc)?);
                return Ok(true);
            }
            Ok(false)
        })?;
        p.custom = custom;
        Ok(p)
    }

    fn color(&mut self, e: &El, sc: &Scope<Ours>) -> Result<ColorEntry, CodecError> {
        let (mut ix, mut rgb) = (0u32, Self::arc(""));
        self.fields(e, sc, |d, n, v| {
            match n {
                at::IX => ix = d.u32(&v)?,
                at::RGB => rgb = Self::arc(&v),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.record_unknowns(e, sc, "color", &ix.to_string())?;
        Ok(ColorEntry { ix, rgb })
    }

    fn font(&mut self, e: &El, sc: &Scope<Ours>) -> Result<FaceName, CodecError> {
        let mut name_u = Self::arc("");
        self.fields(e, sc, |_, n, v| {
            if n == at::NAME_U {
                name_u = Self::arc(&v);
                return Ok(true);
            }
            Ok(false)
        })?;
        let mut native = self.start_native(sc)?;
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            if local == el::EXT {
                d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?;
                return Ok(true);
            }
            if local == el::ATTR { d.rest_child(&mut rest, child, csc) } else { Ok(false) }
        })?;
        set_native(&mut ext, native);
        Ok(FaceName { name_u, raw: rest.raw, ext })
    }

    /// A theme element: its part name and bytes. `None` when the bytes are lost, with a note.
    fn theme(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<Theme>, CodecError> {
        let (mut part, mut blob) = (Self::arc(""), None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::PART => part = Self::arc(&v),
                at::BLOB => blob = Some(d.u32(&v)?),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let Some(blob) = blob else { return Err(self.bad("a theme with no blob")) };
        match self.blob(blob)? {
            Some(bytes) => Ok(Some(Theme { part, bytes, ..Theme::default() })),
            None => {
                self.budget.charge_items(1)?;
                self.notes.push(DecodeNote::ThemeLost { part: part.to_string() });
                Ok(None)
            }
        }
    }

    /// The `el` element a `solution` holds, as a kept element.
    fn solution(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<RawElement>, CodecError> {
        self.fields(e, sc, |_, _, _| Ok(false))?;
        let mut found = None;
        self.children(e, sc, None, |d, child, local, csc| {
            if local == el::KEPT_EL && found.is_none() {
                found = Some(d.raw_element(child, csc)?);
                return Ok(true);
            }
            Ok(false)
        })?;
        Ok(found)
    }

    pub(crate) fn style(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Style, CodecError> {
        let outer = std::mem::take(&mut self.keyed);
        let (mut id, mut name, mut name_u) = (0u32, None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::ID => id = d.u32(&v)?,
                at::NAME => name = Some(Self::arc(&v)),
                at::NAME_U => name_u = Some(Self::arc(&v)),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let mut native = self.start_native(sc)?;
        let mut sheet: Option<Arc<Sheet>> = None;
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::SHEET | el::SAME => {
                    // A place holds one sheet: the first, whether it is a `sheet` or a `same` that stands for one; a second is not read and is counted.
                    if sheet.is_some() {
                        d.unknown_el(child)?;
                    } else if local == el::SHEET {
                        sheet = d.shared::<Sheet>(child, csc)?;
                    } else {
                        sheet = d.same::<Sheet>(child, csc)?;
                    }
                }
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, odf| d.odf_style(o, osc, odf))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        // What a newer build wrote on the style's held values, kept under their keys (the style's own, as a shape's).
        for record in std::mem::replace(&mut self.keyed, outer).entries {
            self.push_kept(&mut native.kept, 0, RawNode::Element(record))?;
        }
        set_native(&mut ext, native);
        Ok(Style { id, name, name_u, sheet: sheet.unwrap_or_else(|| self.share.default_sheet()), raw: rest.raw, passthrough: rest.kept, ext })
    }

    // ------------------------------------------------------------------------------------------------------------ pages and masters

    pub(crate) fn page(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Page, CodecError> {
        let mut kids = e.elements();
        self.page_with(e, sc, &mut |_| Ok(kids.next().map(Cow::Borrowed)))
    }

    /// A page whose root is `head` (its attributes; the children it holds, if any, are not read from it) and whose children are what `next` gives, one at a time, until
    /// it gives none: the elements of a tree, or the children a stream of the part reads as they come ([`PartSource::page_bytes`](crate::model::PartSource::page_bytes)), each let go before the next is asked for.
    /// `next` is given the decode, so that a stream can hold back the room of the tree of a child that is more than the tree pool ([`Budget::reserve_child`]) for as long as
    /// the child is read. A field held in an `s` child is read where the child stands.
    pub(super) fn page_with<'k>(&mut self, head: &El, sc: &Scope<Ours>, next: &mut NextChild<'k>) -> Result<Page, CodecError> {
        self.begin_part("page");
        let (mut id, mut name, mut name_u, mut background, mut back_page, mut rel_id, mut part_name) =
            (0u32, Self::arc(""), None, false, None, None, None);
        let mut apply = |d: &mut Dec<'_>, n: &str, v: Cow<'_, str>| -> Result<bool, CodecError> {
            match n {
                at::ID => id = d.u32(&v)?,
                at::NAME => name = Self::arc(&v),
                at::NAME_U => name_u = Some(Self::arc(&v)),
                at::BACKGROUND => background = d.flag(&v)?,
                at::BACK_PAGE => back_page = Some(d.u32(&v)?),
                at::REL_ID => rel_id = Some(Self::arc(&v)),
                at::PART_NAME => part_name = Some(Self::arc(&v)),
                _ => return Ok(false),
            }
            Ok(true)
        };
        self.fields_attrs(head, sc, &mut apply)?;
        let mut native = self.start_native(sc)?;
        let mut sheet: Option<Arc<Sheet>> = None;
        let mut shapes: Vec<Arc<Shape>> = Vec::new();
        let mut connects: Vec<Connect> = Vec::new();
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        let mut each = |d: &mut Dec<'_>, child: &El, local: &str, csc: &Scope<Ours>| -> Result<bool, CodecError> {
            match local {
                el::SHEET | el::SAME => {
                    // A place holds one sheet: the first, whether it is a `sheet` or a `same` that stands for one; a second is not read and is counted.
                    if sheet.is_some() {
                        d.unknown_el(child)?;
                    } else if local == el::SHEET {
                        sheet = d.shared::<Sheet>(child, csc)?;
                    } else {
                        sheet = d.same::<Sheet>(child, csc)?;
                    }
                }
                el::SHAPE => shapes.push(Arc::new(d.shape(child, csc, 1)?)),
                el::CONNECT => connects.push(d.connect(child, csc)?),
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, odf| d.odf_page(o, osc, odf))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        };
        let mut state = ChildLoop::new();
        let mut long = |d: &mut Dec<'_>, child: &El, csc: &Scope<Ours>| d.long_field(child, csc, &mut apply);
        while let Some(child) = next(self)? {
            self.child_step(&mut state, &child, sc, Some(&mut native.kept), &mut each, Some(&mut long))?;
        }
        set_native(&mut ext, native);
        Ok(Page {
            id,
            name,
            name_u,
            background,
            back_page,
            rel_id,
            sheet: sheet.unwrap_or_else(|| self.share.default_sheet()),
            shapes: ShapeList::from_vec(shapes),
            connects: Connects::from_vec(connects),
            raw: rest.raw,
            passthrough: rest.kept,
            ext,
            part_name,
        })
    }

    pub(crate) fn master(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Master, CodecError> {
        let mut kids = e.elements();
        self.master_with(e, sc, &mut |_| Ok(kids.next().map(Cow::Borrowed)))
    }

    /// A master whose root is `head` and whose children are what `next` gives ([`Dec::page_with`]).
    pub(super) fn master_with<'k>(&mut self, head: &El, sc: &Scope<Ours>, next: &mut NextChild<'k>) -> Result<Master, CodecError> {
        self.begin_part("master");
        let (mut id, mut name, mut name_u, mut unique_id, mut pattern_flags, mut rel_id, mut icon, mut part_name) =
            (0u32, None, None, None, None, None, None, None);
        let mut apply = |d: &mut Dec<'_>, n: &str, v: Cow<'_, str>| -> Result<bool, CodecError> {
            match n {
                at::ID => id = d.u32(&v)?,
                at::NAME => name = Some(Self::arc(&v)),
                at::NAME_U => name_u = Some(Self::arc(&v)),
                at::UNIQUE_ID => unique_id = Some(Self::arc(&v)),
                at::PATTERN_FLAGS => pattern_flags = Some(d.u32(&v)?),
                at::REL_ID => rel_id = Some(Self::arc(&v)),
                at::ICON => icon = Some(Self::arc(&v)),
                at::PART_NAME => part_name = Some(Self::arc(&v)),
                _ => return Ok(false),
            }
            Ok(true)
        };
        self.fields_attrs(head, sc, &mut apply)?;
        let mut native = self.start_native(sc)?;
        let mut sheet: Option<Arc<Sheet>> = None;
        let mut shapes: Vec<Arc<Shape>> = Vec::new();
        let mut connects: Vec<Connect> = Vec::new();
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        let mut each = |d: &mut Dec<'_>, child: &El, local: &str, csc: &Scope<Ours>| -> Result<bool, CodecError> {
            match local {
                el::SHEET | el::SAME => {
                    // A place holds one sheet: the first, whether it is a `sheet` or a `same` that stands for one; a second is not read and is counted.
                    if sheet.is_some() {
                        d.unknown_el(child)?;
                    } else if local == el::SHEET {
                        sheet = d.shared::<Sheet>(child, csc)?;
                    } else {
                        sheet = d.same::<Sheet>(child, csc)?;
                    }
                }
                el::SHAPE => shapes.push(Arc::new(d.shape(child, csc, 1)?)),
                el::CONNECT => connects.push(d.connect(child, csc)?),
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        };
        let mut state = ChildLoop::new();
        let mut long = |d: &mut Dec<'_>, child: &El, csc: &Scope<Ours>| d.long_field(child, csc, &mut apply);
        while let Some(child) = next(self)? {
            self.child_step(&mut state, &child, sc, Some(&mut native.kept), &mut each, Some(&mut long))?;
        }
        set_native(&mut ext, native);
        Ok(Master {
            id,
            name,
            name_u,
            unique_id,
            pattern_flags,
            rel_id,
            icon,
            sheet: sheet.unwrap_or_else(|| self.share.default_sheet()),
            shapes: ShapeList::from_vec(shapes),
            connects: Connects::from_vec(connects),
            raw: rest.raw,
            passthrough: rest.kept,
            ext,
            part_name,
        })
    }

    /// A page part's tree, read: its root is the page element, the page is decoded, and its `ID` is the one the document part's list gives.
    pub(in crate::model) fn read_page(&mut self, tree: &El, id: u32) -> Result<Page, CodecError> {
        let sc = part_scope(self, tree, el::PAGE, "page")?;
        let page = self.page(tree, &sc)?;
        if page.id != id {
            return Err(CodecError::malformed("page", "a page part whose ID is not the one the list gives"));
        }
        Ok(page)
    }

    /// A page part's bytes, read **as a stream of the children of its root**: the root's start tag and then each child, whole, one at a time, so that the tree held is one
    /// child's and not the part's ([`stream_pull`]). What is read is what [`Dec::read_page`] reads of the tree of the same bytes, charged the same.
    pub(in crate::model) fn read_page_bytes(&mut self, bytes: &[u8], id: u32) -> Result<Page, CodecError> {
        let text = stream_text(bytes, "page")?;
        let (mut pull, head) = stream_pull(&text, "page")?;
        let sc = part_scope(self, &head, el::PAGE, "page")?;
        let mut held = 0u64;
        let page = self.page_with(&head, &sc, &mut |d| stream_child(d, &mut pull, &mut held, "page"))?;
        pull.finish().map_err(|e| xml_error("page", &e))?;
        if page.id != id {
            return Err(CodecError::malformed("page", "a page part whose ID is not the one the list gives"));
        }
        Ok(page)
    }

    /// A master part's tree, read, as [`Dec::read_page`] reads a page's.
    pub(in crate::model) fn read_master(&mut self, tree: &El, id: u32) -> Result<Master, CodecError> {
        let sc = part_scope(self, tree, el::MASTER, "master")?;
        let master = self.master(tree, &sc)?;
        if master.id != id {
            return Err(CodecError::malformed("master", "a master part whose ID is not the one the list gives"));
        }
        Ok(master)
    }

    /// A master part's bytes, read as a stream ([`Dec::read_page_bytes`]).
    pub(in crate::model) fn read_master_bytes(&mut self, bytes: &[u8], id: u32) -> Result<Master, CodecError> {
        let text = stream_text(bytes, "master")?;
        let (mut pull, head) = stream_pull(&text, "master")?;
        let sc = part_scope(self, &head, el::MASTER, "master")?;
        let mut held = 0u64;
        let master = self.master_with(&head, &sc, &mut |d| stream_child(d, &mut pull, &mut held, "master"))?;
        pull.finish().map_err(|e| xml_error("master", &e))?;
        if master.id != id {
            return Err(CodecError::malformed("master", "a master part whose ID is not the one the list gives"));
        }
        Ok(master)
    }

    fn connect(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Connect, CodecError> {
        let (mut from_sheet, mut from_cell, mut from_part, mut to_sheet, mut to_cell, mut to_part) = (0u32, None, None, 0u32, None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::FROM_SHEET => from_sheet = d.u32(&v)?,
                at::FROM_CELL => from_cell = Some(Self::arc(&v)),
                at::FROM_PART => from_part = Some(d.u32(&v)?),
                at::TO_SHEET => to_sheet = d.u32(&v)?,
                at::TO_CELL => to_cell = Some(Self::arc(&v)),
                at::TO_PART => to_part = Some(d.u32(&v)?),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let mut native = self.start_native(sc)?;
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            if local == el::EXT {
                d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?;
                return Ok(true);
            }
            if local == el::ATTR { d.rest_child(&mut rest, child, csc) } else { Ok(false) }
        })?;
        set_native(&mut ext, native);
        Ok(Connect { from_sheet, from_cell, from_part, to_sheet, to_cell, to_part, raw: rest.raw, ext, derived: false })
    }

    // ------------------------------------------------------------------------------------------------------------ shapes

    /// A shape and what is under it. `depth` is 1 for a shape of a page or master. The depth and the part's shape count are checked before anything is
    /// built or charged for the shape; the recursion is one small frame for each level, and at most 200.
    pub(crate) fn shape(&mut self, e: &El, sc: &Scope<Ours>, depth: usize) -> Result<Shape, CodecError> {
        if depth > MAX_SHAPE_DEPTH {
            return Err(limit("levels of nested shapes", MAX_SHAPE_DEPTH));
        }
        self.shapes = self.shapes.saturating_add(1);
        if self.shapes > MAX_SHAPES_PER_PAGE {
            return Err(limit("shapes in a part", MAX_SHAPES_PER_PAGE));
        }
        let outer = std::mem::take(&mut self.keyed);
        let mut f = ShapeFields::default();
        self.fields(e, sc, |d, n, v| f.apply(d, n, &v))?;
        let mut native = self.start_native(sc)?;
        let mut sheet: Option<Arc<Sheet>> = None;
        let mut text = None;
        let mut foreign = None;
        let mut children: Vec<Arc<Shape>> = Vec::new();
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::SHEET | el::SAME => {
                    // A place holds one sheet: the first, whether it is a `sheet` or a `same` that stands for one; a second is not read and is counted.
                    if sheet.is_some() {
                        d.unknown_el(child)?;
                    } else if local == el::SHEET {
                        sheet = d.shared::<Sheet>(child, csc)?;
                    } else {
                        sheet = d.same::<Sheet>(child, csc)?;
                    }
                }
                el::TEXT => text = Some(Arc::new(d.text(child, csc)?)),
                el::FOREIGN => foreign = Some(Arc::new(d.foreign(child, csc)?)),
                el::SHAPE => children.push(Arc::new(d.shape(child, csc, depth.saturating_add(1))?)),
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, odf| d.odf_shape(o, osc, odf))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        for record in std::mem::replace(&mut self.keyed, outer).entries {
            self.push_kept(&mut native.kept, 0, RawNode::Element(record))?;
        }
        set_native(&mut ext, native);
        Ok(Shape {
            id: f.id,
            name: f.name,
            name_u: f.name_u,
            kind: f.kind,
            master: f.master,
            master_shape: f.master_shape,
            del: f.del,
            sheet: sheet.unwrap_or_else(|| self.share.default_sheet()),
            text,
            data1: f.data1,
            data2: f.data2,
            data3: f.data3,
            foreign,
            children: ShapeList::from_vec(children),
            raw: rest.raw,
            passthrough: rest.kept,
            ext,
        })
    }

    fn text(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Text, CodecError> {
        let outer = std::mem::take(&mut self.keyed);
        self.fields(e, sc, |_, _, _| Ok(false))?;
        // The attributes of the text element that no build here knows are the slot's native attributes; the unknown elements among its children are parts
        // (`NativeRaw`), and those inside its `ext` element are the slot's native nodes.
        let mut native = self.start_native(sc)?;
        let mut ext = Ext::default();
        let mut ext_seen = false;
        let mut parts: Vec<TextPart> = Vec::new();
        for node in &e.children {
            match node {
                Node::Text(t) | Node::CData(t) => {
                    self.budget.charge_items(1)?;
                    self.budget.charge_bytes(TEXT_PART_BYTES.saturating_add(text_bytes(t.len())))?;
                    parts.push(TextPart::Chars(Self::arc(t)));
                }
                // The codec writes neither; one a tool added is layout.
                Node::Comment(_) | Node::Pi { .. } => {}
                Node::El(child) => {
                    let csc = self.enter(sc, child)?;
                    if !csc.is_ours(child) {
                        parts.push(TextPart::NativeRaw(Box::new(RawNode::Element(self.unknown_element(child, sc)?))));
                        continue;
                    }
                    match child.local() {
                        l if l == el::CHARS => parts.push(TextPart::Chars(Self::arc(&self.text_node(child, &csc)?))),
                        l if l == el::CP => parts.push(TextPart::Cp(self.marker(child, &csc)?)),
                        l if l == el::PP => parts.push(TextPart::Pp(self.marker(child, &csc)?)),
                        l if l == el::TP => parts.push(TextPart::Tp(self.marker(child, &csc)?)),
                        l if l == el::FLD => {
                            let mut ix = 0u32;
                            let text = self.text_node_with(child, &csc, |d, n, v| {
                                if n == at::IX {
                                    ix = d.u32(&v)?;
                                    return Ok(true);
                                }
                                Ok(false)
                            })?;
                            parts.push(TextPart::Fld { ix, text: Self::arc(&text) });
                        }
                        l if l == el::KEPT => {
                            if let (_, Some(node)) = self.kept_node_of(child, &csc)? {
                                parts.push(TextPart::Raw(node));
                            }
                        }
                        // A newer build's text, comment or instruction, in data form.
                        l if l == el::KEPT_TEXT || l == el::KEPT_COMMENT || l == el::KEPT_PI => {
                            if let Some(node) = self.node_of(child, &csc)? {
                                parts.push(TextPart::NativeRaw(Box::new(node)));
                            }
                        }
                        l if l == el::ODF_RAW => {
                            if let Some(node) = self.wrapped_node(child, &csc)? {
                                parts.push(TextPart::OdfRaw(Box::new(node)));
                            }
                        }
                        // The first `ext` is the text's slot; another is not read.
                        l if l == el::EXT && ext_seen => self.unknown_el(child)?,
                        l if l == el::EXT => {
                            ext_seen = true;
                            self.ext_child_native(child, &csc, &mut ext, &mut native.kept, |d, o, osc, odf| d.odf_text(o, osc, odf))?;
                        }
                        // A long field of a text is read with its fields, which a text has none of.
                        l if l == el::LONG => {}
                        // An element of the codec's own namespace that this build does not know: what a newer build wrote inside the text.
                        _ => parts.push(TextPart::NativeRaw(Box::new(RawNode::Element(self.unknown_element(child, sc)?)))),
                    }
                }
            }
        }
        for record in std::mem::replace(&mut self.keyed, outer).entries {
            self.push_kept(&mut native.kept, 0, RawNode::Element(record))?;
        }
        set_native(&mut ext, native);
        Ok(Text { parts, ext })
    }

    /// The node an `odf-raw` wrapper holds: its one `el`, `txt`, `comment` or `pi` child.
    fn wrapped_node(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<RawNode>, CodecError> {
        self.fields(e, sc, |_, _, _| Ok(false))?;
        let mut found = None;
        self.children(e, sc, None, |d, child, _, csc| {
            if found.is_none()
                && let Some(n) = d.node_of(child, csc)?
            {
                found = Some(n);
                return Ok(true);
            }
            Ok(false)
        })?;
        Ok(found)
    }

    fn marker(&mut self, e: &El, sc: &Scope<Ours>) -> Result<u32, CodecError> {
        let mut ix = 0u32;
        self.fields(e, sc, |d, n, v| {
            if n == at::IX {
                ix = d.u32(&v)?;
                return Ok(true);
            }
            Ok(false)
        })?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        Ok(ix)
    }

    fn foreign(&mut self, e: &El, sc: &Scope<Ours>) -> Result<ForeignData, CodecError> {
        let (mut rel_id, mut text) = (None, None);
        self.fields(e, sc, |_, n, v| {
            match n {
                at::REL_ID => rel_id = Some(Self::arc(&v)),
                at::TEXT => text = Some(Self::arc(&v)),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let mut native = self.start_native(sc)?;
        let mut picture = None;
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::PICTURE => picture = d.picture(child, csc)?,
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        set_native(&mut ext, native);
        Ok(ForeignData { attrs: rest.raw, rel_id, picture, text, passthrough: rest.kept, ext })
    }

    fn picture(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<Arc<Media>>, CodecError> {
        let (mut part, mut content_type, mut blob) = (String::new(), String::new(), None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::PART => part = v.into_owned(),
                at::TYPE => content_type = v.into_owned(),
                at::BLOB => blob = Some(d.u32(&v)?),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        let Some(blob) = blob else { return Err(self.bad("a picture with no blob")) };
        let Some(bytes) = self.blob(blob)? else {
            self.lost_picture(blob)?;
            return Ok(None);
        };
        if let Some(shared) = self.media.get(&blob).and_then(|list| list.iter().find(|m| *m.part == *part && *m.content_type == *content_type)) {
            return Ok(Some(Arc::clone(shared)));
        }
        let media = Arc::new(Media { part: Self::arc(&part), content_type: Self::arc(&content_type), bytes });
        let list = self.media.entry(blob).or_default();
        if list.len() < MEDIA_SHARED_PER_BLOB {
            list.push(Arc::clone(&media));
        }
        Ok(Some(media))
    }

    // ------------------------------------------------------------------------------------------------------------ sheets

    pub(crate) fn sheet(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Sheet, CodecError> {
        let mut links = Links::default();
        self.fields(e, sc, |d, n, v| {
            match n {
                at::LINE_STYLE => links.line = Some(d.u32(&v)?),
                at::FILL_STYLE => links.fill = Some(d.u32(&v)?),
                at::TEXT_STYLE => links.text = Some(d.u32(&v)?),
                at::DEF => d.named(v.into_owned()),
                at::FP => {}
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let mut native = self.start_native(sc)?;
        let mut cells = CellList::default();
        let mut sections: Vec<Arc<Section>> = Vec::new();
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::CELL => d.put_cell(&mut cells, child, csc)?,
                el::SECTION => {
                    if sections.len() >= MAX_SECTIONS_PER_SHEET {
                        return Err(limit("sections in a sheet", MAX_SECTIONS_PER_SHEET));
                    }
                    sections.extend(d.shared::<Section>(child, csc)?);
                }
                el::SAME => {
                    if sections.len() >= MAX_SECTIONS_PER_SHEET {
                        return Err(limit("sections in a sheet", MAX_SECTIONS_PER_SHEET));
                    }
                    sections.extend(d.same::<Section>(child, csc)?);
                }
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        set_native(&mut ext, native);
        let cells = self.build_cells(cells)?;
        Ok(Sheet { links, cells, sections, raw: rest.raw, passthrough: rest.kept, ext })
    }

    pub(super) fn section(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Section, CodecError> {
        let (mut name, mut ix, mut del) = (String::new(), None, false);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::N => name = v.into_owned(),
                at::SECTION_IX => ix = Some(d.u32(&v)?),
                at::SECTION_DEL => del = d.flag(&v)?,
                at::DEF => d.named(v.into_owned()),
                at::FP => {}
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        self.check_name(&name)?;
        let mut native = self.start_native(sc)?;
        let mut cells = CellList::default();
        let mut rows: Vec<Arc<Row>> = Vec::new();
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::CELL => d.put_cell(&mut cells, child, csc)?,
                el::ROW => {
                    if rows.len() >= MAX_ROWS_PER_SECTION {
                        return Err(limit("rows in a section", MAX_ROWS_PER_SECTION));
                    }
                    rows.push(Arc::new(d.row(child, csc)?));
                }
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        set_native(&mut ext, native);
        let cells = self.build_cells(cells)?;
        Ok(Section { name: SectionName::new(&name), ix, del, cells, rows: Rows::from(rows), raw: rest.raw, passthrough: rest.kept, ext })
    }

    fn row(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Row, CodecError> {
        let outer = std::mem::take(&mut self.keyed);
        let (mut name, mut ix, mut local_name, mut row_type, mut del) = (None, None, None, None, false);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::N => name = Some(Self::arc(&v)),
                at::SECTION_IX => ix = Some(d.u32(&v)?),
                at::LOCAL_NAME => local_name = Some(Self::arc(&v)),
                at::ROW_T => row_type = Some(Self::arc(&v)),
                at::SECTION_DEL => del = d.flag(&v)?,
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        if let Some(name) = &name {
            self.check_name(name)?;
        }
        let mut native = self.start_native(sc)?;
        let mut cells = CellList::default();
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            match local {
                el::CELL => d.put_cell(&mut cells, child, csc)?,
                el::EXT => d.ext_child(child, csc, &mut ext, |d, o, osc, odf| d.odf_row(o, osc, odf))?,
                _ => return d.rest_child(&mut rest, child, csc),
            }
            Ok(true)
        })?;
        for record in std::mem::replace(&mut self.keyed, outer).entries {
            self.push_kept(&mut native.kept, 0, RawNode::Element(record))?;
        }
        set_native(&mut ext, native);
        let cells = self.build_cells(cells)?;
        Ok(Row { name, ix, local_name, row_type, del, cells, raw: rest.raw, passthrough: rest.kept, ext })
    }

    /// A unit (a sheet or a section) as a shared copy ([`share`](crate::model::share)): a unit that is the same as one read before (its key is known **and its stream is the
    /// same**, byte for byte: the key only finds the candidate) is not decoded again, and costs what it cost the items (the comparison is as long as the unit and
    /// that is what the items stand for), a reference in bytes, and its unknown content; the first of a stream is decoded in full and kept for the next, at the
    /// price of its entry and its stream.
    pub(super) fn shared<T: Unit + DecodeUnit>(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<Arc<T>>, CodecError> {
        // What the element before this one left unread is its own to count, and not the unit's: the count a unit makes is the unit's alone, whether it is decoded or
        // is a reference to one that was.
        self.flush_pending();
        // A unit that names itself (`def`) is read in full and is no unit that another is compared with: what the part says of it is its name, and a name is given
        // once. What the unit that holds it names is its own, so the name an outer unit set is put aside while this one is read.
        let outer_def = self.pending_def.take();
        let (items, unknown, names) = (self.budget.items, self.unknown, self.defs.mark());
        let made = if self.share.mode == Sharing::Off { Arc::new(T::decode(self, e, sc)?) } else { self.shared_by_stream::<T>(e, sc)? };
        let mine = std::mem::replace(&mut self.pending_def, outer_def);
        let Some(name) = mine else { return Ok(Some(made)) };
        let (spent, lost) = (items.saturating_sub(self.budget.items), self.unknown.saturating_sub(unknown));
        match self.define::<T>(name, e, &made, spent, lost)? {
            Named::Yes => Ok(Some(made)),
            // A name that no `same` can take (a unit that was edited by a program that did not know it, a name that is empty, or a name that another unit has): the unit is
            // what it says and is read, the names that were given inside it are as stale as it is, and the name that is not given is counted.
            Named::Unnamed => {
                self.defs.rollback(names);
                self.saw_unknown();
                Ok(Some(made))
            }
        }
    }

    /// The unit in hand gives itself a name. **The name is not an item**: a unit costs the same whether it names itself or not, so that a part that says a unit once
    /// is charged what the part that says it in full is (the `same` that stands for it is charged the unit, and the element of the `same` is where it stands).
    fn named(&mut self, name: String) {
        self.pending_def = Some(name);
        self.budget.items = self.budget.items.saturating_add(1);
    }

    /// Gives the unit read (`e`, which made `made`) the `name` that a `same` of the part can stand for it by, and what reading it cost the items and counted as lost.
    /// **A name that cannot be given is not damage** (the format's 3.19): a name that is empty, or whose unit no longer matches the fingerprint it was written with
    /// (the unit was edited by a program that kept the `same` elements that stand for it), gives no name; a name that another unit has is given to none.
    fn define<T: Unit>(&mut self, name: String, e: &El, made: &Arc<T>, items: u64, unknown: u64) -> Result<Named, CodecError> {
        if name.is_empty() || self.defs.get(&name).is_some() {
            return Ok(Named::Unnamed);
        }
        // The fingerprint of the unit as it reads, from the tree that was read and the units of the part that it names, and the one it was written with.
        let defs = &self.defs;
        let fp = fingerprint(e, &|n| defs.fingerprint_of(n));
        if e.attr(at::FP).is_some_and(|written| written != fp.text()) {
            return Ok(Named::Unnamed);
        }
        self.budget.charge_bytes(DEF_ENTRY_BYTES.saturating_add(text_bytes(name.len())))?;
        let value = (self.share.mode != Sharing::Count).then(|| Arc::clone(made));
        self.defs.insert(name, T::named(Def { value, items, unknown, fp }));
        Ok(Named::Yes)
    }

    /// A `same` element: the unit of the kind this place holds that an earlier element of the part named. It costs the element, a reference, and the name's bytes,
    /// and what it holds (it holds nothing) is counted as lost.
    pub(super) fn same<T: Unit>(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Option<Arc<T>>, CodecError> {
        let before = self.budget.items;
        let mut of: Option<String> = None;
        self.fields(e, sc, |_, n, v| {
            if n == at::OF {
                of = Some(v.into_owned());
                Ok(true)
            } else {
                Ok(false)
            }
        })?;
        self.children(e, sc, None, |_, _, _, _| Ok(false))?;
        // **A `same` that names no unit is not damage** (3.19): no earlier element of the part named a unit of the kind this place holds by that name (a program that
        // does not know 3.19 moved the unit, deleted the shape that held it, or edited it), and it is not read and is counted.
        // A `same` with no `of` is no `same`: it is damage, as any element without what it must have.
        let Some(of) = of else { return Err(self.bad("a same that names nothing")) };
        let found = Some(of.as_str()).and_then(|name| self.defs.get(name)).and_then(T::of_kind).map(|d| (d.items, d.unknown, d.value.clone()));
        let Some((items, unknown, copy)) = found else {
            self.saw_unknown();
            return Ok(None);
        };
        self.budget.charge_bytes(SHARED_REF_BYTES)?;
        // What a copy of the unit would have cost the items and counted as lost, as a unit that an equal one is the same as is charged (the element of the `same` is
        // part of it: the unit stands where the element stands, so what the element was charged is not charged twice).
        let own = before.saturating_sub(self.budget.items);
        self.budget.charge_items(items.saturating_sub(own))?;
        self.unknown = self.unknown.saturating_add(unknown);
        Ok(Some(copy.unwrap_or_else(|| T::placeholder(&self.share))))
    }

    /// What the decode has made of the things a unit's reading can leave beside the unit: the notes it has, the bytes of blobs it has been charged and the records of
    /// unknown content it has kept for the owner above. A unit that leaves any of them different is not a function of its text alone.
    fn footprint(&self) -> Footprint {
        Footprint { notes: self.notes.len(), blobs: self.budget.blobs_charged(), keyed: self.keyed.mark() }
    }

    /// A unit read as a copy that an equal one read before shares ([`share`](crate::model::share)).
    fn shared_by_stream<T: Unit + DecodeUnit>(&mut self, e: &El, sc: &Scope<Ours>) -> Result<Arc<T>, CodecError> {
        let (key, len, relative) = self.share.key_len(e, sc);
        // A unit that gives a name, or that names one, is read where it stands and is no unit that another is the same as.
        if relative {
            return Ok(Arc::new(T::decode(self, e, sc)?));
        }
        if let Some(hit) = self.share.find::<T>(key, e, sc) {
            let (items, unknown, copy) = (hit.items, hit.unknown, hit.value.clone());
            self.budget.charge_items(items)?;
            self.budget.charge_bytes(SHARED_REF_BYTES)?;
            self.unknown = self.unknown.saturating_add(unknown);
            return Ok(copy.unwrap_or_else(|| T::placeholder(&self.share)));
        }
        let (items, unknown, before) = (self.budget.items, self.unknown, self.footprint());
        let made = Arc::new(T::decode(self, e, sc)?);
        // What a notes, a blob or the records of an owner above make of a unit is not a function of its text alone: such a unit is never shared.
        if self.footprint() == before && self.share.has_room::<T>(key, len) {
            let spent_items = items.saturating_sub(self.budget.items);
            // The entry, its stream, and the room of a chunk of streams the stream has to make: all of it before any of it is made.
            self.budget.charge_bytes(SHARE_ENTRY_BYTES.saturating_add(len).saturating_add(self.share.chunk_slack::<T>(len)))?;
            let value = (self.share.mode == Sharing::Keep).then(|| Arc::clone(&made));
            let unit = Made { items: spent_items, unknown: self.unknown.saturating_sub(unknown), value };
            self.share.enter_walked::<T>(key, len, (e, sc), unit);
        }
        Ok(made)
    }

    fn check_name(&self, name: &str) -> Result<(), CodecError> {
        if name.is_empty() || name.len() > MAX_NAME_BYTES {
            return Err(self.bad("a cell, section or row name that is empty or too long"));
        }
        Ok(())
    }

    /// Reads the `Cell` element `e` into `cells`: at the cap of cells in one place the document is refused. The map the cells go into is built when the place
    /// is done ([`Dec::build_cells`]), from the cells sorted, and what each cell adds to it is charged here: the first cell of a place makes a leaf of eleven
    /// slots, and so does every twelfth after it.
    fn put_cell(&mut self, cells: &mut CellList, e: &El, sc: &Scope<Ours>) -> Result<(), CodecError> {
        let have = cells.0.len();
        if have >= MAX_CELLS_PER_CONTAINER {
            return Err(limit("cells in one place", MAX_CELLS_PER_CONTAINER));
        }
        self.budget.charge_bytes(cells_bytes(have.saturating_add(1)).saturating_sub(cells_bytes(have)))?;
        let (name, cell) = self.cell(e, sc)?;
        self.check_name(&name)?;
        cells.0.push((CellName::new(&name), cell));
        Ok(())
    }

    /// The map of the cells of one place, built from the cells in one go (`BTreeMap::from_iter` sorts them and fills every node, where one insert at a time
    /// in the order of the file leaves leaves half empty), with the order they stand in the file, which the place is written back in.
    /// A name twice in one place refuses the document.
    fn build_cells(&mut self, list: CellList) -> Result<Cells, CodecError> {
        let n = list.0.len();
        self.order.clear();
        self.order.extend(list.0.iter().map(|(name, _)| name.clone()));
        let mut cells: Cells = list.0.into_iter().collect();
        if cells.len() != n {
            return Err(self.bad("two cells of one name in one place"));
        }
        if n > 0 {
            let order = self.shared_order()?;
            cells.set_read_order(Some(order));
        }
        Ok(cells)
    }

    /// The list that holds the order in `self.order`: the one of the table, or a new one, charged to the budget and kept for the places after.
    fn shared_order(&mut self) -> Result<Arc<Vec<CellName>>, CodecError> {
        if let Some(shared) = self.orders.find(&self.order) {
            return Ok(shared);
        }
        let entry = if self.orders.has_room() { ORDER_ENTRY_BYTES } else { 0 };
        self.budget.charge_bytes(order_bytes(self.order.len()).saturating_add(entry))?;
        let order = Arc::new(self.order.clone());
        self.orders.keep(&order);
        Ok(order)
    }

    /// A `Cell` element. What a newer build wrote on it is kept in the native slot of the cell's extra (a cell has no slot of its own, so that it costs
    /// nothing): an extra is made for it when the cell has none.
    fn cell(&mut self, e: &El, sc: &Scope<Ours>) -> Result<(String, Cell), CodecError> {
        let mut name = None;
        let (mut value, mut formula, mut unit, mut error) = (None, FormulaSlot::Absent, None, None);
        self.fields(e, sc, |d, n, v| {
            match n {
                at::N => name = Some(v.into_owned()),
                at::V => value = Some(Value::from_text(&v)),
                at::F => formula = d.formula(&v, false)?,
                at::FL => formula = d.formula(&v, true)?,
                at::U => unit = Some(Self::arc(&v)),
                at::E => error = Some(Self::arc(&v)),
                _ => return Ok(false),
            }
            Ok(true)
        })?;
        let Some(name) = name else { return Err(self.bad("a Cell with no N")) };
        let mut native = self.start_native(sc)?;
        let mut extra: Option<CellExtra> = None;
        let mut rest = Rest::default();
        self.children(e, sc, Some(&mut native.kept), |d, child, local, csc| {
            if local == el::EXTRA {
                extra = Some(d.extra(child, csc)?);
                return Ok(true);
            }
            if local == el::ATTR { d.rest_child(&mut rest, child, csc) } else { Ok(false) }
        })?;
        if native != Kept::default() {
            set_native(&mut extra.get_or_insert_with(CellExtra::default).ext, native);
        }
        Ok((name, Cell { formula, value, unit, error, raw: rest.raw, extra: extra.map(Arc::new) }))
    }

    fn extra(&mut self, e: &El, sc: &Scope<Ours>) -> Result<CellExtra, CodecError> {
        let mut text = None;
        self.fields(e, sc, |_, n, v| {
            if n == at::TEXT {
                text = Some(Self::arc(&v));
                return Ok(true);
            }
            Ok(false)
        })?;
        let mut ext = Ext::default();
        let mut rest = Rest::default();
        self.children(e, sc, None, |d, child, local, csc| match local {
            el::KEPT => d.rest_child(&mut rest, child, csc),
            el::EXT => {
                d.ext_child(child, csc, &mut ext, |d, o, osc, k| d.odf_kept(o, osc, k))?;
                Ok(true)
            }
            _ => Ok(false),
        })?;
        Ok(CellExtra { text, passthrough: rest.kept, ext })
    }

    /// A formula's text as a slot: the two markers, unless `literal`, else a parse that may use at most what the budget has left. A formula the budget
    /// cannot afford refuses the document: the codec gives the model back exactly or not at all.
    fn formula(&mut self, text: &str, literal: bool) -> Result<FormulaSlot, CodecError> {
        if !literal {
            if text == INHERIT_MARKER {
                return Ok(FormulaSlot::Inherit);
            }
            if text == NO_FORMULA_MARKER {
                return Ok(FormulaSlot::NoFormula);
            }
        }
        let afford = self.budget.room() / FORMULA_NODE_BYTES;
        let max_nodes = usize::try_from(afford).unwrap_or(usize::MAX);
        let formula = diacraft_formula::parse_with_budget(text, max_nodes);
        // A parse that ran out of nodes because the budget was small is the budget's refusal; one that ran out at the formula crate's own cap is the
        // formula's.
        if afford < FORMULA_MAX_NODES && matches!(&formula.ast, Err(e) if e.kind == diacraft_formula::ParseErrorKind::TooManyNodes) {
            return Err(self.budget.bytes_refusal());
        }
        let used = u64::try_from(formula.node_count()).unwrap_or(u64::MAX);
        // The nodes, and the strings the tree holds (its literals and names, copies of parts of the text the source holds besides), as text.
        self.budget.charge_bytes(used.saturating_mul(FORMULA_NODE_BYTES).saturating_add(text_bytes(tree_text_bytes(&formula))))?;
        Ok(FormulaSlot::Local(Arc::new(formula)))
    }

    /// What a record that has no slot of its own and no child of its own keeps that no field of it reads: its unknown attributes (from the last `fields`) and
    /// unknown child elements, as one kept element named by the record's `kind` and `key`, for the nearest owner to take into its native slot. A record
    /// with nothing unknown keeps nothing. `sc` is the scope inside the record.
    pub(in crate::model) fn record_unknowns(&mut self, e: &El, sc: &Scope<Ours>, kind: &str, key: &str) -> Result<(), CodecError> {
        let attrs = self.native_attrs(sc)?;
        let mut nodes = Passthrough::new();
        self.children(e, sc, Some(&mut nodes), |_, _, _, _| Ok(false))?;
        self.finish_record(attrs, nodes, kind, key);
        Ok(())
    }
}

/// The shape data sets the `Custom_Property_Sets` element of a `shape-data-sets` holds. An element of another name is no sets at all (nothing is taken from it), and one that passes a cap is refused
/// as any part past a cap is.
fn shape_data_sets_of(raw: &RawElement) -> Result<diacraft_doc::ShapeDataSets, CodecError> {
    use diacraft_doc::ShapeDataSetsError as E;
    match diacraft_doc::ShapeDataSets::from_element(raw) {
        Ok(sets) => Ok(sets),
        Err(E::NotShapeDataSets) => Ok(diacraft_doc::ShapeDataSets::default()),
        Err(E::TooManySets) => Err(limit("shape data sets", diacraft_doc::MAX_SHAPE_DATA_SETS)),
        Err(E::TooManyFields) => Err(limit("fields of a shape data set", diacraft_doc::MAX_SET_FIELDS)),
        Err(E::TooManyCells) => Err(limit("cells of a field of a shape data set", diacraft_doc::MAX_FIELD_CELLS)),
        Err(E::TooManyLogItems) => Err(limit("entries of the shape data sets' change log", diacraft_doc::MAX_LOG_ITEMS)),
        Err(E::TooMuchText) => Err(limit("bytes of shape data set text", diacraft_doc::MAX_SHAPE_DATA_SET_BYTES)),
    }
}

/// Puts `native` in the slot when it holds anything.
pub(in crate::model) fn set_native<T: Default + Clone + PartialEq>(slot: &mut Ext<T>, native: Kept) {
    if native != Kept::default() {
        slot.make_mut().native = native;
    }
}

/// The limits a part is read at as a stream of the children of its root: **a child's own tree** is at most [`OPEN_ELEMENT_ITEMS`] items and as deep as the container
/// reads, and the whole part at most [`FORMAT_PART_ITEMS`] (the format's limit of a part, 6.1; the budget's items bound the drawing). The part's bytes are held beside the child that is made
/// of them, as they are beside a whole tree.
pub(in crate::model) fn stream_limits() -> PullLimits {
    let max_nodes = usize::try_from(OPEN_ELEMENT_ITEMS).unwrap_or(usize::MAX);
    let max_document_nodes = usize::try_from(FORMAT_PART_ITEMS).unwrap_or(usize::MAX);
    PullLimits { xml: XmlLimits { max_depth: XML_DEPTH_CEILING, max_nodes, ..XmlLimits::default() }, max_document_nodes }
}

/// The next child of a part read as a stream, whole, and its tree's room held back. The child before it is let go, and its room given back ([`Budget::release_tree`]);
/// the child may have what the pool of one tree holds and what the model's room holds beside it ([`Budget::child_items`]), which is told to the stream before the child is read
/// and so before its tree is made; and the items of the tree that was made beyond the tree pool are held back from the model's pool for as long as the child is held
/// ([`Budget::reserve_child`]), so that the model and the tree together never pass the pools.
fn stream_child<'k>(dec: &mut Dec<'_>, pull: &mut Pull<'_>, held: &mut u64, part: &str) -> Result<Option<Cow<'k, El>>, CodecError> {
    dec.budget.release_tree(std::mem::take(held));
    pull.set_child_items(usize::try_from(dec.budget.child_items()).unwrap_or(usize::MAX));
    let child = pull.next_child().map_err(|e| child_error(dec.budget, part, &e))?;
    if child.is_some() {
        *held = dec.budget.reserve_child(u64::try_from(pull.last_child_items()).unwrap_or(u64::MAX))?;
    }
    Ok(child.map(Cow::Owned))
}

/// What an XML error of a child of a part read as a stream is: past the child's own limit it is that, in the words of a child; past what the pool's room allowed it (the limit
/// the stream was given was less than a child may have) it is the pool's; else it is as [`xml_error`] says.
fn child_error(budget: &Budget, part: &str, e: &XmlError) -> CodecError {
    if let XmlError::TooManyNodes { limit } = e
        && let Ok(limit) = u64::try_from(*limit)
    {
        if limit < budget.child_items {
            return budget.bytes_refusal();
        }
        if limit == budget.child_items {
            return CodecError::Limit { what: "XML items in one element of a part", max: limit };
        }
    }
    xml_error(part, e)
}

/// What an XML error of a part read as a stream is, as the codec says it: a limit in words (its figure is the XML reader's), and a part that is not well-formed as
/// damage. A caller that wants the XML reader's own class words reads the part itself ([`PartSource::page`](crate::model::PartSource::page)).
pub(in crate::model) fn xml_error(part: &str, e: &XmlError) -> CodecError {
    match e {
        XmlError::TooManyNodes { limit } => {
            let (what, max) = if u64::try_from(*limit).is_ok_and(|l| l == OPEN_ELEMENT_ITEMS) {
                ("XML items in one element of a part", OPEN_ELEMENT_ITEMS)
            } else {
                ("XML items in one part", u64::try_from(*limit).unwrap_or(u64::MAX))
            };
            CodecError::Limit { what, max }
        }
        XmlError::TooDeep { limit } => {
            CodecError::Limit { what: "levels of nested elements in one part", max: u64::try_from(*limit).unwrap_or(u64::MAX) }
        }
        XmlError::AttributeTooLarge { limit } => {
            CodecError::Limit { what: "bytes in one XML attribute", max: u64::try_from(*limit).unwrap_or(u64::MAX) }
        }
        XmlError::EntityRefused { .. } => CodecError::malformed(part, "XML that holds a DTD or an entity, which is refused"),
        XmlError::Malformed { .. } => CodecError::malformed(part, "XML that is not well-formed"),
    }
}

/// The text of a part's bytes, for a stream: refused past what a part may be ([`OPEN_PART_BYTES`], and the copy that UTF-16 makes of its text beside the bytes, held
/// with them: twice that).
fn stream_text<'b>(bytes: &'b [u8], part: &str) -> Result<XmlText<'b>, CodecError> {
    let held = u64::try_from(bytes.len()).unwrap_or(u64::MAX).saturating_add(parse_size(bytes).copy_bytes);
    if held > OPEN_PART_BYTES.saturating_mul(2) || u64::try_from(bytes.len()).unwrap_or(u64::MAX) > OPEN_PART_BYTES {
        return Err(CodecError::Limit { what: "bytes in one part", max: OPEN_PART_BYTES });
    }
    XmlText::new(bytes).map_err(|e| xml_error(part, &e))
}

/// The root's start tag of a part and the stream of its children ([`stream_limits`]).
fn stream_pull<'t>(text: &'t XmlText<'_>, part: &str) -> Result<(Pull<'t>, El), CodecError> {
    text.pull(&stream_limits(), ParseOptions::default()).map_err(|e| xml_error(part, &e))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/decode/dec/tests.rs"]
mod tests;
