//! Reading a file from disk into memory, bounded, and the file a document was opened from ([`OpenFile`]): the one place this crate meets the file
//! system, for `file.open` and the CLI's `oracle`. A path is hostile as the file at its end is ([`read_file`]), and no message holds the path or the
//! system's own text, which carries it.
//!
//! **With automation roots in force** ([`crate::file_access`]) every function here that is given a path asks first whether the roots let it be read
//! or written, and reads and writes **the real path** that answer gives; with none in force the path is used as it is given (`docs/mcp.md` "Keeping
//! files to the folders you grant"). **Where there is no file system (the browser) the file is in memory** ([`crate::memfs`]): every function that
//! meets the disk meets the store instead, with the same answers and refusals (`docs/web-app.md` "Files in the browser").

mod content_stamp;
mod drawio_image;
mod excalidraw_export;
mod file_error;
mod file_format;
mod file_stamp;
mod save_error;

pub use drawio_image::DrawioImage;

pub use excalidraw_export::ExcalidrawExport;

pub use file_format::FileFormat;

pub use content_stamp::ContentStamp;

pub use save_error::{SaveError, save_file, save_target, write_target};

pub use file_stamp::FileStamp;

pub use file_error::FileError;

use crate::memory::Hold;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::stamp::Stamp;
use diacraft_mxfile::write_file::FileLimits;

use crate::nativefile::NativeState;
use crate::odgfile::OdgState;

/// Bytes a package file may hold beyond what its parts may inflate to (`Limits::default().opc.max_package_bytes`): the container's own overhead.
const FILE_SLACK: u64 = 64 * 1024 * 1024;

thread_local! {
    /// How many files a save has made in memory in this thread: the count of the writer's runs, which a test holds a save and a dry run to (one each).
    static SAVES_MADE: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

thread_local! {
    /// The caps the draw.io writer is held to in this thread, when a test holds them small: `None` is the writer's own.
    static DRAWIO_CAPS: std::cell::Cell<Option<FileLimits>> = const { std::cell::Cell::new(None) };
}

thread_local! {
    /// The budgets a scene is written within in this thread, when a test holds them small: `None` is the reader's own.
    static SCENE_LIMITS: std::cell::RefCell<Option<diacraft_scenejson::Limits>> = const { std::cell::RefCell::new(None) };
}

/// The extensions of the draw.io files DiaCraft writes, as a list of types names them (the command line's; W-R1).
pub const DRAWIO_SAVE_TYPES: [&str; 1] = ["drawio"];

/// The other name of a `.drawio` file: taken where it is typed, and listed nowhere (W-R1).
pub const DRAWIO_OTHER_TYPE: &str = "dio";

/// The type of an Excalidraw scene, as a list of types names it: the one of the three forms of [`ExcalidrawExport`] that is a drawing's own file and not a copy.
pub(crate) const EXCALIDRAW_SAVE_TYPE: &str = "excalidraw";

/// Why a file of the program's own (a pre-built stencil file) was not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OwnFileError {
    /// The folder is not there, or is no folder.
    NoFolder,
    /// The folder holds no file of that name.
    NoFile,
    /// The file is not as long as it should be.
    WrongSize,
    /// Anything else, such as a folder or a pipe in the file's place.
    Failed(FileError),
}

/// What a drawing whose own file is an Excalidraw scene keeps beside the path. The scene holds one page of it, and no byte of the file is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneState {
    /// The `ID` of the page that the Save As wrote, which every save into the file writes again: the first page when it is gone.
    pub page: u32,
    /// Whether the drawing, as it was saved, had a page that the file does not hold: it then stays unsaved, so that closing it asks.
    pub lacks_pages: bool,
}

/// What a drawing whose own file is a draw.io file keeps beside the path: the form it was written in, which `file.save` writes again. **No byte of the file is kept** (NP10): each
/// save writes it whole from the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawioState {
    /// The compressed form (W-R4).
    pub compressed: bool,
    /// The picture the file is inside, when it is one (W-R14).
    pub image: Option<DrawioImage>,
}

