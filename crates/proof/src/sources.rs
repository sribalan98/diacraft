//! Where a language's dictionary comes from and whether it is ready.
//!
//! craft-proof looks for a language's dictionary in the person's folder, then among the registered pairs, then in the packs that ship with the program, then in the
//! system's folders. English reads the person's folder, a registered pair, the SCOWL dictionary built in, then the system's and the built-in list. [`Sources`] keeps what
//! is known of each language: ready and from where, loading, missing with the Hunspell name to look for, or unreadable with the reason. It loads on the caller's thread
//! or, on the desktop, on a thread of its own, so that a window never waits. craft-proof's folders, packs and loaded dictionaries are the process's and are the person's.

mod import;
mod shipped;
mod source;

pub use shipped::{installed_packs_dir, packs_beside};
pub use source::Source;

/// Why [`Sources::register`] refused a pair.
pub use craft_proof::RegisterError;
pub use import::{
    ImportError, MAX_ARCHIVE_BYTES, MAX_ARCHIVE_ENTRIES, MAX_DICTIONARY_FILE, MAX_IMPORT_PAIRS, Pair, import_archive, language_of_stem, pair,
};

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use craft_proof::{EnglishSource, ProofLang};
use diacraft_doc::lang::Tag;

use crate::budget::MAX_DOC_LANGUAGES;
use crate::english::English;

/// The memory the dictionaries craft-proof loads may take on a desktop, estimated as six times their files.
pub const DICT_BUDGET_DESKTOP: u64 = 256 << 20;
/// The same in a browser.
pub const DICT_BUDGET_WEB: u64 = 64 << 20;

/// Estimated memory per byte of a dictionary's two files.
const BYTES_PER_FILE_BYTE: u64 = 6;

/// Whether a language can be checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Ready(Source),
    /// A dictionary is on its way.
    Loading,
    /// There is no dictionary. The name is the Hunspell one to look for.
    Missing(String),
    /// A dictionary was found and could not be read.
    Unreadable(String),
}

/// Why a language was not checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    Loading,
    Missing(String),
    Unreadable(String),
    /// More than [`MAX_DOC_LANGUAGES`] languages in one drawing.
    TooManyLanguages,
}

/// When [`Sources`] reads a dictionary that is not ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    /// On the caller's thread, before the answer (the command line and the MCP server).
    Now,
    /// On a thread of its own (the window). In a browser there are no threads: it is read at once.
    InBackground,
}

/// The states of the languages and the folders the dictionaries are read from.
pub struct Sources {
    shared: Arc<Shared>,
    load: Load,
}

#[derive(Default)]
struct Shared {
    table: Mutex<Table>,
    wake: Mutex<Option<Wake>>,
}

#[derive(Default)]
struct Table {
    entries: HashMap<String, Entry>,
    /// The tags checked in the open drawing, for the cap.
    checked: HashSet<String>,
    folders: Folders,
    /// The Englishes the host gives as bytes when a drawing uses them.
    offered: HashSet<English>,
    /// The offered Englishes a check or a command has asked for.
    wanted: HashSet<English>,
}

#[derive(Clone, Default)]
struct Folders {
    person: Option<PathBuf>,
    shipped: Option<PathBuf>,
}

struct Entry {
    /// craft-proof's generation when the state was found: a change of folders, packs or registered pairs makes it stale.
    generation: u64,
    state: State,
    /// The estimated memory of a file dictionary craft-proof's budget does not count.
    bytes: u64,
}

/// What a host says when a dictionary that loaded on its own thread is ready, so that it can draw again.
type Wake = Arc<dyn Fn() + Send + Sync>;

impl Sources {
    /// A table of states that loads as `load` says. The memory budget of the loaded dictionaries is set for the platform.
    pub fn new(load: Load) -> Sources {
        craft_proof::set_budget(if cfg!(target_arch = "wasm32") { DICT_BUDGET_WEB } else { DICT_BUDGET_DESKTOP });
        Sources { shared: Arc::default(), load }
    }

    /// Calls `wake` from the loader thread each time a dictionary is ready or refused.
    pub fn set_wake(&self, wake: impl Fn() + Send + Sync + 'static) {
        *lock(&self.shared.wake) = Some(Arc::new(wake));
    }

