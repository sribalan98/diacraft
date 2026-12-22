//! My Shapes as a folder of the person's disk, written through `craft-atomic`.

mod my_shapes_options;

pub use my_shapes_options::MyShapesOptions;

use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use craft_atomic::WriteOptions;

use super::folder::{MyShapesPlace, MyShapesRule, my_shapes_dir};
use super::{KeptIn, MAX_LISTED, MemoryStore, MyShapesError, MyShapesFile, MyShapesName, MyShapesStore, order};

/// The most entries of the folder a listing looks at: a folder somebody filled with files is not read to its end.
const MAX_SCANNED: usize = 16_384;

/// My Shapes in a folder. The folder is made when a file is first written to it.
#[derive(Clone, Debug)]
pub struct DesktopStore {
    dir: PathBuf,
}

/// What opening My Shapes found, for the person and the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MyShapesReport {
    /// The folder, when there is one.
    pub dir: Option<PathBuf>,
    /// Why it is there, or why there is none, in words.
    pub rule: String,
    /// What to tell the person once: set only when My Shapes could not be given a folder where it was expected.
    pub notice: Option<String>,
}

impl DesktopStore {
    /// The store whose files are in `dir`.
    pub fn new(dir: PathBuf) -> DesktopStore {
        DesktopStore { dir }
    }

    /// The folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The path of a file: the folder and a name that has passed the rule, which holds no separator.
    fn path(&self, name: &MyShapesName) -> PathBuf {
        self.dir.join(name.as_str())
    }
}

impl MyShapesStore for DesktopStore {
    fn list(&self) -> Result<Vec<MyShapesFile>, MyShapesError> {
        let entries = match fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(failure("the My Shapes folder could not be listed", &e)),
        };
        let mut files = Vec::new();
        for entry in entries.take(MAX_SCANNED).flatten() {
            let Some(name) = entry.file_name().to_str().and_then(|text| MyShapesName::parse(text).ok()) else { continue };
            // A link, a folder and a device are no file of My Shapes: the entry's own kind is looked at, and a link is not followed.
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_file() {
                files.push(MyShapesFile { name, bytes: meta.len() });
            }
        }
        order(&mut files);
        files.truncate(MAX_LISTED);
        Ok(files)
    }

    fn read(&self, name: &MyShapesName, limit: u64) -> Result<Option<Vec<u8>>, MyShapesError> {
        let path = self.path(name);
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(failure("the file could not be looked at", &e)),
        };
        if !meta.is_file() {
            return Err(MyShapesError::Failed("this is not a file of My Shapes (a folder, a link or a device)".to_owned()));
        }
        if meta.len() > limit {
            return Err(MyShapesError::TooLarge { limit });
        }
        let opened = fs::File::open(&path).map_err(|e| failure("the file could not be opened", &e))?;
        let mut bytes = Vec::new();
        opened.take(limit.saturating_add(1)).read_to_end(&mut bytes).map_err(|e| failure("the file could not be read", &e))?;
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit { Err(MyShapesError::TooLarge { limit }) } else { Ok(Some(bytes)) }
    }

    fn write(&self, name: &MyShapesName, bytes: &[u8]) -> Result<(), MyShapesError> {
        fs::create_dir_all(&self.dir).map_err(|e| failure("the My Shapes folder could not be made", &e))?;
        crate::written(WriteOptions::default().atomic_write(&self.path(name), bytes)).map_err(|e| failure("the file could not be written", &e))
    }

    fn kept_in(&self) -> KeptIn {
        KeptIn::Folder
    }

    fn folder(&self) -> Option<&Path> {
        Some(&self.dir)
    }
}

/// Words for a disk error that name no path.
fn failure(what: &str, e: &std::io::Error) -> MyShapesError {
    MyShapesError::Failed(format!("{what} ({})", e.kind()))
}

/// Opens My Shapes as this process's environment names it: the folder `DIACRAFT_CONFIG_DIR` or portable mode name, else the Documents folder, and a store in memory under
/// `DIACRAFT_NO_PREFS`. The window, the command line and the MCP server open it the same way.
pub fn open_from_env() -> (Arc<dyn MyShapesStore>, MyShapesReport) {
    let location = crate::disk::location_for(&|key| std::env::var_os(key));
    open_desktop(&MyShapesOptions::new(location))
}

/// Opens My Shapes on the desktop by the rules: the folder, or a store in memory for the run where there is no folder. Never fails.
pub fn open_desktop(options: &MyShapesOptions) -> (Arc<dyn MyShapesStore>, MyShapesReport) {
    let MyShapesPlace { dir, rule } = my_shapes_dir(&options.location, &options.probe, options.documents.as_deref());
    let notice = (rule == MyShapesRule::NoDocumentsFolder).then(|| format!("My Shapes: {rule}"));
    let store: Arc<dyn MyShapesStore> = match &dir {
        Some(folder) => Arc::new(DesktopStore::new(folder.clone())),
        None => Arc::new(MemoryStore::new()),
    };
    (store, MyShapesReport { dir, rule: rule.to_string(), notice })
}
