//! The store of built-in masters: the one seam through which the engine gets a built-in master it puts in a drawing (`docs/architecture.md`, "The
//! store"; `docs/commands/stencils.md`, "Stencils that come with DiaCraft").
//!
//! [`super::ensure_master`] reads it, and so does every caller of a built master (a drop, a connector, Change Shape, AutoConnect, the pattern masters
//! of `shape.format`, the drop preview, the masters a template or a feature adds) and `super::drops_as_group`. The [`Provider`] is the one
//! [`with_provider`] runs with, else the process's own ([`current`]): the tables, the files of the first of [`candidates`] that exists, or the
//! browser's ([`Provider::Fetched`]). The basic set ([`BASIC_SET`]) and the hidden line ends stay built in as tables. A file is held to the index's
//! size and SHA-256 before a byte is parsed, then read as a file from anywhere, only the parts the index names, each with the identity it should have
//! and naming no master the index does not list; a failure is words ([`Unavailable`]), never a panic, and is not kept, so the next ask tries again.

pub mod bundled_rows;
#[cfg(feature = "stencil-tables")]
pub mod files;

pub(super) mod bring;
pub(super) mod cloud_import;
pub(crate) mod document_stencil;
pub(crate) mod editable;
pub(super) mod files_part;
pub(super) mod icon;
pub(super) mod instance;
pub(crate) mod link_frame;
pub(super) mod loaded;
pub(crate) mod master_add;
pub(super) mod opened;
#[cfg(feature = "stencil-tables")]
pub(super) mod own_frames;
pub(super) mod provider;
pub(super) mod slots;
pub(super) mod unavailable;

pub use files_part::Files;
pub use provider::{DIR_VARIABLE, Provider, candidates};
pub use unavailable::Unavailable;

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use diacraft_doc::{DocError, Master};
use diacraft_native::{LazyPackage, NativeError};
use diacraft_sheetxml::model::held_bytes_of;
use sha2::{Digest as _, Sha256};

use super::{MAX_OPEN_ITEMS, MAX_OPEN_XML_BYTES, MasterSpec, Units, build_master_in, catalogue, index, master_shape};
use crate::memory::Hold;
use loaded::Loaded;
use slots::Slots;

/// The stencils that stay built in, as tables: Basic Shapes and Basic Flowchart Shapes. The hidden line ends
/// the program draws with are in no stencil, and stay built in too.
pub const BASIC_SET: [&str; 2] = [super::STENCIL_ID, super::FLOWCHART_ID];

/// The largest stencil file read: the largest of today's catalogue is under 1 MiB.
const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;

thread_local! {
    /// The provider this thread chose while [`with_provider`] runs.
    static CHOSEN: RefCell<Option<Provider>> = const { RefCell::new(None) };
}

/// The master the index holds in a stencil's file and what has to be done to have it.
enum Held<'a> {
    /// It is built in: from the tables of this build.
    Built,
    /// It is read from the files.
    Read(&'a Files, &'static InFile),
    /// It is read from the files the page fetched.
    Fetch(&'a Fetched, &'static InFile),
    /// This provider cannot have it.
    Not(&'static InFile),
}

/// Why a built-in master could not be had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// There is no folder of stencil files.
    NoFolder(PathBuf),
    /// The folder holds no file of the stencil.
    NoFile(PathBuf),
    /// The file is not the one this build was made with: another size, another SHA-256, or a content that is not what the index says.
    WrongFile,
    /// The memory for it could not be had.
    Memory,
    /// The reader refused the file, in its words.
    Unreadable(String),
    /// This build has no way to have the master.
    NoLoader,
    /// The stencil's file has not come yet: the page is fetching it. Not a failure, and the words say so.
    NotLoaded,
    /// The server answered a status other than 200 (the browser).
    Server(u16),
    /// There is no network, or the fetch was refused (the browser).
    Network,
    /// The file the page got is not the one this build was made with: another size or another SHA-256 (the browser).
    OtherVersion,
}