/// The file a document was opened from: its path as the client gave it, and its bytes as they were read, shared.
///
/// The reader of a file (`diacraft_vsdx::read`) puts into the model what the model has slots for and counts the rest in its report; the
/// rest is not lost, because it is here. M3's writer patches the original parts and keeps every part it does not edit, and it takes them
/// from these bytes: the session holds the one copy behind an `Arc`, the undo history and every snapshot share it, and no inflated part is
/// held beside it. The cost is the size of the file while it is open, which `file.open` caps at the container's own limit and the
/// overhead of the container (1 GiB and 64 MiB).
#[derive(Clone)]
pub struct OpenFile {
    path: PathBuf,
    bytes: Arc<Vec<u8>>,
    /// How the file looked on the disk when it was read or written, or `None` when that is not known.
    stamp: Option<FileStamp>,
    /// The file the path led to when the drawing was opened or saved, when the path is a link: a save writes that file, though the link may lead
    /// elsewhere by then. `None` when the path is the file itself.
    target: Option<PathBuf>,
    /// Whether the file has a path of its own: `false` for bytes with no path ([`OpenFile::from_template`]: no command makes such a file, since a new drawing keeps no file's bytes, NP10),
    /// whose drawing is saved to no file but one it is given.
    named: bool,
    /// What a drawing that came from an `.odg` keeps beside the bytes: the index that maps each shape of the model to its element in them, and the
    /// shapes the saves flattened. `None` for a VSDX file and for a template. Held behind `Arc`s: the session clones its state for every command.
    odg: Option<OdgState>,
    /// What a drawing that came from (or was last saved as) a `.diacraft` file keeps beside the bytes: its kind, and what the next save copies from the package as it was
    /// read or written (`nativefile`). `None` for any other file.
    native: Option<NativeState>,
    /// What a drawing whose own file is a draw.io file keeps beside the path ([`DrawioState`]): `None` for any other file. Such a file keeps no bytes.
    drawio: Option<DrawioState>,
    /// What a drawing whose own file is an Excalidraw scene keeps beside the path ([`SceneState`]): `None` for any other file. Such a file keeps no bytes.
    scene: Option<SceneState>,
    /// The stamp of the model's content as it was when the drawing was read from a foreign file (a VSDX one or an `.odg` package), or as a `.diacraft` file says it ([`ContentStamp`]): **pending**
    /// for a VSDX file or an `.odg` until something needs it (the pass that makes it is not made at the open), known for a `.diacraft` file, none for any other.
    content_stamp: ContentStamp,
    /// The extension of the type the file was read as (or was last saved as), by what the package is and not by what the file is called: `vsdx`, `vssx`,
    /// `odg` and so on. `None` for a drawing that has no file of a type yet (a new drawing, one made from a template). What Save As offers and gives a name
    /// typed with no extension (an `.odg` called `a.vsdx` is offered the `.odg` kinds, not the VSDX kinds, which the engine refuses for it).
    extension: Option<&'static str>,
    /// What the model of the drawing took of the memory when the file was read (`Stats::memory_bytes` of the reader, and for an `.odg` the read's own estimate of the model):
    /// what a read of another file must leave room for beside the bytes ([`OpenFile::held_bytes`]). What the drawing has grown by since is not in it.
    model_bytes: u64,
    /// The file's bytes and the model, held in the process's ledger for as long as the file is the drawing's (shared by every clone of the file: the session clones its state for each
    /// command, and the bytes are one): [`crate::memory::Hold`].
    hold: Arc<Hold>,
    /// What the Save As that wrote this VSDX file from the model, or the saves into it since, were asked to leave out (`drop_macros`, `drop_objects`): the file lacks it, the drawing keeps it, and every
    /// save into the file leaves it out again, as the Save As did. Nothing for a file read from the disk, and for a file of another format (an `.odg` has its own, `OdgState`).
    asked: crate::across::Options,
    /// The files of the objects that the save which wrote this VSDX file from the model wrote as embeddings, by the name the drawing has them (`diacraft_vsdx::Written::natively`): the file
    /// holds each object once, as an embedding, and the drawing keeps the part the embedding was written from. A save into the file is given the drawing without them (`across::natively`).
    natively: Arc<[Arc<str>]>,
    /// Whether this session wrote the file (a save into it, or the Save As that made it), and did not read it from the disk: a Save of the drawing with no edit since is then no edit
    /// and writes the bytes the last save wrote, the bookkeeping that save wrote included (`diacraft_vsdx::WriteOptions::resave_unedited`).
    written_here: bool,
}

