//! The files beside `config.toml`: custom dictionaries and AutoCorrect lists, their names, and the host that keeps them.
//!
//! **On the desktop** they are files of the config folder: `proofing/dictionaries/<name>.dic` and `proofing/autocorrect/<language>.tsv`. **In the browser** each is a `localStorage` key.
//! **With no profile** (`DIACRAFT_NO_PREFS`, an empty `DIACRAFT_CONFIG_DIR`, a test) they are kept in memory for the run. The rest of the engine sees one thing, a [`FileHost`], and
//! names a file by a [`FileName`], which is a plain name in a folder of the kind and nothing else: the names come from `config.toml` and from commands, which are hostile.

mod file_kind;
mod file_name;
mod prefs_error;

pub use file_kind::FileKind;
pub use file_name::{FileName, MAX_STEM_CHARS};
pub use prefs_error::PrefsError;

/// What a [`FileHost::update`] makes of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Leave the file as it is: nothing is written.
    Keep,
    /// The file becomes these bytes.
    Write(Vec<u8>),
    /// The file is removed.
    Remove,
}

/// Where the settings keep their files. Every call returns at once; a host that has no thread or lock has none to wait for.
pub trait FileHost: Send + Sync {
    /// The bytes of `file`, `None` when there is no such file. A file of more than `limit` bytes is refused, not cut.
    fn read(&self, file: &FileName, limit: usize) -> Result<Option<Vec<u8>>, PrefsError>;

    /// Writes `file` whole: all of it or none of it.
    fn write(&self, file: &FileName, bytes: &[u8]) -> Result<(), PrefsError>;

    /// Removes `file`. Whether there was one.
    fn remove(&self, file: &FileName) -> Result<bool, PrefsError>;

    /// The files of `kind` there are, by name.
    fn list(&self, kind: FileKind) -> Result<Vec<FileName>, PrefsError>;

    /// Reads `file`, lets `change` decide what it becomes and does that: **one step**, so that a host that can lock holds the lock from the read to the write and two programs'
    /// changes of one file are both made. A `change` that fails changes nothing.
    fn update(&self, file: &FileName, change: &mut dyn FnMut(Option<Vec<u8>>) -> Result<Edit, PrefsError>) -> Result<(), PrefsError> {
        let old = self.read(file, file.kind().max_bytes())?;
        apply(self, file, change(old)?)
    }
}

/// Does `edit` to `file` on `host`: a file past its kind's cap is refused.
pub(super) fn apply<H: FileHost + ?Sized>(host: &H, file: &FileName, edit: Edit) -> Result<(), PrefsError> {
    match edit {
        Edit::Keep => Ok(()),
        Edit::Write(bytes) if bytes.len() > file.kind().max_bytes() => {
            Err(PrefsError::Refused(format!("the {} would be more than {} bytes", file.kind().what(), file.kind().max_bytes())))
        }
        Edit::Write(bytes) => host.write(file, &bytes),
        Edit::Remove => host.remove(file).map(|_| ()),
    }
}
