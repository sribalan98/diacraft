//! Reading a `.diacraft` package into the model (the public spec's sections 2, 3.16 and 6).
//!
//! **Every byte is hostile, and one budget covers the open** (6.2): each size is checked before what it bounds is read, inflated, fetched
//! or decoded, and the model is built under the codec's [`Budget`], whose pools are sized from [`Limits::max_memory`] ([`pools`]).
//! **A part at a time** ([`PartSource`]): each part is inflated, decoded and let go before the next is asked for, and a page or a master
//! part is read as a stream of the children of its root, so a page of any number of shapes is read (6.4). A file is refused in words
//! when it is damaged (2.10) or passes a limit, and memory that runs out is the container's `out_of_memory`, never an abort. **Damage
//! confined to blobs does not refuse the file**: a lost blob is a picture that could not be loaded, with one note in words that counts
//! them and names none. Nothing of a blob is ever parsed or opened: its bytes are inflated once, to their own size, and held as bytes.

mod blobs;
mod lazy;
mod package;
mod parts;
mod plan;

pub use lazy::{CACHED_BYTES, CACHED_MASTERS, CacheUse, LazyPackage, Visit};

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Arc;

use diacraft_container::ContainerError;
use diacraft_container::Work;
use diacraft_container::xml::El;
use diacraft_container::zip::Archive;
use diacraft_doc::{Document, Format, Part, PartRole, RawAttrs, SharedVec};
use diacraft_sheetxml::model::{Budget, CodecError, DecodeNote, PartLists, decode_from, part_lists};

use crate::decoded::{BlobRecord, Decoded, EntryRecord, ExtraRecord, PartRecord, items_of};
use crate::error::NativeError;
use crate::kind::{Kind, Sniffed, sniff_bytes};
use crate::limits::{Limits, Pools, pools};
use crate::manifest::{self, Manifest};
use crate::names::{DOCUMENT, MANIFEST, MIMETYPE, NativeJudge};
use crate::state::{self, State, highest_ids};

use blobs::Blobs;
use package::Package;
use parts::Parts;
use plan::Plan;

/// What an `Arc<[u8]>` takes besides its bytes: its two counts, and a margin for the allocator's rounding.
const ARC_HEADER_BYTES: usize = 64;

/// What a derived connection record costs the model: the record, and the two names it holds.
const DERIVED_CONNECT_BYTES: u64 = std::mem::size_of::<diacraft_doc::Connect>() as u64 + 2 * 48;

/// What a read lost or did not understand, for the note a person is shown. Each is a count, and **none names anything from the file** (2.10, 5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadNote {
    /// Pictures whose bytes are lost: the shapes show none.
    PictureLost {
        /// How many (one for each blob).
        count: u64,
    },
    /// Themes whose bytes are lost: each is left out.
    ThemeLost {
        /// How many.
        count: u64,
    },
    /// Parts of the drawing held as bytes whose bytes are lost: each is left out.
    PartLost {
        /// How many.
        count: u64,
    },
    /// Elements and attributes of a newer version that the model had no place to keep: not read, and not written again.
    Unknown {
        /// How many.
        count: u64,
    },
    /// Entries of the package that no record names and that were left out, since the file's minor version is not a newer one.
    UnusedBlob {
        /// How many.
        count: u64,
    },
}

/// What a read made besides the model: the kind and version of the file, its state, what a write can copy from, what was lost, and what the read cost.
#[derive(Clone, Debug)]
pub struct Opened {
    /// The kind the file's `mimetype` and manifest agree on.
    pub kind: Kind,
    /// The version the manifest states, `major.minor`: the major is 1, and the minor may be higher than [`NEWEST_FORMAT`](crate::NEWEST_FORMAT)'s.
    pub format: (u32, u32),
    /// The ledger and the content stamp (2.7), with every mark raised to the highest shape `id` of its page.
    pub state: State,
    /// What a write copies from: give it back to [`write`](crate::write) with the bytes it was made from.
    pub decoded: Decoded,
    /// What was lost or left out, each counted once and naming nothing.
    pub notes: Vec<ReadNote>,
    /// How many parts of a role this version does not know are kept as bytes in the model (5.2).
    pub kept_parts: usize,
    /// What the read cost, in the container's units.
    pub work: Work,
    /// How many blobs threads inflated before the decode asked for them: none at one thread. Nothing else of the read depends on it.
    pub blobs_ahead: usize,
    /// What the read left of the pool of the model: bytes that the drawing may still grow by before an open refuses it.
    pub room: u64,
}