impl OpenFile {
    /// The file at `path` whose bytes are `bytes`.
    pub fn new(path: &Path, bytes: Vec<u8>) -> OpenFile {
        let hold = Arc::new(Hold::new(u64::try_from(bytes.len()).unwrap_or(u64::MAX)));
        OpenFile {
            path: path.to_path_buf(),
            bytes: Arc::new(bytes),
            stamp: None,
            target: None,
            named: true,
            odg: None,
            native: None,
            drawio: None,
            scene: None,
            content_stamp: ContentStamp::none(),
            extension: None,
            model_bytes: 0,
            hold,
            asked: crate::across::Options::default(),
            natively: Arc::default(),
            written_here: false,
        }
    }

    /// This file, whose model took `bytes` of memory when it was read.
    #[must_use]
    pub fn with_model_bytes(mut self, bytes: u64) -> OpenFile {
        self.model_bytes = bytes;
        self.hold.set(u64::try_from(self.bytes.len()).unwrap_or(u64::MAX).saturating_add(bytes));
        self
    }

    /// What the model took of the memory when the file was read.
    pub fn model_bytes(&self) -> u64 {
        self.model_bytes
    }

    /// What the session holds for this file while it is open: the file's bytes and the model made from them.
    pub fn held_bytes(&self) -> u64 {
        self.hold.bytes()
    }

    /// The bytes of a package that a drawing with no file yet stands on: they have no path, and `path()` is empty. **No command makes one**: a new drawing, from a
    /// template or not, keeps no file's bytes (NP10), and what it was made from is its model. It remains for the `.odg` drawings' tests of a first save.
    pub fn from_template(bytes: Vec<u8>) -> OpenFile {
        let hold = Arc::new(Hold::new(u64::try_from(bytes.len()).unwrap_or(u64::MAX)));
        OpenFile {
            path: PathBuf::new(),
            bytes: Arc::new(bytes),
            stamp: None,
            target: None,
            named: false,
            odg: None,
            native: None,
            drawio: None,
            scene: None,
            content_stamp: ContentStamp::none(),
            extension: None,
            model_bytes: 0,
            hold,
            asked: crate::across::Options::default(),
            natively: Arc::default(),
            written_here: false,
        }
    }

    /// This file, written without what `asked` leaves out (see [`OpenFile::asked`]).
    #[must_use]
    pub(crate) fn with_asked(mut self, asked: crate::across::Options) -> OpenFile {
        self.asked = asked;
        self
    }

    /// What the file was written without, at the choice of the Save As that made it: every save into it leaves that out too.
    pub(crate) fn asked(&self) -> crate::across::Options {
        self.asked
    }

    /// This file, whose objects the names given were written as embeddings from (see [`OpenFile::natively`]).
    #[must_use]
    pub(crate) fn with_natively(mut self, names: Arc<[Arc<str>]>) -> OpenFile {
        self.natively = names;
        self
    }

    /// The parts of the drawing that the file holds as embeddings of objects and not as parts that ride: empty for a file read from the disk, which is what it reads as.
    pub(crate) fn natively(&self) -> &Arc<[Arc<str>]> {
        &self.natively
    }

    /// This file, which this session wrote (see [`OpenFile::written_here`]).
    #[must_use]
    pub(crate) fn with_written_here(mut self) -> OpenFile {
        self.written_here = true;
        self
    }

    /// Whether this session wrote the file, rather than read it from the disk: `false` for a file opened, which its first Save may give DiaCraft's name.
    pub(crate) fn written_here(&self) -> bool {
        self.written_here
    }