    /// The person's dictionaries folder, searched first, and the folder of the packs that ship with the program.
    pub fn set_folders(&self, person: Option<PathBuf>, shipped: Option<PathBuf>) {
        craft_proof::set_dictionaries_folder(person.clone());
        craft_proof::packs::set_packs_dir(shipped.clone());
        lock(&self.shared.table).folders = Folders { person, shipped };
    }

    /// What is known of `tag`, without reading anything. `None` when it was never asked for, or a change of folders or of registered pairs made it stale.
    pub fn state(&self, tag: &Tag) -> Option<State> {
        let now = craft_proof::dictionary_generation();
        lock(&self.shared.table).entries.get(tag.as_str()).filter(|e| e.generation == now).map(|e| e.state.clone())
    }

    /// Reads `tag`'s dictionary now, unless its state is known already, and returns it.
    pub fn load_now(&self, tag: &Tag) -> State {
        if let Some(state) = self.state(tag).filter(|s| *s != State::Loading) {
            return state;
        }
        let (folders, offered) = self.table_inputs();
        read_into(&self.shared, tag, &folders, &offered)
    }

    fn table_inputs(&self) -> (Folders, HashSet<English>) {
        let table = lock(&self.shared.table);
        (table.folders.clone(), table.offered.clone())
    }

    /// Starts reading `tag`'s dictionary on a thread of its own, unless its state is known or it is being read.
    pub fn request(&self, tag: &Tag) {
        let now = craft_proof::dictionary_generation();
        let (folders, offered) = {
            let mut table = lock(&self.shared.table);
            if table.entries.get(tag.as_str()).is_some_and(|e| e.generation == now) {
                return;
            }
            table.entries.insert(tag.as_str().to_owned(), Entry { generation: now, state: State::Loading, bytes: 0 });
            (table.folders.clone(), table.offered.clone())
        };
        spawn_read(Arc::clone(&self.shared), tag.clone(), folders, offered);
    }

    /// Whether `tag` can be checked, loading or asking for its dictionary as [`Load`] says.
    ///
    /// # Errors
    ///
    /// The reason it cannot, for the end of a check.
    pub fn ready(&self, tag: &Tag) -> Result<(), Why> {
        self.admit(tag)?;
        let state = match self.load {
            Load::Now => self.load_now(tag),
            Load::InBackground => {
                self.request(tag);
                self.state(tag).unwrap_or(State::Loading)
            }
        };
        match state {
            State::Ready(_) => Ok(()),
            State::Loading => Err(Why::Loading),
            State::Missing(name) => Err(Why::Missing(name)),
            State::Unreadable(reason) => Err(Why::Unreadable(reason)),
        }
    }

    /// Counts `tag` toward the languages of the open drawing.
    fn admit(&self, tag: &Tag) -> Result<(), Why> {
        let mut table = lock(&self.shared.table);
        if table.checked.contains(tag.as_str()) {
            return Ok(());
        }
        if table.checked.len() >= MAX_DOC_LANGUAGES {
            return Err(Why::TooManyLanguages);
        }
        table.checked.insert(tag.as_str().to_owned());
        Ok(())
    }

    /// Starts the count of languages again, for another drawing.
    pub fn new_drawing(&self) {
        lock(&self.shared.table).checked.clear();
    }

    /// The Englishes the host gives as bytes when a drawing uses them: until one is registered it is on its way, whatever the program carries of it.
    pub fn offer(&self, englishes: &[English]) {
        let mut table = lock(&self.shared.table);
        table.offered.extend(englishes.iter().copied());
        table.entries.clear();
    }

    /// The host cannot give `english` after all: it is read as the program has it.
    pub fn withdraw(&self, english: English) {
        let mut table = lock(&self.shared.table);
        table.offered.remove(&english);
        table.wanted.remove(&english);
        table.entries.clear();
    }

    /// The offered Englishes something has asked about and no pair is registered for yet, in the order of [`English::ALL`]: what the host fetches.
    pub fn wanted(&self) -> Vec<English> {
        let asked = lock(&self.shared.table).wanted.clone();
        English::ALL.into_iter().filter(|english| asked.contains(english) && !english.is_registered()).collect()
    }