/// What the document part says of a blob and where its entry is: `None` for an entry that is missing, or is no blob of the manifest's.
#[derive(Clone, Copy)]
struct Record {
    entry: Option<usize>,
    size: u64,
}

impl fmt::Display for ReadNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (count, one, many) = match self {
            ReadNote::PictureLost { count } => (*count, "picture could not be loaded", "pictures could not be loaded"),
            ReadNote::ThemeLost { count } => {
                (*count, "theme was left out because its bytes are lost", "themes were left out because their bytes are lost")
            }
            ReadNote::PartLost { count } => {
                (*count, "part of the file was left out because its bytes are lost", "parts of the file were left out because their bytes are lost")
            }
            ReadNote::Unknown { count } => (
                *count,
                "item that a newer DiaCraft added was not read and is not kept",
                "items that a newer DiaCraft added were not read and are not kept",
            ),
            ReadNote::UnusedBlob { count } => {
                (*count, "entry that nothing in the file uses was left out", "entries that nothing in the file uses were left out")
            }
        };
        if count == 1 { write!(f, "1 {one}") } else { write!(f, "{count} {many}") }
    }
}

/// Whether the allocation of an `Arc<[u8]>` of `len` bytes can be had, **asked of the allocator before the allocation that cannot say no is made**. Stable Rust has no way to make
/// such an `Arc` that can fail (`Arc::try_new_zeroed_slice` is not stable, and its result becomes bytes only through `unsafe`, which this workspace forbids), and an `Arc` made from a
/// `Vec` copies it, which holds the bytes twice. So a `Vec` of the size is reserved with `try_reserve_exact`, which answers `Err` where the address space or the memory is short,
/// and is let go at once; the `Arc` is made right after it, of the same size. Another thread could take the room between the two (the allocation then aborts, as it always did): a
/// window of a few instructions, where the whole read was exposed before.
fn room_for(len: usize) -> Result<(), ContainerError> {
    let out_of_memory = || ContainerError::OutOfMemory { what: "a part of the package".to_owned() };
    let wanted = len.checked_add(ARC_HEADER_BYTES).ok_or_else(out_of_memory)?;
    let mut probe: Vec<u8> = Vec::new();
    probe.try_reserve_exact(wanted).map_err(|_| out_of_memory())?;
    // The block is made and not used: `black_box` keeps the compiler from taking the pair of allocation and release out, as it may for an unused one, which would answer
    // `Ok` for room that was never asked for.
    std::hint::black_box(&probe);
    Ok(())
}

/// The entry record of `index` in the archive: its name, checksum and size as the archive states them (and the read verified).
fn entry_record(archive: &Archive<'_>, index: usize) -> Option<EntryRecord> {
    archive.entries().get(index).map(|e| EntryRecord { name: e.name.clone(), crc: e.crc, size: e.size })
}

/// Reads a `.diacraft` package from `bytes` within `limits`: the model, and what the read learned of the file (the kind and version, the state, what was lost, and what a
/// write copies from). A file that is no `.diacraft` file is [`NativeError::NotNative`]; a major version this build does not know is refused in words that name it;
/// damage and the limits are refused in words (see the module's documentation).
pub fn read(bytes: &[u8], limits: &Limits) -> Result<(Document, Opened), NativeError> {
    let (mut package, sniffed_kind, pools, mut budget) = open_package(bytes, limits)?;
    let manifest = read_manifest(&mut package, sniffed_kind, &mut budget, limits)?;
    let mut plan = Plan::of(&manifest, &package, &mut budget)?;
    // The document part is charged by the decode, element by element, as every part is: only the manifest and the state are no part of the model.
    let document_tree = package.tree_of(DOCUMENT, true)?;
    let lists = part_lists(&document_tree)?;
    plan.check_lists(&lists)?;
    let records = plan.records(&lists, &package, &pools)?;
    let package = RefCell::new(package);
    let (mut doc, blobs, parts, notes) = decode_document(&package, records, document_tree, &mut budget, limits)?;
    let (kept, kept_parts, lost_extras) = keep_extras(&mut doc, &plan, &blobs, &package, &mut budget)?;
    doc.check_limits().map_err(|e| NativeError::Codec(CodecError::from(e)))?;
    add_derived_glue(&mut doc, &mut budget)?;
    let mut package = package.borrow_mut();
    let state = read_state(&doc, &plan, &mut package, &mut budget)?;
    let remembered = remembered(&doc, &lists, &plan, &package, &blobs, &parts, kept)?;
    let opened = Opened {
        kind: manifest.kind,
        format: manifest.format,
        state,
        decoded: remembered,
        notes: read_notes(&notes, plan.unused_blobs, lost_extras),
        kept_parts,
        work: package.work,
        blobs_ahead: blobs.ahead,
        room: budget.headroom(),
    };
    Ok((doc, opened))
}