/// Why [`super::ensure_master`] could not put a built-in master in a drawing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MasterError {
    /// The drawing could not take it.
    #[error(transparent)]
    Doc(#[from] DocError),
    /// The master could not be had.
    #[error(transparent)]
    Unavailable(#[from] Unavailable),
}

/// A master the index holds in a stencil's file: the record of that stencil and its own.
struct InFile {
    stencil: &'static index::Stencil,
    master: &'static index::Master,
}

// ---- the files a page fetches -----------------------------------------------------------------------------------------------------------------------------------------------

/// The stencil files a page fetched and handed over, and which it has been asked for: what [`Provider::Fetched`] has. One slot for each stencil of the index outside the basic set.
///
/// **A command never waits here.** A master of a stencil that is not ready answers [`Why::NotLoaded`] at once and changes nothing; the stencil is noted as wanted, and the page asks
/// [`take_wanted`] for what to fetch, fetches it, and hands it over with [`supply`] or [`fail`]. A stencil that failed is not fetched again by itself: [`retry`] (Try Again), or the next
/// command that needs it, asks once more.
#[derive(Debug, Default)]
pub struct Fetched {
    inner: Mutex<Slots>,
}

/// Where one stencil's file stands.
#[derive(Debug)]
enum Slot {
    /// A command or a tile needs it, and the page has not been told to get it yet.
    Wanted,
    /// The page has been told, and is getting it.
    Fetching,
    /// Here, and opened: a stencil file whose masters are read when they are asked for.
    Ready(Arc<Loaded>),
    /// Here, kept as bytes: a bundled stencil, which `stencil.open` reads whole.
    Bytes(Arc<Kept>),
    /// It could not be had, in words.
    Failed(Unavailable),
}

/// A bundled stencil's bytes, and what they take of the memory budget while they are kept.
#[derive(Debug)]
struct Kept {
    bytes: Vec<u8>,
    _hold: Hold,
}

/// Where a stencil's file stands, as the window reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadState {
    /// Its masters can be had now: the provider reads no file (the tables, a folder), or the file is here.
    Ready,
    /// Nobody has asked for it yet (the page has not been told to fetch it).
    Idle,
    /// Asked for, and on its way.
    Loading,
    /// It could not be had; the words are what a person reads.
    Failed(Unavailable),
}

/// A stencil file the page is to fetch: what the index says of it. The page fetches `stencils/<name>` beside the app, and holds it to `bytes` and `sha256` as it reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    /// The stencil's id.
    pub id: &'static str,
    /// Its title, for the words the page says about it.
    pub title: &'static str,
    /// The file's name, `<id>.<16 hex digits>.diacraft-stencil`.
    pub name: &'static str,
    /// The file's size: no more is read.
    pub bytes: u64,
    /// The file's SHA-256, in lower-case hexadecimal.
    pub sha256: &'static str,
}

impl Fetched {
    fn slots(&self) -> MutexGuard<'_, Slots> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The opened stencil of `record`, or [`Why::NotLoaded`] and the stencil wanted (a stencil that failed before is asked for once more: the next command that needs it tries again).
    fn loaded(&self, record: &'static index::Stencil) -> Result<Arc<Loaded>, Unavailable> {
        let mut slots = self.slots();
        if let Some(Slot::Ready(loaded)) = slots.slots.get(record.id.as_str()) {
            return Ok(Arc::clone(loaded));
        }
        slots.want(&record.id);
        Err(unavailable(record, Why::NotLoaded))
    }

    /// The master `spec` is on a page of `units`, from the file of the stencil of `record`.
    fn part(&self, record: &'static index::Stencil, spec: &MasterSpec, units: Units) -> Result<Arc<Master>, Unavailable> {
        self.loaded(record)?.part(record, spec, units).map_err(|why| unavailable(record, why))
    }