    /// This file, an `.odg` whose shapes are where `state` says they are in its bytes.
    #[must_use]
    pub(crate) fn with_odg(mut self, state: OdgState) -> OpenFile {
        self.odg = Some(state);
        self
    }

    /// What the drawing keeps of the `.odg` it came from, or `None` when it is not one.
    pub fn odg(&self) -> Option<&OdgState> {
        self.odg.as_ref()
    }

    /// This file, a `.diacraft` package whose kind and copied-from state are `state`.
    #[must_use]
    pub(crate) fn with_native(mut self, state: NativeState) -> OpenFile {
        self.native = Some(state);
        self
    }

    /// What a drawing keeps of the `.diacraft` file it came from or was last saved as, or `None` when it is not one.
    pub fn native(&self) -> Option<&NativeState> {
        self.native.as_ref()
    }

    /// This file, with the content stamp of its model as the file says it (a `.diacraft` file's `state.xml`): known, or none when the file has none ([`ContentStamp`]).
    #[must_use]
    pub(crate) fn with_content_stamp(mut self, stamp: Option<Stamp>) -> OpenFile {
        self.content_stamp = ContentStamp::known(stamp);
        self
    }

    /// This file, a VSDX file read as a foreign file, whose content stamp is **pending**: the fingerprint of the model as it was read is made when something needs it, from
    /// the document the drawing was read as (which the session gives the stamp to keep when it opens the file, [`ContentStamp::keep`]), and neither at the open nor at a save.
    #[must_use]
    pub(crate) fn with_pending_content_stamp(mut self) -> OpenFile {
        self.content_stamp = ContentStamp::pending();
        self
    }

    /// This file, with the content stamp of the file it replaces (a save carries it: the stamp is the drawing's, not the file's).
    #[must_use]
    pub(crate) fn with_content_stamp_cell(mut self, stamp: ContentStamp) -> OpenFile {
        self.content_stamp = stamp;
        self
    }

    /// The content stamp of the file, as it stands: pending, known or none. The session resolves a pending one (`Session::content_stamp`).
    pub(crate) fn content_stamp_cell(&self) -> &ContentStamp {
        &self.content_stamp
    }

    /// The stamp of the drawing's content **as it was when it was read from a foreign file** (a VSDX one or an `.odg`), kept through every save (4.4: a model writer writes the file's own
    /// bookkeeping while the content's stamp is this one), or as a `.diacraft` file says it; **`None` while it is pending**, and for a drawing that never came from a foreign file and a
    /// file whose model could not be fingerprinted.
    pub fn content_stamp(&self) -> Option<Stamp> {
        self.content_stamp.value()
    }

    /// This file, a draw.io file that a Save As wrote in the form `state` says. The file keeps no bytes.
    #[must_use]
    pub(crate) fn with_drawio(mut self, state: DrawioState) -> OpenFile {
        self.drawio = Some(state);
        self
    }

    /// What a drawing keeps of the draw.io file a Save As made its own, or `None` when it is not one.
    pub fn drawio(&self) -> Option<DrawioState> {
        self.drawio
    }

    /// This file, an Excalidraw scene that a Save As wrote as `state` says. The file keeps no bytes.
    #[must_use]
    pub(crate) fn with_scene(mut self, state: SceneState) -> OpenFile {
        self.scene = Some(state);
        self
    }

    /// What a drawing keeps of the scene a Save As made its own, or `None` when its file is no scene.
    pub fn scene(&self) -> Option<SceneState> {
        self.scene
    }

    /// Whether the file holds less than the drawing had when it was saved: a page of it is in no file, so the drawing is not saved whatever was edited since.
    pub(crate) fn lacks_pages(&self) -> bool {
        self.scene.is_some_and(|scene| scene.lacks_pages)
    }

