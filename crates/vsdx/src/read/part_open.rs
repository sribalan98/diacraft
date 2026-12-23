//! The prologue shared by the index parts and the page and master parts: bytes, parse, root check and kept root.

use diacraft_doc::Kept;
use diacraft_opc::xml::El;

use crate::error::VsdxError;
use crate::ns::{Scope, ScopeExt};
use crate::read::reader::Reader;

/// Which part is opened, and the root and wording its kind has.
#[derive(Clone, Copy)]
pub(super) enum PartKind {
    Masters,
    Pages,
    MasterContents,
    PageContents,
}

/// A part opened and checked, its root tree held in the pool, with what its root keeps beside the model's fields.
pub(super) struct OpenedPart {
    pub root: El,
    pub held: u64,
    pub sc: Scope,
    pub kept: Kept,
}

impl Reader<'_> {
    /// The part `name` opened as `kind`: its bytes, its tree and its root checked, with its namespace counted and its root kept.
    pub(super) fn open_part(&mut self, name: &str, kind: PartKind) -> Result<Option<OpenedPart>, VsdxError> {
        let Some(bytes) = self.bytes_of(name) else {
            self.notes.warn("part_missing", || match kind {
                PartKind::Masters => format!("the masters part {} is not in the package", name.escape_debug()),
                PartKind::Pages => format!("the pages part {} is not in the package", name.escape_debug()),
                PartKind::MasterContents | PartKind::PageContents => format!("the part {} is not in the package", name.escape_debug()),
            });
            return Ok(None);
        };
        let (root, held) = self.parse_part(name, bytes)?;
        let sc = Scope::empty().enter(&root);
        if !sc.is(&root, expected_root(kind)) {
            // Read as unknown: the part is held as the bytes it is, and the warning says so.
            self.notes.warn("part_unexpected_root", || match kind {
                PartKind::Masters => format!("{} is reached as the masters index and its root is not Masters", name.escape_debug()),
                PartKind::Pages => format!("{} is reached as the pages index and its root is not Pages", name.escape_debug()),
                PartKind::MasterContents => {
                    format!("the part {} is reached as a master part and its root is not MasterContents", name.escape_debug())
                }
                PartKind::PageContents => {
                    format!("the part {} is reached as a page part and its root is not PageContents", name.escape_debug())
                }
            });
            drop(sc);
            match kind {
                PartKind::Masters | PartKind::Pages => {
                    drop(root);
                    self.give_bytes(held);
                }
                PartKind::MasterContents | PartKind::PageContents => self.release_tree(root, held),
            }
            return Ok(None);
        }
        self.notes.report.namespaces.count(sc.ns_of(&root));
        let kept = self.note_root(name, &root, &sc)?;
        Ok(Some(OpenedPart { root, held, sc, kept }))
    }
}

fn expected_root(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Masters => "Masters",
        PartKind::Pages => "Pages",
        PartKind::MasterContents => "MasterContents",
        PartKind::PageContents => "PageContents",
    }
}
