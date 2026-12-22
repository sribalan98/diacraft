//! A stencil file that is open in a session.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Resolver};
use diacraft_native::LazyPackage;
use serde_json::{Value, json};

use crate::draw::worked::Worked;
use crate::file::FileStamp;
use crate::memory::Hold;
use crate::stencil::bring::{Identity, guid_key};
use crate::stencil::bundled_rows::{self, Bundled};
use crate::stencil::icon::{self, IconProblem};
use crate::stencil::search;

use super::{Facts, IconState, Listing, MAX_KEY_NAME, MAX_LISTED_MASTERS, MasterEntry, ModelCost, alone};

/// How many of a master's shapes are looked at for its help entry.
const HELP_SHAPES: usize = 64;

/// A stencil file that is open in a session.
#[derive(Debug)]
pub struct OpenedStencil {
    pub(super) id: String,
    /// What the window and the listings call it: the title the file gives itself ([`OpenedStencil::titled`]), else the file's name.
    pub(super) name: String,
    /// The file's name without its type: what the drawing's Quick Shapes are kept by (`quick.rs`), whatever the stencil is titled.
    file_name: String,
    /// Where the file is, with links resolved when it was opened: opening it again is answered with this stencil.
    canonical: Option<PathBuf>,
    /// The row of [`bundled_rows::rows`] the stencil is, for a bundled one; `None` for a file a person opened.
    pub(super) bundled: Option<&'static Bundled>,
    /// The size of the file it was read from.
    file_bytes: u64,
    /// How the file looked when it was read (its size and modified time): a session that is to take this stencil asks whether the file still looks so. `None` for a
    /// bundled stencil.
    stamp: Option<FileStamp>,
    /// What its model took of the reader's limits, charged against [`MAX_OPEN_XML_BYTES`](crate::stencil::store::opened::MAX_OPEN_XML_BYTES) and the others.
    pub(super) cost: ModelCost,
    /// The memory it takes ([`OpenedStencil::memory_bytes`]), held in the process's ledger for as long as the stencil is open in any session: a read of another file, in whatever session,
    /// leaves room for it.
    hold: Hold,
    model: Model,
    pub(super) entries: Vec<MasterEntry>,
    pub(super) by_id: HashMap<u32, usize>,
    /// Masters whose `ID` an earlier master has: not addressable, and not listed.
    pub(super) ignored: usize,
    /// How many masters of the model have each `UniqueID`, and each `BaseID` (as [`guid_key`] makes them), for the master matching.
    pub(super) unique_counts: HashMap<String, u32>,
    pub(super) base_counts: HashMap<String, u32>,
}

/// What an opened stencil's masters are had from.
#[derive(Debug)]
enum Model {
    /// The document a `.vssx` or `.vssm` reads as, whole.
    Whole(Arc<Document>),
    /// A `.diacraft-stencil` file kept as its bytes, and what is kept of each master beside its entry, in the entries' order.
    Lazy { file: Box<LazyPackage>, facts: Vec<Facts> },
}

/// What a stencil that is made again from its document says of itself ([`OpenedStencil::remade`]).
pub(crate) struct Remade {
    /// The name the window shows; `None` keeps the stencil's own.
    pub(crate) name: Option<String>,
    pub(crate) canonical: Option<PathBuf>,
    pub(crate) file_bytes: u64,
    pub(crate) stamp: Option<FileStamp>,
    /// The memory the stencil takes beyond what the session holds of its document.
    pub(crate) memory_bytes: u64,
}

/// Why an icon is not given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconError {
    /// The master has none.
    None,
    Problem(IconProblem),
}

impl OpenedStencil {
    /// The stencil the document `doc` is. The entries of its masters are worked out here, once.
    pub fn new(id: String, name: String, canonical: Option<PathBuf>, file_bytes: u64, cost: ModelCost, doc: Document) -> OpenedStencil {
        OpenedStencil::over(id, name, canonical, file_bytes, cost, Arc::new(doc))
    }