    /// The format of the file: `.diacraft` when it holds the state of one, `.odg` for an OpenDocument drawing, `.drawio` for a draw.io file and VSDX for a file of one that
    /// has a path of its own. **`None` for bytes with no path** ([`OpenFile::from_template`]): the drawing has no file yet, whatever the bytes are.
    pub fn format(&self) -> Option<FileFormat> {
        if self.native.is_some() {
            Some(FileFormat::Diacraft)
        } else if self.odg.is_some() {
            Some(FileFormat::Odg)
        } else if self.drawio.is_some() {
            Some(FileFormat::Drawio)
        } else if self.scene.is_some() {
            Some(FileFormat::Excalidraw)
        } else if self.named {
            Some(FileFormat::Vsdx)
        } else {
            None
        }
    }

    /// Whether the drawing is a stencil: a `.diacraft-stencil`, or a VSDX stencil type.
    pub fn is_stencil(&self) -> bool {
        match &self.native {
            Some(native) => native.kind() == diacraft_native::Kind::Stencil,
            None => self.extension.is_some_and(|e| e == "vssx" || e == "vssm"),
        }
    }

    /// This file, read as the type whose extension is `extension` (see [`OpenFile::extension`]).
    #[must_use]
    pub fn with_extension(mut self, extension: Option<&'static str>) -> OpenFile {
        self.extension = extension;
        self
    }

    /// The extension of the type the drawing was read as or last saved as: `odg` for a drawing that came from an `.odg`, `drawio` or `dio` for one saved as a draw.io file (`drawio.svg`
    /// or `drawio.png` for one saved inside a picture), else the VSDX type's.
    /// `None` when the drawing has no file of a type (the window gives a new drawing `.diacraft`, its default).
    pub fn extension(&self) -> Option<&'static str> {
        if let Some(native) = &self.native {
            Some(native.extension())
        } else if self.odg.is_some() {
            // An OpenDocument file is `odg` unless it was read as, or saved as, a drawing template (`otg`).
            self.extension.filter(|extension| *extension == "otg").or(Some("odg"))
        } else if let Some(state) = self.drawio {
            match state.image {
                Some(image) => Some(image.extension()),
                None => self.extension.filter(|extension| *extension == DRAWIO_OTHER_TYPE).or(Some("drawio")),
            }
        } else if self.scene.is_some() {
            Some(EXCALIDRAW_SAVE_TYPE)
        } else {
            self.extension
        }
    }

    /// Whether the drawing came from a **flat** OpenDocument file (`.fodg`: one XML document), told from the file's own bytes as `file.open` told
    /// it, so that what the file is called decides nothing. A drawing opened from one is read like any other and is saved **by Save alone, back as a flat file**: not by Save As, and not as an `.odg` or another type (turning a flat document into a package is not written yet).
    pub fn is_flat(&self) -> bool {
        self.odg.is_some() && diacraft_odg::Form::of(&self.bytes) == diacraft_odg::Form::Flat
    }

    /// Whether the file has a path of its own. `false` only for [`OpenFile::from_template`]: the drawing it holds the bytes of has no file yet.
    pub fn is_named(&self) -> bool {
        self.named
    }

    /// This file, as it looked on the disk when it was read or written.
    #[must_use]
    pub(crate) fn with_stamp(mut self, stamp: Option<FileStamp>) -> OpenFile {
        self.stamp = stamp;
        self
    }

    /// This file, with the file its path led to when it was read or written (the path is a link).
    #[must_use]
    pub fn with_target(mut self, target: Option<PathBuf>) -> OpenFile {
        self.target = target;
        self
    }

    /// The path the client opened it by.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The file a save writes: the file the path led to when the drawing was opened or last saved if the path is a link, else the path.
    pub fn target(&self) -> &Path {
        self.target.as_deref().unwrap_or(&self.path)
    }

    /// How the file looked on the disk when it was read or written.
    pub fn stamp(&self) -> Option<FileStamp> {
        self.stamp
    }

    /// The bytes of the file as they were read.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The bytes behind their `Arc`, for a holder that outlives the session's borrow.
    pub fn shared(&self) -> Arc<Vec<u8>> {
        Arc::clone(&self.bytes)
    }
}

