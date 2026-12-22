//! The place a file of My Shapes has among the files a session reads: no path of the disk, but a name the session's store answers for.
//!
//! The file commands (`stencil.open`, `stencil.edit`, `stencil.save`, `stencil.save_as`) name a file by its path, so a stencil that came from My Shapes stands on `my-shapes:/<name>`. The one read of a
//! file (`load_for_read`) and the one write of a save (`Made::commit`) ask the session's store whenever a path is such a place, so that the folder, the browser's storage and the memory store serve
//! the same commands and no other code knows the difference.

use std::path::{Path, PathBuf};

use diacraft_prefs::MyShapesName;

use crate::Session;
use crate::error::{Result, bad};
use crate::file::FileStamp;
use crate::file_access::{self, Access, Refusal};

/// What the place of a file of My Shapes begins with.
const ROOT: &str = "my-shapes:";

/// The place the file `name` of My Shapes has.
pub(crate) fn path_of(name: &MyShapesName) -> PathBuf {
    Path::new(ROOT).join(name.as_str())
}

/// The file of My Shapes that `path` is the place of, or `None` for a path of the disk.
pub(crate) fn name_of(path: &Path) -> Option<MyShapesName> {
    let rest = path.strip_prefix(ROOT).ok()?;
    MyShapesName::parse(rest.to_str()?).ok()
}

/// How the file `name` of `bytes` bytes looks: a file of a folder store by its size and time, as a file of the disk does, and a file of any other store by its size alone.
pub(crate) fn stamp(s: &Session, name: &MyShapesName, bytes: u64) -> FileStamp {
    s.my_shapes_store().folder().and_then(|dir| FileStamp::of_path(&dir.join(name.as_str()))).unwrap_or_else(|| FileStamp::sized(bytes))
}

/// [`stamp`] of the file the store holds now, `None` where it holds none: what a save compares with the file as it was opened.
pub(crate) fn stamp_now(s: &Session, name: &MyShapesName) -> Option<FileStamp> {
    let store = s.my_shapes_store();
    if let Some(dir) = store.folder() {
        return FileStamp::of_path(&dir.join(name.as_str()));
    }
    store.list().ok()?.iter().find(|file| file.name == *name).map(|file| FileStamp::sized(file.bytes))
}

/// A file name a command was given as it is, with its type: the words of the rule when it is none.
pub(crate) fn exact(text: &str, cmd: &str) -> Result<MyShapesName> {
    MyShapesName::parse(text).map_err(|e| bad(cmd, e.to_string()))
}

/// A name a command was given to make a stencil by: DiaCraft's own type is added where it says none.
pub(crate) fn making(text: &str, cmd: &str) -> Result<MyShapesName> {
    MyShapesName::with_default_type(text).map_err(|e| bad(cmd, e.to_string()))
}

/// Whether the folders automation may reach let the session's store be reached for `access`: a store that is a folder of the disk is judged as any path is (**the folders a person granted**: `file_access`),
/// the file `name` for a read or a write, and the folder itself for a listing (`name` `None`). A store in memory or in the browser's storage is no place of the disk and is never refused. With no roots
/// in force a program is refused a folder on a network share or in the device space, and every other folder passes.
///
/// # Errors
/// The refusal, in the words `file_access` gives it: they name the rule and the flag that grants the folder and never repeat a path.
pub(crate) fn permit(s: &Session, name: Option<&MyShapesName>, access: Access) -> std::result::Result<(), Refusal> {
    let Some(dir) = s.my_shapes_store().folder() else { return Ok(()) };
    match (name, access) {
        (Some(name), Access::Write) => file_access::allow_entry(&dir.join(name.as_str()), access).map(drop),
        (Some(name), Access::Read) => file_access::allow(&dir.join(name.as_str()), access).map(drop),
        (None, _) => file_access::allow(dir, access).map(drop),
    }
}