    /// The bytes of the bundled stencil of `record`, or [`Why::NotLoaded`] and the stencil wanted.
    fn bundled(&self, record: &'static index::Stencil) -> Result<Arc<Kept>, Unavailable> {
        let mut slots = self.slots();
        if let Some(Slot::Bytes(kept)) = slots.slots.get(record.id.as_str()) {
            return Ok(Arc::clone(kept));
        }
        slots.want(&record.id);
        Err(unavailable(record, Why::NotLoaded))
    }

    /// Where the stencil `id` stands.
    fn state(&self, id: &str) -> LoadState {
        match self.slots().slots.get(id) {
            None => LoadState::Idle,
            Some(Slot::Wanted | Slot::Fetching) => LoadState::Loading,
            Some(Slot::Ready(_) | Slot::Bytes(_)) => LoadState::Ready,
            Some(Slot::Failed(unavailable)) => LoadState::Failed(unavailable.clone()),
        }
    }

    /// The file of `record` handed over by the page: its size and then its SHA-256 are the index's before a byte is parsed, and then it is opened like a file from anywhere
    /// (the reader's limits and the memory budget hold it). Kept for the process on success; on a failure the slot says why, and the stencil is not fetched again by itself.
    fn supply(&self, record: &'static index::Stencil, bytes: Vec<u8>) -> Result<(), Unavailable> {
        let made = check_fetched(record, &bytes).and_then(|()| {
            if record.bundled {
                Ok(Slot::Bytes(Arc::new(Kept { _hold: Hold::new(u64::try_from(bytes.len()).unwrap_or(u64::MAX)), bytes })))
            } else {
                parse_stencil(bytes).map(|loaded| Slot::Ready(Arc::new(loaded)))
            }
        });
        let mut slots = self.slots();
        match made {
            Ok(slot) => {
                slots.slots.insert(&record.id, slot);
                Ok(())
            }
            Err(why) => {
                let failure = unavailable(record, why);
                slots.slots.insert(&record.id, Slot::Failed(failure.clone()));
                Err(failure)
            }
        }
    }
}

impl From<MasterError> for crate::draw::Problem {
    fn from(error: MasterError) -> crate::draw::Problem {
        match error {
            MasterError::Unavailable(unavailable) => unavailable.into(),
            other => crate::draw::Problem::failed(other.to_string()),
        }
    }
}

impl From<Unavailable> for crate::draw::Problem {
    /// The words, with the code `stencil_unavailable`.
    fn from(unavailable: Unavailable) -> crate::draw::Problem {
        let words = unavailable.to_string();
        if unavailable.why == Why::NotLoaded {
            return crate::draw::Problem { not_loaded: Some(unavailable.stencil), ..crate::draw::Problem::failed(words) };
        }
        crate::draw::Problem { stencil_unavailable: Some(unavailable.stencil), ..crate::draw::Problem::failed(words) }
    }
}

/// Runs `run` with `provider` as the provider of this thread's work, and gives back the one there was, also after a panic. Other threads are not changed.
pub fn with_provider<T>(provider: &Provider, run: impl FnOnce() -> T) -> T {
    struct Back(Option<Provider>);
    impl Drop for Back {
        fn drop(&mut self) {
            let before = self.0.take();
            // A thread that is ending has no slot left to put back into.
            let _ = CHOSEN.try_with(|chosen| chosen.replace(before));
        }
    }
    let _back = Back(CHOSEN.try_with(|chosen| chosen.replace(Some(provider.clone()))).ok().flatten());
    run()
}

/// The provider of this thread's work: the process's own unless [`with_provider`] runs.
pub fn current() -> Provider {
    CHOSEN.try_with(|chosen| chosen.borrow().clone()).ok().flatten().unwrap_or_default()
}

/// The masters the files hold, by id: those of every stencil of the index outside the basic set (a bundled stencil's masters are not in the index). Made once.
fn in_files() -> &'static HashMap<&'static str, InFile> {
    static IN_FILES: LazyLock<HashMap<&'static str, InFile>> = LazyLock::new(|| {
        index::records()
            .unwrap_or_default()
            .iter()
            .filter(|stencil| !stencil.bundled && !BASIC_SET.contains(&stencil.id.as_str()))
            .flat_map(|stencil| stencil.masters.iter().map(move |master| (master.id.as_str(), InFile { stencil, master })))
            .collect()
    });
    &IN_FILES
}