impl fmt::Debug for OpenFile {
    /// The path and the size, not the bytes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OpenFile").field("path", &self.path).field("bytes", &self.bytes.len()).finish()
    }
}

fn classify(error: &std::io::Error) -> FileError {
    match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::InvalidInput => FileError::NotFound,
        std::io::ErrorKind::PermissionDenied => FileError::Denied,
        std::io::ErrorKind::OutOfMemory => FileError::OutOfMemory,
        _ => FileError::Failed,
    }
}

/// Opens `path` for reading without waiting for a writer, where the system can.
fn open_without_waiting(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    options.open(path)
}

/// The most bytes a package file (a drawing, a stencil, a template) may be for the reader whose limits are `limits`: what its parts may inflate to
/// and the container's own overhead. `file.open` and `stencil.open` read with this cap, through the one reader below.
pub fn package_file_cap(limits: &diacraft_vsdx::Limits) -> u64 {
    limits.opc.max_package_bytes.saturating_add(FILE_SLACK)
}

/// The bytes of the regular file at `path`, which must be at most `max_bytes`.
///
/// The path is looked at first (`metadata`: a link is followed, so a link to a regular file is read and a link to a folder is not), and a folder, a
/// device, a pipe and a file that is not there are refused before a byte is read. The file is opened without waiting (`O_NONBLOCK` where the system
/// has it), and what was opened is looked at again, so that the answer is about the file that is read and not about the one the path named a moment
/// before, and a path swapped for a pipe in between does not block the caller. A file larger than the cap is refused from its size and again from the
/// bytes that really came (it may grow while it is read), and the buffer is reserved with `try_reserve`, so a size that cannot be had is an error and
/// not an abort.
pub fn read_file(path: &Path, max_bytes: u64) -> Result<Vec<u8>, FileError> {
    read_file_stamped(path, max_bytes).map(|(bytes, _)| bytes)
}

/// The first bytes, at most `most`, of the regular file at `path`: what a look at a file's kind reads ([`crate::drop_kind()`]). A file in memory stays, whatever it is read as.
pub(crate) fn read_head(path: &Path, most: usize) -> Result<Vec<u8>, FileError> {
    if crate::memfs::active() {
        return crate::memfs::head(path, most);
    }
    let real = readable(path)?;
    let meta = std::fs::metadata(&real).map_err(|e| classify(&e))?;
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    let file = open_without_waiting(&real).map_err(|e| classify(&e))?;
    crate::file_access::verify_opened(&file, &real, crate::file_access::Access::Read).map_err(FileError::Refused)?;
    if !file.metadata().map_err(|e| classify(&e))?.is_file() {
        return Err(FileError::NotAFile);
    }
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(most).map_err(|_| FileError::OutOfMemory)?;
    file.take(most as u64).read_to_end(&mut bytes).map_err(|e| classify(&e))?;
    Ok(bytes)
}

/// The size of the regular file at `path`, from a look at the path (a link is followed): the answer before any byte is read, so that a read that must hold the room for a file can refuse one that
/// cannot fit from its size, and a path that names nothing, a folder or a device is refused at once.
pub fn file_len(path: &Path) -> Result<u64, FileError> {
    if crate::memfs::active() {
        return crate::memfs::len(path).ok_or(FileError::NotFound);
    }
    let real = readable(path)?;
    let meta = std::fs::metadata(real).map_err(|e| classify(&e))?;
    if meta.is_file() { Ok(meta.len()) } else { Err(FileError::NotAFile) }
}

/// How the regular file at `path` looks now (its size and modified time), from a look at the path as [`file_len`] makes it: a link is followed, the automation roots are asked, and a path that
/// names nothing, a folder or a device is refused, **without opening anything**. A stencil that was read from the file is taken again when this is what it looked like then.
pub(crate) fn file_stamp(path: &Path) -> Result<FileStamp, FileError> {
    if crate::memfs::active() {
        return crate::memfs::stamp(path).ok_or(FileError::NotFound);
    }
    let real = readable(path)?;
    let meta = std::fs::metadata(real).map_err(|e| classify(&e))?;
    if meta.is_file() { Ok(FileStamp::of(&meta)) } else { Err(FileError::NotAFile) }
}