/// The file's length, its kind from the `mimetype`, the archive read under the container's limits, the package and the pools and budget of the open.
fn open_package<'a>(bytes: &'a [u8], limits: &Limits) -> Result<(Package<'a>, Kind, Pools, Budget), NativeError> {
    let file_len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if file_len > limits.max_file_bytes {
        return Err(NativeError::TooLarge("the file is larger than a DiaCraft file may be"));
    }
    let sniffed_kind = match sniff_bytes(bytes) {
        Sniffed::Kind(kind) => kind,
        Sniffed::UnknownKind => return Err(NativeError::damaged("kind_unknown")),
        Sniffed::No => return Err(NativeError::NotNative),
    };
    let pools = pools(limits, bytes)?;
    let mut work = Work::default();
    let mut judge = NativeJudge::new(&limits.container, pools.part_bytes);
    let archive = Archive::read_with(bytes, &limits.container, &mut judge, &mut work)?;
    let index: HashMap<String, usize> = archive.entries().iter().enumerate().map(|(i, e)| (e.name.clone(), i)).collect();
    let xml = manifest::xml_limits(&limits.container, pools.tree_items);
    let package = Package {
        archive,
        work,
        xml,
        part_cap: pools.part_bytes,
        parsed_items: 0,
        items_cap: pools.items,
        index,
        failure: None,
        document_stamp: None,
    };
    let budget = pools.budget(&limits.container);
    Ok((package, sniffed_kind, pools, budget))
}

/// The model decoded from the document part and the parts it names, with the blobs inflated ahead on threads when the limits give them, and the notes of the decode.
fn decode_document<'c, 'a>(
    package: &'c RefCell<Package<'a>>,
    records: HashMap<u32, Record>,
    document_tree: El,
    budget: &mut Budget,
    limits: &Limits,
) -> Result<(Document, Blobs<'c, 'a>, Parts<'c, 'a>, Vec<DecodeNote>), NativeError> {
    let mut blobs = Blobs::new(package, Arc::new(records));
    let threads = if cfg!(target_arch = "wasm32") { 1 } else { diacraft_container::spare::threads_beside(limits.threads, limits.max_memory) };
    if threads > 1 {
        blobs.ahead = blobs.prefetch(threads);
    }
    let mut parts = Parts { package, pages: Vec::new(), masters: Vec::new(), held: Vec::new() };
    let mut notes: Vec<DecodeNote> = Vec::new();
    let decoded = decode_from(&document_tree, &mut parts, &blobs, budget, &mut notes);
    drop(document_tree);
    // A part or a blob the sources could not give is the reason the codec gives for refusing: it is the refusal.
    let failure = package.borrow_mut().failure.take();
    let doc = match (decoded, failure) {
        (_, Some(failure)) => return Err(failure),
        (Err(e), None) => return Err(e.into()),
        (Ok(doc), None) => doc,
    };
    Ok((doc, blobs, parts, notes))
}

