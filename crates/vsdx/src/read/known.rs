//! What a save knows of the file it made, for the check that reads it back: the bytes of its parts, and the drawing it was written from.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_opc::Package;

use crate::report::ReadReport;

/// The bytes of the parts a model holds (`Document::parts`, VSDX's), by folded name: what a save wrote them from, so that the check of the file it made and the read of the file it splices
/// into **share them and do not inflate a copy beside them** (`Package::read_knowing`). A part of the file is the model's bytes only when its entry holds them (their
/// size and checksum); any other is inflated.
pub(crate) struct Known<'d> {
    by_name: HashMap<String, Arc<[u8]>>,
    /// The drawing the file was written from, and the most bytes that the pages and masters of the file may hold beside it ([`Known::written_from`]).
    pub(super) drawing: Option<(&'d Document, u64)>,
}

/// What [`read_back`] gives: the document, the report, and the names of the parts of the package, folded.
pub(crate) struct ReadBack {
    pub doc: Document,
    pub report: ReadReport,
    pub names: Vec<String>,
}

impl<'d> Known<'d> {
    /// The held parts of `doc`, the first of a name (ASCII case-insensitively) winning, as the writers write the first.
    pub(crate) fn of(doc: &Document) -> Known<'d> {
        let mut by_name: HashMap<String, Arc<[u8]>> = HashMap::with_capacity(doc.parts.len());
        for part in doc.parts.iter().filter(|p| p.format == diacraft_doc::Format::Vsdx && !p.bytes.is_empty()) {
            by_name.entry(diacraft_opc::name::fold(&part.name)).or_insert_with(|| Arc::clone(&part.bytes));
        }
        Known { by_name, drawing: None }
    }

    /// Adds parts a save made from bytes of the model's: the parts of DiaCraft's own that carry the data of the other format (`carry.rs`), by name.
    pub(crate) fn with_parts<'n>(mut self, parts: impl IntoIterator<Item = (&'n str, &'n Arc<[u8]>)>) -> Known<'d> {
        for (name, bytes) in parts {
            if !bytes.is_empty() {
                self.by_name.entry(diacraft_opc::name::fold(name)).or_insert_with(|| Arc::clone(bytes));
            }
        }
        self
    }

    /// Says that the file was written from `drawing`: the read shares its shapes page by page, wherever they are equal, and is refused once the pages and masters read hold more than `most` bytes
    /// of their own beside it (`read/twin.rs`).
    pub(crate) fn written_from(mut self, drawing: &'d Document, most: u64) -> Known<'d> {
        self.drawing = Some((drawing, most));
        self
    }

    pub(crate) fn get(&self, name: &str) -> Option<Arc<[u8]>> {
        if self.by_name.is_empty() {
            return None;
        }
        self.by_name.get(&diacraft_opc::name::fold(name)).cloned()
    }

    /// Reads the package in `bytes`, sharing these bytes where its entries hold them.
    pub(crate) fn package(&self, bytes: &[u8], limits: &diacraft_opc::Limits) -> Result<Package, diacraft_opc::OpcError> {
        if self.by_name.is_empty() {
            return Package::read(bytes, limits);
        }
        Package::read_knowing(bytes, limits, &|name| self.get(name))
    }
}