/// The path to read `path` by: as it is given when no automation roots are in force, and the real path inside a read root when they are (`file_access`), or why it may not be read.
pub(crate) fn readable(path: &Path) -> Result<PathBuf, FileError> {
    crate::file_access::allow(path, crate::file_access::Access::Read).map_err(FileError::Refused)
}

/// [`read_file`], and the [`FileStamp`] of the file that was read, taken from what was opened.
pub fn read_file_stamped(path: &Path, max_bytes: u64) -> Result<(Vec<u8>, FileStamp), FileError> {
    read_stamped(path, max_bytes, "")
}

/// [`read_file_stamped`] for a file whose name may say which importer takes it, as Open and the command line's export read a drawing: such a file is held to the most its reader takes, when its
/// first bytes are no other reader's ([`crate::import::file_limit`]).
pub fn read_drawing_stamped(path: &Path, max_bytes: u64) -> Result<(Vec<u8>, FileStamp), FileError> {
    read_stamped(path, max_bytes, path.to_str().unwrap_or_default())
}

/// The most bytes of the file called `name` that starts with `head`, never more than `max_bytes`.
fn drawing_cap(name: &str, head: &[u8], max_bytes: u64) -> u64 {
    crate::import::file_limit(name, head).map_or(max_bytes, |limit| limit.min(max_bytes))
}

fn read_stamped(path: &Path, max_bytes: u64, name: &str) -> Result<(Vec<u8>, FileStamp), FileError> {
    if crate::memfs::active() {
        let head = crate::memfs::head(path, crate::import::probe_length(name, file_len(path)?))?;
        return crate::memfs::read(path, drawing_cap(name, &head, max_bytes));
    }
    let real = readable(path)?;
    let meta = std::fs::metadata(&real).map_err(|e| classify(&e))?;
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    read_opened_stamped(&real, max_bytes, name)
}

/// The bytes of the file `name` in `dir`, a folder of the program's own files, which must be exactly `bytes` long: the size is looked at before a byte is read, and again after.
///
/// **No person names this path**, so the automation roots are not asked (they hold what a caller of the control channel names, and a caller names neither the folder nor the file). `name` is one
/// file name, never a path. The file is opened without waiting, and what was opened is looked at again.
pub(crate) fn read_own_file(dir: &Path, name: &str, bytes: u64) -> Result<Vec<u8>, OwnFileError> {
    if !dir.is_dir() {
        return Err(OwnFileError::NoFolder);
    }
    let mut parts = Path::new(name).components();
    if !matches!((parts.next(), parts.next()), (Some(std::path::Component::Normal(_)), None)) {
        return Err(OwnFileError::NoFile);
    }
    let path = dir.join(name);
    let failed = |error: std::io::Error| match error.kind() {
        std::io::ErrorKind::NotFound => OwnFileError::NoFile,
        _ => OwnFileError::Failed(classify(&error)),
    };
    let look = |meta: std::fs::Metadata| match (meta.is_file(), meta.len() == bytes) {
        (false, _) => Err(OwnFileError::Failed(FileError::NotAFile)),
        (true, false) => Err(OwnFileError::WrongSize),
        (true, true) => Ok(()),
    };
    look(std::fs::metadata(&path).map_err(failed)?)?;
    let file = open_without_waiting(&path).map_err(failed)?;
    look(file.metadata().map_err(failed)?)?;
    let wanted = usize::try_from(bytes).map_err(|_| OwnFileError::Failed(FileError::OutOfMemory))?;
    let mut found = Vec::new();
    // One byte more than the size tells a file that grew while it was read.
    found.try_reserve_exact(wanted.saturating_add(1)).map_err(|_| OwnFileError::Failed(FileError::OutOfMemory))?;
    file.take(bytes.saturating_add(1)).read_to_end(&mut found).map_err(failed)?;
    if found.len() != wanted {
        return Err(OwnFileError::WrongSize);
    }
    Ok(found)
}