    /// The stencil the shared document `doc` is: as [`OpenedStencil::new`], with no copy of the document.
    pub(crate) fn over(id: String, name: String, canonical: Option<PathBuf>, file_bytes: u64, cost: ModelCost, doc: Arc<Document>) -> OpenedStencil {
        let mut listing = Listing::default();
        {
            let res = Resolver::new(&doc);
            // A master's size and kind are read as the picture reads them: a cell that holds a formula and no saved value is what the formula works out to.
            let worked = Worked::new(&doc);
            for (position, master) in doc.masters.iter().enumerate() {
                listing.take(&res, &worked, position, master);
            }
        }
        OpenedStencil::made(id, name, canonical, file_bytes, cost, Model::Whole(doc), listing)
    }

    /// The stencil `doc` is, standing where this one stands: its id, and the name, file and cost `file` says. The memory it takes is the document's own count, which the session that holds
    /// the document makes (an editable stencil's document is one of the session's, [`crate::Session::relist_stencil`]).
    pub(crate) fn remade(&self, doc: &Arc<Document>, file: Remade) -> OpenedStencil {
        self.remade_at(doc, file, None)
    }

    /// [`OpenedStencil::remade`], with the file's name without its type replaced when the save gave a new file: Quick Shapes key a stencil file by that name as well as its place.
    pub(crate) fn remade_at(&self, doc: &Arc<Document>, file: Remade, file_name: Option<String>) -> OpenedStencil {
        let Remade { name, canonical, file_bytes, stamp, memory_bytes } = file;
        let name = name.unwrap_or_else(|| self.name.clone());
        let cost = ModelCost { memory_bytes, ..self.cost };
        let mut stencil = OpenedStencil::over(self.id.clone(), name, canonical, file_bytes, cost, Arc::clone(doc));
        stencil.file_name = file_name.unwrap_or_else(|| self.file_name.clone());
        stencil.stamp = stamp;
        stencil
    }

    /// Whether the stencil is made of exactly the document `doc` (the same allocation).
    pub(crate) fn is_of(&self, doc: &Arc<Document>) -> bool {
        matches!(&self.model, Model::Whole(held) if Arc::ptr_eq(held, doc))
    }

    /// Where the file the stencil was read from or saved to is, links followed.
    pub(crate) fn file_path(&self) -> Option<&std::path::Path> {
        self.canonical.as_deref()
    }

    /// The stencil that is the lazy package `file`, whose masters a checked open handed to `listing`. `cost.memory_bytes` is what it
    /// holds beside the masters it keeps parsed.
    pub(crate) fn lazy(
        id: String,
        name: String,
        canonical: Option<PathBuf>,
        file_bytes: u64,
        cost: ModelCost,
        file: LazyPackage,
        mut listing: Listing,
    ) -> OpenedStencil {
        let facts = std::mem::take(&mut listing.facts);
        OpenedStencil::made(id, name, canonical, file_bytes, cost, Model::Lazy { file: Box::new(file), facts }, listing)
    }

    fn made(id: String, name: String, canonical: Option<PathBuf>, file_bytes: u64, cost: ModelCost, model: Model, listing: Listing) -> OpenedStencil {
        OpenedStencil {
            id,
            file_name: name.clone(),
            name,
            canonical,
            bundled: None,
            file_bytes,
            stamp: None,
            cost,
            hold: Hold::new(cost.memory_bytes),
            model,
            entries: listing.entries,
            by_id: listing.by_id,
            ignored: listing.ignored,
            unique_counts: listing.unique_counts,
            base_counts: listing.base_counts,
        }
    }

    /// The memory the stencil takes: what it took when it was opened (`ModelCost::memory_bytes`) and, for one that keeps the file's bytes, the
    /// masters it keeps parsed.
    pub fn memory_bytes(&self) -> u64 {
        match &self.model {
            Model::Whole(_) => self.cost.memory_bytes,
            Model::Lazy { file, .. } => self.cost.memory_bytes.saturating_add(file.cached().bytes),
        }
    }

