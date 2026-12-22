//! The stencils a session holds open for editing: their listing made again from their documents, and the file and the title they stand on (-8).

use std::path::{Path, PathBuf};

use super::DocId;
use crate::Session;
use crate::error::shown;
use crate::session::State;
use crate::stencil::Remade;

/// A stencil open for editing, as a window asks about it before it closes.
#[derive(Clone, Copy, Debug)]
pub struct EditableStencil<'a> {
    /// Its id in `stencil.list`.
    pub id: &'a str,
    /// What the window calls it.
    pub title: &'a str,
    /// Whether it has changes that are not saved.
    pub unsaved: bool,
    /// The file `stencil.save` writes: a path of the disk, or a place in My Shapes; `None` for a new stencil that has no file.
    pub file: Option<&'a Path>,
    /// Whether that file is one of My Shapes, which the session's store keeps.
    pub in_my_shapes: bool,
}

impl Session {
    /// The stencils open for editing, in the order they were opened for it. It costs nothing for a session that has none.
    pub fn editable_stencils(&self) -> impl Iterator<Item = EditableStencil<'_>> {
        self.side.slots.iter().filter_map(|slot| {
            let DocId::Stencil(id) = &slot.id else { return None };
            let file = self.stencils().get(id).and_then(|held| held.file_path());
            Some(EditableStencil {
                id,
                title: &slot.info.title,
                unsaved: self.state_of(&slot.id).is_some_and(State::is_unsaved),
                file,
                in_my_shapes: file.is_some_and(crate::cmd::is_my_shapes_file),
            })
        })
    }

    /// The folder of the disk the files of My Shapes are in, for a store that is one (the desktop's): where a Save dialog of a new stencil starts.
    pub fn my_shapes_folder(&self) -> Option<&std::path::Path> {
        self.my_shapes.folder()
    }

    /// **The one helper that makes the listing of an editable stencil again from its document**: a command that changed the stencil's document (a master that was renamed,
    /// deleted, added or drawn, an undo of one) leaves the listing to it, so that `stencil.list`, `shape.drop`, Quick Shapes and search read what the stencil holds now. The stencil keeps its
    /// id, its place in the list and the file it stands on. It makes nothing when the listing is of the document already, which costs one comparison, and nothing for an id that is no
    /// stencil open for editing. [`Session::in_document`] calls it after every command that runs in a stencil, so a command that runs there through it never calls this itself.
    pub(crate) fn relist_stencil(&mut self, id: &str) {
        let Some(doc) = self.document_of(&DocId::Stencil(id.to_owned())) else { return };
        let Some(current) = self.stencils().get(id) else { return };
        if current.is_of(&doc) {
            return;
        }
        let file = Remade {
            name: None,
            canonical: current.file_path().map(Path::to_path_buf),
            file_bytes: current.file_bytes(),
            stamp: current.stamp(),
            memory_bytes: 0,
        };
        let remade = current.remade(&doc, file);
        self.stencils_mut().replace(remade);
    }

    /// [`Session::relist_stencil`] after a save: the stencil stands on the file the save wrote (its place, its size and how it looked), and is called by the title its document holds, which a Save As
    /// made the file's name. The listing is made again whatever the document is.
    pub(crate) fn refile_stencil(&mut self, id: &str) {
        let docid = DocId::Stencil(id.to_owned());
        let Some(doc) = self.document_of(&docid) else { return };
        let Some(current) = self.stencils().get(id) else { return };
        let source = self.state_of(&docid).and_then(|state| state.source.as_ref()).filter(|file| file.is_named());
        let title = Some(doc.title.trim()).filter(|t| !t.is_empty()).map(shown);
        let file_name = source.map(|file| {
            file.path()
                .file_stem()
                .and_then(|stem| stem.to_str())
                .map(str::trim)
                .filter(|stem| !stem.is_empty())
                .map_or_else(|| "Stencil".to_owned(), shown)
        });
        let file = Remade {
            name: title.clone(),
            canonical: source.map(|file| place_of(file.path())).or_else(|| current.file_path().map(Path::to_path_buf)),
            file_bytes: source.map_or_else(|| current.file_bytes(), |file| u64::try_from(file.bytes().len()).unwrap_or(u64::MAX)),
            stamp: source.and_then(|file| file.stamp()).or_else(|| current.stamp()),
            memory_bytes: 0,
        };
        let remade = current.remade_at(&doc, file, file_name);
        self.stencils_mut().replace(remade);
        if let Some(title) = title {
            self.retitle_side(&docid, title);
        }
    }

    /// Calls the side document `id` by `title` from now on, as `document.list` and the window say it.
    pub(crate) fn retitle_side(&mut self, id: &DocId, title: String) {
        if let Some(slot) = self.side.slot_mut(id) {
            slot.info.title = title;
        }
    }
}

/// Where the file at `path` is, links followed, as the open stencils name their files.
fn place_of(path: &Path) -> PathBuf {
    if crate::memfs::active() { path.to_path_buf() } else { std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/side/editable/tests.rs"]
mod tests;