fn read_opened_stamped(path: &Path, max_bytes: u64, name: &str) -> Result<(Vec<u8>, FileStamp), FileError> {
    let file = open_without_waiting(path).map_err(|e| classify(&e))?;
    // Roots in force: what was opened is looked at before a byte of it is read, so a link put in the checked path's place meanwhile is refused (`file_access::verify_opened`).
    crate::file_access::verify_opened(&file, path, crate::file_access::Access::Read).map_err(FileError::Refused)?;
    let meta = file.metadata().map_err(|e| classify(&e))?;
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    if meta.len() > max_bytes {
        return Err(FileError::TooLarge { limit: max_bytes });
    }
    // Taken before the bytes are: a file that changes while it is read then differs from its stamp, and the next save asks.
    let stamp = FileStamp::of(&meta);
    read_within(file, meta.len(), max_bytes, name).map(|bytes| (bytes, stamp))
}

/// Reads `file`, `size` bytes long and called `name`, whole when it holds no more than it may. The first bytes that say how much that is are kept and the rest is read after them from the same
/// file, so that one put in its place meanwhile cannot have another's cap.
fn read_within(mut file: impl Read, size: u64, max_bytes: u64, name: &str) -> Result<Vec<u8>, FileError> {
    let mut bytes = Vec::new();
    let probe = crate::import::probe_length(name, size);
    bytes.try_reserve_exact(probe).map_err(|_| FileError::OutOfMemory)?;
    file.by_ref().take(probe as u64).read_to_end(&mut bytes).map_err(|e| classify(&e))?;
    let max_bytes = drawing_cap(name, &bytes, max_bytes);
    let too_large = FileError::TooLarge { limit: max_bytes };
    if size > max_bytes {
        return Err(too_large);
    }
    let Ok(wanted) = usize::try_from(size) else { return Err(too_large) };
    bytes.try_reserve_exact(wanted.saturating_sub(bytes.len())).map_err(|_| FileError::OutOfMemory)?;
    // One byte past the cap tells a file that grew while it was read.
    file.take(max_bytes.saturating_sub(bytes.len() as u64).saturating_add(1)).read_to_end(&mut bytes).map_err(|e| classify(&e))?;
    if bytes.len() as u64 > max_bytes {
        return Err(too_large);
    }
    Ok(bytes)
}

/// Where the link at `path` leads, resolved now; `None` when `path` is not a link (or leads nowhere).
pub(crate) fn resolved_link(path: &Path) -> Option<PathBuf> {
    // A file in memory is no link.
    if crate::memfs::active() {
        return None;
    }
    std::fs::symlink_metadata(path).ok().filter(|meta| meta.file_type().is_symlink())?;
    std::fs::canonicalize(path).ok()
}

/// Counts a file made in memory by a save or by `file.check_compatibility` (`cmd::file::Made`).
pub(crate) fn note_save_made() {
    SAVES_MADE.with(|made| made.set(made.get().saturating_add(1)));
}

/// The caps the draw.io writer is held to in the calling thread: its own, unless a test holds others (`seams::with_drawio_caps`).
pub(crate) fn drawio_caps() -> FileLimits {
    DRAWIO_CAPS.with(std::cell::Cell::get).unwrap_or_default()
}

/// The budgets a scene is written within: those the scene reader opens a file within, unless a test holds others (`seams::with_scene_limits`).
pub(crate) fn scene_limits() -> diacraft_scenejson::Limits {
    SCENE_LIMITS.with(|held| held.borrow().clone()).unwrap_or_default()
}

/// The extension of a draw.io file that `extension` (without its dot) names, in any case: `drawio` or `dio`; `None` for any other.
pub(crate) fn drawio_extension(extension: &str) -> Option<&'static str> {
    DRAWIO_SAVE_TYPES.into_iter().chain([DRAWIO_OTHER_TYPE]).find(|name| name.eq_ignore_ascii_case(extension))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/file/fixtures.rs"]
mod fixtures;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/file/seams.rs"]
pub mod seams;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/file/tests.rs"]
mod tests;