fn unavailable(record: &'static index::Stencil, why: Why) -> Unavailable {
    Unavailable { stencil: &record.id, title: &record.title, why }
}

/// Why the reader refused a file or a part of it.
fn why(error: &NativeError) -> Why {
    if crate::nativefile::open::is_memory(error) { Why::Memory } else { Why::Unreadable(error.to_string()) }
}

/// A stencil file's bytes, opened as a file from anywhere is: within the reader's limits and what is left of the memory budget. Its directory, manifest and document part are read
/// and no master's part.
fn parse_stencil(bytes: Vec<u8>) -> Result<Loaded, Why> {
    super::note_model_parse();
    let reservation = crate::memory::reserve_read_brief();
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    let file = LazyPackage::open(bytes, &crate::nativefile::open::limits_of(&reservation)).map_err(|error| why(&error))?;
    if file.kind() != diacraft_native::Kind::Stencil {
        return Err(Why::WrongFile);
    }
    let work = file.work();
    if work.inflated > MAX_OPEN_XML_BYTES || work.xml_events > MAX_OPEN_ITEMS {
        return Err(Why::Unreadable("it is larger than a stencil file may be".to_owned()));
    }
    let mut positions: HashMap<u32, usize> = HashMap::with_capacity(file.master_count());
    for (position, id) in file.master_ids().enumerate() {
        positions.entry(id).or_insert(position);
    }
    // What is kept is held before the reservation of the read is given back.
    let base = size.saturating_add(held_bytes_of([file.skeleton()], u64::MAX));
    let hold = Hold::new(base);
    drop(reservation);
    Ok(Loaded { file, positions, base, hold })
}

/// Makes ready what the master `spec` needs on a page of `units` before anything is changed: its stencil's file is opened and its part read. A built master has nothing to ready.
pub(super) fn ready(spec: &MasterSpec, units: Units) -> Result<(), Unavailable> {
    match current().held(spec) {
        Held::Built => Ok(()),
        Held::Read(files, found) => files.part(found.stencil, spec, units).map(drop),
        Held::Fetch(fetched, found) => fetched.part(found.stencil, spec, units).map(drop),
        Held::Not(found) => Err(unavailable(found.stencil, Why::NoLoader)),
    }
}

/// The master `spec` as it is written under `id` into a drawing whose page is of `units`.
pub(super) fn master(spec: &MasterSpec, id: u32, units: Units) -> Result<Master, Unavailable> {
    match current().held(spec) {
        Held::Built => Ok(build_master_in(spec, id, units)),
        Held::Read(files, found) => {
            let mut master: Master = (*files.part(found.stencil, spec, units)?).clone();
            master.id = id;
            Ok(master)
        }
        Held::Fetch(fetched, found) => {
            let mut master: Master = (*fetched.part(found.stencil, spec, units)?).clone();
            master.id = id;
            Ok(master)
        }
        Held::Not(found) => Err(unavailable(found.stencil, Why::NoLoader)),
    }
}

/// What the index says of `spec`, for a descriptor made of it and for a master this thread's provider reads from a file; `None` for a master the tables answer for (the basic set,
/// the line ends, a test's synthetic master, and any master of a build with tables that uses them).
fn indexed_of(spec: &MasterSpec) -> Option<&'static index::Master> {
    if let Some(record) = spec.record() {
        return Some(record);
    }
    match current().held(spec) {
        Held::Built => None,
        Held::Read(_, found) | Held::Fetch(_, found) | Held::Not(found) => Some(found.master),
    }
}

/// The ids of the masters that `spec` brings, which are put in a drawing before it.
pub(super) fn brings(spec: &MasterSpec) -> Vec<&'static str> {
    match indexed_of(spec) {
        Some(master) => master.brings.iter().map(String::as_str).collect(),
        None => spec.more.brings.to_vec(),
    }
}