    /// Gives craft-proof a Hunspell pair as bytes (the web, where a dictionary is fetched).
    ///
    /// # Errors
    ///
    /// [`RegisterError`] says why the pair was not taken.
    pub fn register(&self, tag: &Tag, aff: &[u8], dic: &[u8]) -> Result<(), RegisterError> {
        craft_proof::register_dictionary(tag.as_str(), aff, dic)
    }

    /// Removes the pair registered for `tag`; whether there was one.
    pub fn unregister(&self, tag: &Tag) -> bool {
        craft_proof::unregister_dictionary(tag.as_str())
    }

    /// The dictionaries found without reading any: the registered pairs, the packs that ship with the program, the files of the languages that have a slot of their own and the
    /// Englishes, by the tag each serves.
    pub fn available(&self) -> Vec<(String, Source)> {
        let folders = lock(&self.shared.table).folders.clone();
        let mut out: Vec<(String, Source)> = craft_proof::registered_dictionaries().into_iter().map(|tag| (tag, Source::Registered)).collect();
        out.extend(craft_proof::packs::installed().into_iter().map(|pack| (pack.locale, Source::Shipped(pack.path))));
        out.extend(
            craft_proof::installed_dictionaries()
                .into_iter()
                .filter_map(|(language, file)| file.map(|file| (language.tag().into_owned(), in_folder(file, &folders)))),
        );
        let offered = lock(&self.shared.table).offered.clone();
        for english in English::ALL.into_iter().filter(|english| offered.contains(english) && !english.is_registered()) {
            out.push((english.tag().to_owned(), Source::Registered));
        }
        for english in [ProofLang::En, ProofLang::EnGb, ProofLang::EnCa, ProofLang::EnAu] {
            if craft_proof::english_source(english).is_some() {
                out.push((english.tag().into_owned(), source_of(english, &folders)));
            }
        }
        out
    }

    /// Where a dictionary that would serve `tag` comes from, when it is known without reading one: what its state says, else one of `available` of the same proofing
    /// language. `available` is what [`Sources::available`] gave, so that a caller that asks about many languages makes it once.
    pub fn known_among(&self, tag: &Tag, available: &[(String, Source)]) -> Option<Source> {
        if let Some(State::Ready(source)) = self.state(tag) {
            return Some(source);
        }
        let wanted = ProofLang::from_tag(Some(tag.as_str()));
        if wanted == ProofLang::Other {
            return None;
        }
        available.iter().find(|(have, _)| ProofLang::from_tag(Some(have)) == wanted).map(|(_, source)| source.clone())
    }

    /// The folders dictionaries are read from: the person's, and the packs that ship with the program.
    pub fn folders(&self) -> (Option<PathBuf>, Option<PathBuf>) {
        let table = lock(&self.shared.table);
        (table.folders.person.clone(), table.folders.shipped.clone())
    }

    /// The states known now, by tag.
    pub fn loaded(&self) -> Vec<(String, State)> {
        let now = craft_proof::dictionary_generation();
        let table = lock(&self.shared.table);
        let mut states: Vec<(String, State)> =
            table.entries.iter().filter(|(_, e)| e.generation == now).map(|(t, e)| (t.clone(), e.state.clone())).collect();
        states.sort_by(|a, b| a.0.cmp(&b.0));
        states
    }

    /// The estimated memory of the loaded dictionaries: what craft-proof counts against its budget, and the files it does not count (the languages with a slot of
    /// their own, and the English Hunspell dictionaries), six bytes for each byte of file.
    pub fn memory_estimate(&self) -> u64 {
        let now = craft_proof::dictionary_generation();
        let table = lock(&self.shared.table);
        let mut seen: HashSet<&Path> = HashSet::new();
        let uncounted = table.entries.values().filter(|e| e.generation == now).filter_map(|e| match &e.state {
            State::Ready(source) => source.file().filter(|&file| seen.insert(file)).map(|_| e.bytes),
            _ => None,
        });
        uncounted.fold(craft_proof::memory_estimate(), u64::saturating_add)
    }
}