    /// How many master parts this stencil has inflated, the ones its open read for the listing counted; none for one that keeps the whole model.
    pub fn masters_inflated(&self) -> u64 {
        match &self.model {
            Model::Whole(_) => 0,
            Model::Lazy { file, .. } => file.masters_inflated(),
        }
    }

    /// The master of `entry`: of a stencil that keeps the file's bytes, its part is read now unless it is one of the last used.
    ///
    /// # Errors
    /// In words: the part could not be read.
    pub fn master(&self, entry: &MasterEntry) -> Result<Arc<Master>, String> {
        let missing = || "the stencil file holds no such master".to_owned();
        match &self.model {
            Model::Whole(doc) => doc.masters.get(entry.position).cloned().ok_or_else(missing),
            Model::Lazy { file, .. } => {
                // A master too large to be kept is read each time it is asked for, and only where there is room for it now.
                let large = file.master_bytes(entry.position);
                let room = (large > diacraft_native::CACHED_BYTES).then(crate::memory::reserve_read_brief);
                if room.as_ref().is_some_and(|room| large > room.bytes()) {
                    return Err("there is not enough memory for it. Close a stencil or a drawing and try again".to_owned());
                }
                let read = file.master(entry.position);
                self.hold.set(self.memory_bytes());
                read.map_err(|e| format!("the master could not be read from the stencil file: {e}"))
            }
        }
    }

    /// A document that holds the master of `entry` and what a drawing takes of the stencil beside it (its styles, colours and fonts), and where the
    /// master is in it: what a drop and Change Shape bring in.
    ///
    /// # Errors
    /// As [`OpenedStencil::master`].
    pub(crate) fn source(&self, entry: &MasterEntry) -> Result<(Cow<'_, Document>, usize), String> {
        match &self.model {
            Model::Whole(doc) => Ok((Cow::Borrowed(doc.as_ref()), entry.position)),
            Model::Lazy { file, .. } => {
                let master = self.master(entry)?;
                Ok((Cow::Owned(alone(file.skeleton(), &master)), 0))
            }
        }
    }

    /// What is kept of the master of `entry`, where no model of it is.
    pub(super) fn facts(&self, entry: &MasterEntry) -> Option<&Facts> {
        match &self.model {
            Model::Whole(_) => None,
            Model::Lazy { facts, .. } => self.by_id.get(&entry.id).and_then(|at| facts.get(*at)),
        }
    }

    /// The master of `entry` in the whole model, where there is one.
    fn held(&self, entry: &MasterEntry) -> Option<&Master> {
        match &self.model {
            Model::Whole(doc) => doc.masters.get(entry.position).map(Arc::as_ref),
            Model::Lazy { .. } => None,
        }
    }