/// Whether a drop of `spec` on a page of `units` makes a group, without reading a file: the index holds the answer.
pub(super) fn drops_as_group(spec: &MasterSpec, units: Units) -> bool {
    match indexed_of(spec) {
        Some(master) if units == Units::Metric => master.drops_group_metric,
        Some(master) => master.drops_group_us,
        None => tables_drops_as_group(spec, units),
    }
}

/// [`drops_as_group`] as the tables answer it: a group master, or a master whose family's finisher gives it members. What the generator writes into the index.
pub(super) fn tables_drops_as_group(spec: &MasterSpec, units: Units) -> bool {
    spec.is_group() || (catalogue::current().finisher_of(spec).is_some() && !master_shape(spec, units).children.is_empty())
}

/// The bytes of the file of the bundled stencil `row`, from the provider of this thread.
pub(crate) fn bundled_bytes(row: &'static bundled_rows::Bundled) -> Result<Cow<'static, [u8]>, Unavailable> {
    let record = index::records().unwrap_or_default().iter().find(|record| record.bundled && record.id == row.id);
    let fail = |why| Unavailable { stencil: row.id, title: row.title, why };
    let provider = current();
    match (&provider, record) {
        (Provider::Files(files), Some(record)) => files.bytes(record).map(Cow::Owned).map_err(fail),
        (Provider::Fetched(fetched), Some(record)) => fetched.bundled(record).map(|kept| Cow::Owned(kept.bytes.clone())),
        #[cfg(feature = "stencil-tables")]
        (Provider::Tables, _) => {
            let source = super::files::BUNDLED_SOURCES.iter().find(|source| source.id == row.id);
            source.map(|source| Cow::Borrowed(source.bytes)).ok_or_else(|| fail(Why::NoLoader))
        }
        _ => Err(fail(Why::NoLoader)),
    }
}

/// Whether `bytes` are the file the index holds for `record`: the same size, and the same SHA-256.
fn check_fetched(record: &index::Stencil, bytes: &[u8]) -> Result<(), Why> {
    let file = record.file.as_ref().ok_or(Why::OtherVersion)?;
    if file.bytes > MAX_FILE_BYTES || u64::try_from(bytes.len()).ok() != Some(file.bytes) {
        return Err(Why::OtherVersion);
    }
    let digest: String = Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    if digest == file.sha256 { Ok(()) } else { Err(Why::OtherVersion) }
}

/// The index's record of the stencil `id`, if its masters come from a file this program does not carry: a stencil outside the basic set that has a file.
fn file_record(id: &str) -> Option<&'static index::Stencil> {
    index::records()
        .unwrap_or_default()
        .iter()
        .find(|stencil| stencil.id == id && stencil.file.is_some() && !BASIC_SET.contains(&stencil.id.as_str()))
}

/// The files this thread's provider fetches, if it is [`Provider::Fetched`].
fn fetching() -> Option<Arc<Fetched>> {
    match current() {
        Provider::Fetched(fetched) => Some(fetched),
        _ => None,
    }
}

/// The title of the stencil `id` that has a file, for the words that name it; the id itself for any other.
pub fn title_of(id: &str) -> String {
    file_record(id).map_or_else(|| id.to_owned(), |record| record.title.clone())
}

/// The id of the stencil whose file holds the master `master`, if there is one: a master of the basic set, a line end and a master the index does not hold are in no file.
pub fn file_of(master: &str) -> Option<&'static str> {
    in_files().get(master).map(|found| found.stencil.id.as_str())
}

/// Whether the stencil `id` is one whose masters come from a file this program does not carry (a stencil outside the basic set, built-in or bundled): what a browser may wait for.
pub fn has_file(id: &str) -> bool {
    file_record(id).is_some()
}