/// A number that moves when a change of folders, packs or registered pairs may change what a dictionary reads: what a kept finding is keyed by.
pub fn dictionary_generation() -> u64 {
    craft_proof::dictionary_generation()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reads `tag`'s dictionary, keeps the state and returns it.
fn read_into(shared: &Shared, tag: &Tag, folders: &Folders, offered: &HashSet<English>) -> State {
    // Read before the load: a change while it runs makes the state stale.
    let generation = craft_proof::dictionary_generation();
    let (state, bytes) = read(tag, folders, offered);
    let mut table = lock(&shared.table);
    if state == State::Loading
        && let Some(english) = English::of(tag)
    {
        table.wanted.insert(english);
    }
    table.entries.insert(tag.as_str().to_owned(), Entry { generation, state: state.clone(), bytes });
    drop(table);
    state
}

/// Reads on a thread of its own and wakes the host; where there is no thread, on this one.
fn spawn_read(shared: Arc<Shared>, tag: Tag, folders: Folders, offered: HashSet<English>) {
    let done = move |shared: &Shared, tag: &Tag| {
        read_into(shared, tag, &folders, &offered);
        let wake = lock(&shared.wake).clone();
        if let Some(wake) = wake {
            wake();
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    {
        let (thread_shared, thread_tag, thread_done) = (Arc::clone(&shared), tag.clone(), done.clone());
        let spawned = std::thread::Builder::new().name("proof-loader".to_owned()).spawn(move || thread_done(&thread_shared, &thread_tag));
        if spawned.is_ok() {
            return;
        }
    }
    done(&shared, &tag);
}

/// The state of `tag`, loading its dictionary, and the memory estimate of a file craft-proof does not count.
fn read(tag: &Tag, folders: &Folders, offered: &HashSet<English>) -> (State, u64) {
    let language = ProofLang::from_tag(Some(tag.as_str()));
    if English::of(tag).is_some_and(|english| offered.contains(&english) && !english.is_registered()) {
        return (State::Loading, 0);
    }
    if language == ProofLang::Other {
        return (State::Missing(tag.as_str().to_owned()), 0);
    }
    if let Some(name) = craft_proof::missing_dictionary(Some(tag.as_str())) {
        return match craft_proof::unreadable_dictionary(Some(tag.as_str())) {
            Some((_, _, reason)) => (State::Unreadable(reason), 0),
            None => (State::Missing(name.to_owned()), 0),
        };
    }
    let source = source_of(language, folders);
    let counted = matches!(language, ProofLang::Pack(_) | ProofLang::De | ProofLang::Bg);
    let bytes = match source.file() {
        Some(dic) if !counted => file_bytes(dic),
        _ => 0,
    };
    (State::Ready(source), bytes)
}

/// Where the ready dictionary of `language` comes from.
fn source_of(language: ProofLang, folders: &Folders) -> Source {
    if language.is_english() {
        return match craft_proof::english_source(language) {
            Some(EnglishSource::Embedded) => Source::Embedded,
            Some(EnglishSource::Hunspell(dic)) => in_folder(dic, folders),
            Some(EnglishSource::CoreList) => Source::WordList,
            _ => Source::Registered,
        };
    }
    let file = if matches!(language, ProofLang::Pack(_) | ProofLang::De | ProofLang::Bg) {
        craft_proof::pack_dictionary_file(language)
    } else {
        craft_proof::installed_dictionaries().into_iter().find(|(l, _)| *l == language).and_then(|(_, file)| file)
    };
    file.map_or(Source::Registered, |dic| in_folder(dic, folders))
}

/// The tier of the dictionary file `dic`.
fn in_folder(dic: PathBuf, folders: &Folders) -> Source {
    if folders.person.as_deref().is_some_and(|person| dic.parent() == Some(person)) {
        Source::Person(dic)
    } else if folders.shipped.as_deref().is_some_and(|shipped| dic.starts_with(shipped)) {
        Source::Shipped(dic)
    } else {
        Source::System(dic)
    }
}

/// Six bytes for each byte of the `.dic` and of the `.aff` beside it.
fn file_bytes(dic: &Path) -> u64 {
    let len = |path: &Path| std::fs::metadata(path).map_or(0, |m| m.len());
    len(dic).saturating_add(len(&dic.with_extension("aff"))).saturating_mul(BYTES_PER_FILE_BYTE)
}