    /// The master's `NameU` and `Name`, as the file gives them.
    fn names(&self, entry: &MasterEntry) -> [Option<&str>; 2] {
        match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => [master.name_u.as_deref(), master.name.as_deref()],
            (None, Some(facts)) => [facts.name_u.as_deref(), facts.name.as_deref()],
            (None, None) => [None, None],
        }
    }

    /// The words a search reads of the master, each at least as far as a search reads it.
    pub(crate) fn keywords(&self, entry: &MasterEntry) -> Vec<&str> {
        match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => search::keyword_texts(master),
            (None, Some(facts)) => facts.keywords.iter().map(AsRef::as_ref).collect(),
            (None, None) => Vec::new(),
        }
    }

    /// The help entry the master of `entry` names of its own: the `HelpTopic` of the first of its shapes that states one, cut at `most` characters.
    /// DiaCraft keeps the cell and opens no help file it names: the Help pane only says what it is. Of a stencil that keeps the file's bytes the
    /// master's part is read now.
    ///
    /// # Errors
    /// As [`OpenedStencil::master`].
    pub fn help_topic(&self, entry: &MasterEntry, most: usize) -> Result<Option<String>, String> {
        let master = self.master(entry)?;
        let named = master.shapes.iter().take(HELP_SHAPES).filter(|s| !s.del).find_map(|s| {
            let cell = s.sheet.cell("HelpTopic")?;
            cell.text().or_else(|| cell.value.as_ref().map(|v| v.text())).filter(|t| !t.trim().is_empty())
        });
        Ok(named.map(|text| text.chars().take(most).collect()))
    }

    /// The `Prompt` the file's master states.
    pub fn prompt(&self, entry: &MasterEntry) -> Option<&str> {
        match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => master.raw.get("Prompt"),
            (None, Some(facts)) => facts.prompt.as_deref(),
            (None, None) => None,
        }
    }

    /// The stencil as the program's own `row`: it is named by the row's id, listed with the row's title as built in, and closed as a built-in one is.
    pub(crate) fn into_bundled(mut self, row: &'static Bundled) -> OpenedStencil {
        row.id.clone_into(&mut self.id);
        row.title.clone_into(&mut self.name);
        row.title.clone_into(&mut self.file_name);
        self.bundled = Some(row);
        self
    }

    /// The row of the program's own table the stencil is, if it is one of them.
    pub(crate) fn bundled(&self) -> Option<&'static Bundled> {
        self.bundled
    }

    /// `file-1`, or the id of a bundled stencil: what `stencil.close` and `shape.drop` name it by.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The file's name without its type.
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The stencil read from a file that looked as `stamp` when it was read.
    pub(crate) fn stamped(mut self, stamp: FileStamp) -> OpenedStencil {
        self.stamp = Some(stamp);
        self
    }

    /// How the file looked when the stencil was read, where it was read from one.
    pub(crate) fn stamp(&self) -> Option<FileStamp> {
        self.stamp
    }

    /// The stencil named by `title` where it states one, with its file's name kept ([`OpenedStencil::file_name`]).
    pub(crate) fn titled(mut self, title: Option<String>) -> OpenedStencil {
        if let Some(title) = title {
            self.name = title;
        }
        self
    }

    /// The place on the disk the file was opened from, links followed: `None` for a file the engine keeps in memory (the browser's, whose
    /// name there is new at every opening).
    pub(in crate::stencil) fn place(&self) -> Option<&std::path::Path> {
        if crate::memfs::active() { None } else { self.canonical.as_deref() }
    }

    /// The file's name without its type, which the stencil is called by where it states no title.
    pub(crate) fn file_name(&self) -> &str {
        &self.file_name
    }

    pub(crate) fn file_bytes(&self) -> u64 {
        self.file_bytes
    }

    /// What its model took of the reader's limits.
    pub(crate) fn cost(&self) -> ModelCost {
        self.cost
    }

    /// The masters that can be dropped, in the file's order.
    pub fn entries(&self) -> &[MasterEntry] {
        &self.entries
    }

    /// How many masters of the file are addressable.
    pub fn master_count(&self) -> usize {
        self.entries.len()
    }

    /// How many masters were left out because an earlier one has their `ID`.
    pub fn ignored(&self) -> usize {
        self.ignored
    }

    /// The master a person or a program means by `key`: its `ID` (a whole number, as text) or its name, in any case, with spaces and
    /// underscores alike; an `ID` wins over a name. The first of several masters with one name is the one.
    pub fn find(&self, key: &str) -> Option<&MasterEntry> {
        if key.len() > 256 {
            return None;
        }
        let key = key.trim();
        if let Ok(id) = key.parse::<u32>()
            && let Some(at) = self.by_id.get(&id)
        {
            return self.entries.get(*at);
        }
        let simple = |text: &str| text.trim().to_lowercase().replace(['_', '-'], " ");
        let wanted = simple(key);
        // A name longer than a key can be is not looked at: a stencil of thousands of masters with names of megabytes costs a search nothing.
        let named = |m: &MasterEntry| {
            let [name_u, name] = self.names(m);
            [Some(m.name.as_str()), name_u, name].into_iter().flatten().any(|n| n.len() <= MAX_KEY_NAME && simple(n) == wanted)
        };
        self.entries.iter().find(|m| named(m))
    }

    /// The master with this `ID`, by one lookup (no name is looked at).
    pub fn entry_by_id(&self, id: u32) -> Option<&MasterEntry> {
        self.by_id.get(&id).and_then(|at| self.entries.get(*at))
    }

    /// What decides whether a master of this stencil may be matched by its `UniqueID` or its `BaseID` (`bring.rs`).
    pub(crate) fn identity(&self, entry: &MasterEntry) -> Identity {
        let (unique, base) = match (self.held(entry), self.facts(entry)) {
            (Some(master), _) => (master.unique_id.as_deref(), master.raw.get("BaseID")),
            (None, Some(facts)) => (facts.unique_id.as_deref(), facts.base_id.as_deref()),
            (None, None) => (None, None),
        };
        let (unique, base) = (unique.map(guid_key), base.map(guid_key));
        let one = |counts: &HashMap<String, u32>, key: Option<String>| key.is_some_and(|k| counts.get(&k).copied() == Some(1));
        Identity { unique_is_unique: one(&self.unique_counts, unique), base_is_unique: one(&self.base_counts, base) }
    }

    /// The master that has the icon of `entry`: of a stencil that keeps the file's bytes, its part is read only where the listing took an icon from it.
    fn master_with_icon(&self, entry: &MasterEntry) -> Result<Arc<Master>, IconError> {
        if matches!(self.model, Model::Lazy { .. }) {
            match entry.icon {
                IconState::None => return Err(IconError::None),
                // The listing's own word for it, but for one it did not look at, which is looked at now.
                IconState::Refused(problem) if problem != IconProblem::Skipped => return Err(IconError::Problem(problem)),
                IconState::Refused(_) | IconState::Listed(_) => {}
            }
        }
        // A master that cannot be read has an icon that cannot be read: it is not a master with no icon.
        self.master(entry).map_err(|_| IconError::Problem(IconProblem::MasterNotRead))
    }

    /// The master's icon, decoded.
    pub fn icon_bytes(&self, entry: &MasterEntry) -> Result<(icon::IconFormat, Vec<u8>), IconError> {
        let master = self.master_with_icon(entry)?;
        let text = master.icon.as_deref().ok_or(IconError::None)?;
        icon::decode(text).map_err(IconError::Problem)
    }

    /// The master's icon text without its white space, for an answer.
    pub(crate) fn icon_text(&self, entry: &MasterEntry) -> Option<String> {
        let master = self.master_with_icon(entry).ok()?;
        let text = master.icon.as_deref()?;
        // Only text that `inspect` took is passed on, so this is a pass over at most `MAX_ICON_TEXT` characters.
        icon::inspect(text).ok().map(|_| icon::compact(text))
    }

    /// The stencil as `stencil.list` and `stencil.open` answer it.
    pub fn to_json(&self) -> Value {
        let masters: Vec<Value> = self.entries.iter().take(MAX_LISTED_MASTERS).map(MasterEntry::to_json).collect();
        let mut v = match self.bundled {
            Some(row) => bundled_rows::listing_json(row),
            None => json!({ "id": self.id, "name": self.name, "builtin": false }),
        };
        if let Some(map) = v.as_object_mut() {
            map.insert("masters".to_owned(), Value::Array(masters));
            map.insert("masters_total".to_owned(), json!(self.entries.len()));
        }
        if let (true, Some(map)) = (self.ignored > 0, v.as_object_mut()) {
            map.insert("masters_ignored".to_owned(), json!(self.ignored));
        }
        v
    }

    /// Whether the file this stencil came from is `path` (both with links resolved).
    pub(crate) fn is_file(&self, path: &std::path::Path) -> bool {
        self.canonical.as_deref() == Some(path)
    }
}