/// The stencils whose files a drop of the master `master` needs: the stencil that holds it, then those of the masters it brings, each once. Empty for a master of no file (the
/// basic set, a line end, a master the index does not hold).
pub(crate) fn files_of_master(master: &str) -> Vec<&'static str> {
    let brought = super::find_any(master).map(brings).unwrap_or_default();
    let mut found: Vec<&'static str> = Vec::new();
    for id in std::iter::once(master).chain(brought) {
        if let Some(stencil) = file_of(id)
            && !found.contains(&stencil)
        {
            found.push(stencil);
        }
    }
    found
}

/// The failure of a stencil whose file the master `master` needs, if one of them failed under this thread's provider: what a template's seed says when it leaves that shape out.
/// Asks for nothing.
pub(crate) fn failure_of_master(master: &str) -> Option<Unavailable> {
    files_of_master(master).into_iter().find_map(|id| match load_state(id) {
        LoadState::Failed(failure) => Some(failure),
        _ => None,
    })
}

/// Whether this thread's provider has files to wait for (the browser's, [`Provider::Fetched`]): with any other, every stencil is ready.
pub(crate) fn waits_for_files() -> bool {
    fetching().is_some()
}

/// Where the file of the stencil `id` stands under this thread's provider. Only [`Provider::Fetched`] has anything to wait for; any other provider reads a file when it is asked for
/// a master, and a stencil of no file (the basic set) is always ready.
pub fn load_state(id: &str) -> LoadState {
    match (fetching(), file_record(id)) {
        (Some(fetched), Some(_)) => fetched.state(id),
        _ => LoadState::Ready,
    }
}

/// Asks for the file of the stencil `id`, if nobody has: a tile, a search result or the stencil shown needs it. A file that failed is not asked for again ([`retry`] does).
pub fn request(id: &str) {
    if let (Some(fetched), Some(record)) = (fetching(), file_record(id)) {
        let mut slots = fetched.slots();
        if !slots.slots.contains_key(id) {
            slots.want(&record.id);
        }
    }
}

/// Asks once more for the file of the stencil `id` that failed (Try Again). A stencil that did not fail is left as it is.
pub fn retry(id: &str) {
    if let (Some(fetched), Some(record)) = (fetching(), file_record(id)) {
        let mut slots = fetched.slots();
        if matches!(slots.slots.get(id), Some(Slot::Failed(_))) {
            slots.want(&record.id);
        }
    }
}

/// The files the page has not been told to fetch yet, in the order they were asked for. Each is [`LoadState::Loading`] from now on, and asked for once.
pub fn take_wanted() -> Vec<Want> {
    let Some(fetched) = fetching() else { return Vec::new() };
    let mut slots = fetched.slots();
    let mut taken = Vec::new();
    while let Some(id) = slots.queue.pop_front() {
        if !matches!(slots.slots.get(id), Some(Slot::Wanted)) {
            continue;
        }
        let Some((record, file)) = file_record(id).and_then(|record| record.file.as_ref().map(|file| (record, file))) else { continue };
        slots.slots.insert(id, Slot::Fetching);
        taken.push(Want { id, title: &record.title, name: &file.name, bytes: file.bytes, sha256: &file.sha256 });
    }
    taken
}

/// The page hands over the bytes of the file of the stencil `id`. They are checked against the index and opened. → the words of the failure when they are not the
/// file of this build, or cannot be had; the stencil then stays failed until [`retry`]. A provider that is not [`Provider::Fetched`] takes nothing.
pub fn supply(id: &str, bytes: Vec<u8>) -> Result<(), Unavailable> {
    let Some(record) = file_record(id) else { return Err(Unavailable { stencil: "", title: "", why: Why::NoLoader }) };
    match fetching() {
        Some(fetched) => fetched.supply(record, bytes),
        None => Err(unavailable(record, Why::NoLoader)),
    }
}

/// The page could not get the file of the stencil `id`, and says why: the stencil is failed, and shows these words.
pub fn fail(id: &str, why: Why) {
    if let (Some(fetched), Some(record)) = (fetching(), file_record(id)) {
        fetched.slots().slots.insert(&record.id, Slot::Failed(unavailable(record, why)));
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/store/tests.rs"]
mod tests;