/// The lost blobs let go, and the parts of unknown roles kept in the model, each with its manifest row: returns those remembered for a write and the counts of them.
fn keep_extras(
    doc: &mut Document,
    plan: &Plan<'_>,
    blobs: &Blobs<'_, '_>,
    package: &RefCell<Package<'_>>,
    budget: &mut Budget,
) -> Result<(Vec<ExtraRecord>, usize, u64), NativeError> {
    // **A blob that is lost, of any kind, is let go here.** A blob whose size or stamp is not its record's is dropped by the codec, which notes it by its number when it is a picture
    // and by its name when it is a theme or a part (`PictureLost`, `ThemeLost`, `PartLost`), so the notes cannot tell which of the blobs fetched is the lost one. The bytes tell: every
    // place in the codec that keeps a blob keeps the allocation the source gave it, so a blob the model holds is held by the model and the source both, and one that only the source
    // holds is one the codec threw away. It is freed before the parts of unknown roles are read, and a later save has nothing of it to copy (`Decoded.blobs`, below).
    blobs.loaded.borrow_mut().retain(|_, bytes| Arc::strong_count(bytes) > 1);
    let mut package = package.borrow_mut();
    let (extras, lost_extras) = plan.read_extras(&mut package, budget)?;
    let kept_parts = extras.len();
    let mut kept: Vec<ExtraRecord> = Vec::with_capacity(extras.len());
    for extra in extras {
        // The role word and the other attributes of the row stay with the part, so that a save writes the row as it was (5.2).
        let row = std::iter::once(("role", extra.row.role.as_str())).chain(extra.row.extra.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        let part = Part {
            format: Format::Native,
            name: Arc::from(extra.row.path.as_str()),
            media_type: Arc::from(extra.row.media_type.as_deref().unwrap_or("")),
            role: PartRole::Other,
            manifest: RawAttrs::from_pairs(row),
            rels: Arc::new(Vec::new()),
            bytes: Arc::clone(&extra.bytes),
        };
        doc.parts.push(Arc::new(part));
        kept.push(ExtraRecord { entry: extra.entry, bytes: extra.bytes });
    }
    Ok((kept, kept_parts, lost_extras))
}

/// **The connections the glue formulas make**: a save left the derived records out and kept the formulas, so the
/// open works them out again, as a VSDX open does. Charged before they are kept, and before the pages are remembered, so that an unedited page is the part it was read from.
fn add_derived_glue(doc: &mut Document, budget: &mut Budget) -> Result<(), NativeError> {
    let derived = diacraft_doc::formula_glue::derived_by_page(doc);
    for (_, records) in &derived {
        let n = u64::try_from(records.len()).unwrap_or(u64::MAX);
        budget.charge_items(n)?;
        budget.charge_bytes(n.saturating_mul(DERIVED_CONNECT_BYTES))?;
    }
    diacraft_doc::formula_glue::put_derived(doc, derived);
    Ok(())
}

/// The ledger and content stamp of the drawing: from its state part when it has one, charged for its items, or an empty state raised to the highest shape `id` of each page.
fn read_state(doc: &Document, plan: &Plan<'_>, package: &mut Package<'_>, budget: &mut Budget) -> Result<State, NativeError> {
    let highest = highest_ids(doc);
    let page_ids: HashSet<u32> = doc.pages.iter().map(|p| p.id).collect();
    match plan.state {
        Some(index) => {
            let name = package.archive.entries().get(index).map(|e| e.name.clone()).ok_or_else(|| NativeError::damaged("state_malformed"))?;
            let tree = package.tree(&name)?;
            budget.charge_items(items_of(&tree))?;
            state::parse(&tree, &page_ids, &highest)
        }
        // No state part is an empty state: and a mark is never below the highest shape `id` of its page.
        None => Ok(State { ledger: state::Ledger(highest.iter().filter(|(_, m)| **m > 0).map(|(p, m)| (*p, *m)).collect()), content_stamp: None }),
    }
}

/// What a write copies from: the document, preview and extra parts' entries, the pages and masters and the blobs the model holds.
fn remembered(
    doc: &Document,
    lists: &PartLists,
    plan: &Plan<'_>,
    package: &Package<'_>,
    blobs: &Blobs<'_, '_>,
    parts: &Parts<'_, '_>,
    kept: Vec<ExtraRecord>,
) -> Result<Decoded, NativeError> {
    let mut remembered = Decoded {
        document: entry_record(&package.archive, plan.document),
        document_stamp: package.document_stamp,
        preview: plan.preview.and_then(|i| entry_record(&package.archive, i)),
        extras: kept,
        ..Decoded::default()
    };
    remember_parts(&mut remembered.pages, &doc.pages, &lists.pages, &parts.pages, package)?;
    remember_parts(&mut remembered.masters, &doc.masters, &lists.masters, &parts.masters, package)?;
    // The blobs the model holds, as they were read: a lost blob is not among them (it was let go above).
    for rec in &lists.blobs {
        let held = blobs.loaded.borrow().get(&rec.id.0).cloned();
        let entry = blobs.records.get(&rec.id.0).and_then(|r| r.entry).and_then(|i| entry_record(&package.archive, i));
        if let (Some(bytes), Some(entry)) = (held, entry) {
            remembered.blobs.insert(rec.id.0, BlobRecord { entry, bytes });
        }
    }
    Ok(remembered)
}

/// Remember the parts of `objects` and the entries and blobs the document part lists, in order.
fn remember_parts<T>(
    out: &mut Vec<PartRecord<T>>,
    objects: &SharedVec<Arc<T>>,
    listed: &[(u32, String)],
    named: &[Option<Vec<u32>>],
    package: &Package<'_>,
) -> Result<(), NativeError> {
    for (k, (object, (id, name))) in objects.iter().zip(listed).enumerate() {
        let entry = package.index.get(name).and_then(|i| entry_record(&package.archive, *i)).ok_or_else(|| NativeError::damaged("part_missing"))?;
        out.push(PartRecord { id: *id, entry, object: Arc::clone(object), blobs: named.get(k).cloned().flatten() });
    }
    Ok(())
}

/// The manifest: found, inflated, parsed and charged to the budget; its kind is the `mimetype`'s; and the `mimetype` entry is the first, stored, with no extra field.
fn read_manifest(package: &mut Package<'_>, kind: Kind, budget: &mut Budget, limits: &Limits) -> Result<Manifest, NativeError> {
    // The media type: the first entry, stored and with no extra field, and what it holds is the kind's own media type (2.3).
    let first = package.index.get(MIMETYPE).copied().ok_or_else(|| NativeError::damaged("mimetype_bad"))?;
    let plain = package.archive.entries().get(first).is_some_and(|e| e.local_offset == 0 && e.is_plain_stored());
    if !plain {
        return Err(NativeError::damaged("mimetype_bad"));
    }
    let media = package.archive.inflate(first, &mut package.work)?;
    if media != kind.media_type().as_bytes() {
        return Err(NativeError::damaged("mimetype_bad"));
    }
    if !package.index.contains_key(MANIFEST) {
        return Err(NativeError::damaged("manifest_missing"));
    }
    let tree = package.tree(MANIFEST)?;
    budget.charge_items(items_of(&tree))?;
    let manifest = manifest::parse(&tree, limits.container.max_parts, budget)?;
    if manifest.kind != kind {
        return Err(NativeError::damaged("kind_mismatch"));
    }
    Ok(manifest)
}

/// The notes of a read: what the codec counted, each kind once and in a fixed order, and the entries left out. A part lost is a part of the codec's and a blob of a newer minor
/// that failed its checksum.
fn read_notes(notes: &[DecodeNote], unused: u64, lost_extras: u64) -> Vec<ReadNote> {
    let (mut pictures, mut themes, mut parts, mut unknown) = (HashSet::new(), 0u64, lost_extras, 0u64);
    for note in notes {
        match note {
            DecodeNote::PictureLost { blob } => {
                pictures.insert(blob.0);
            }
            DecodeNote::ThemeLost { .. } => themes = themes.saturating_add(1),
            DecodeNote::PartLost { .. } => parts = parts.saturating_add(1),
            DecodeNote::Unknown { count } => unknown = unknown.saturating_add(*count),
        }
    }
    let mut out = Vec::new();
    let lost = u64::try_from(pictures.len()).unwrap_or(u64::MAX);
    if lost > 0 {
        out.push(ReadNote::PictureLost { count: lost });
    }
    if themes > 0 {
        out.push(ReadNote::ThemeLost { count: themes });
    }
    if parts > 0 {
        out.push(ReadNote::PartLost { count: parts });
    }
    if unknown > 0 {
        out.push(ReadNote::Unknown { count: unknown });
    }
    if unused > 0 {
        out.push(ReadNote::UnusedBlob { count: unused });
    }
    out
}
