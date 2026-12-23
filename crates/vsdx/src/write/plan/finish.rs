//! The phases that finish a save: its edited relationships, content types, package and read-back baseline.

use diacraft_opc::PackageWriter;
use diacraft_opc::name::{fold, is_rels_part};

use crate::limits::Limits;
use crate::read::Known;
use crate::write::foreign::objects;
use crate::write::trees::parts::{CT_RELS, RelsTree};
use crate::write::{Plan, R, WriteError};

use super::{CT_OCTET, read_back_failed};

impl Plan<'_> {
    /// The relationships parts that were edited, in the order of [`Plan::source_place`].
    pub(super) fn write_edited_rels(&mut self) -> R<()> {
        // The relationships parts that were edited, **in the order of [`Plan::source_place`]** and not in the order the map lists them (that order
        // is new for every map, so two saves of one model put the relationships parts they make in two orders, in the zip and in the lists of what
        // the save did). The places are all different but for the sources that are no part, and the key, which is unique, settles those.
        let mut edited: Vec<RelsTree> = Vec::new();
        let mut keys: Vec<((u8, usize), String)> =
            self.rels.iter().filter(|(_, r)| r.changed).map(|(k, _)| (self.source_place(k), k.clone())).collect();
        keys.sort_unstable();
        for (_, key) in keys {
            if let Some(tree) = self.rels.remove(&key) {
                edited.push(tree);
            }
        }
        for tree in edited {
            let bytes = tree.tree.bytes(&tree.name)?;
            self.set_part(&tree.name, bytes, None);
        }
        Ok(())
    }

    /// The content types stream, with a type for every untyped part.
    pub(super) fn type_untyped_parts(&mut self, names: &[String]) -> R<Vec<u8>> {
        // The stream is the file's own when no row changed (`TypesTree::bytes`).
        let mut types_bytes = self.types.bytes()?;
        let untyped: Vec<String> = {
            let probe = PackageWriter::new(&types_bytes).map_err(WriteError::Package)?;
            names.iter().filter(|n| probe.content_type(n).is_none()).cloned().collect()
        };
        if !untyped.is_empty() {
            // A part with no type gets one so that the output is legal. A relationships part's type is known, and
            // it is by extension: the `Default` of `rels` (every sample has one) gives it to all of them at once, whether they were
            // written now or are the file's, and no part gets an `Override` for a type a `Default` gives. Any other part's type is not known: it
            // gets `application/octet-stream` by an `Override` of its own.
            let (rels_parts, others): (Vec<&String>, Vec<&String>) = untyped.iter().partition(|n| is_rels_part(n));
            if !rels_parts.is_empty() {
                self.types.ensure_default("rels", CT_RELS);
            }
            for name in &others {
                self.types.set_override(name, CT_OCTET);
            }
            // The save says so of the parts the file had without a type; a relationships part this save made is the writer's, and has none to tell.
            let told: Vec<&String> = untyped.iter().filter(|n| !self.added_keys.contains(&fold(n))).collect();
            let (all, rels) = (told.len(), told.iter().filter(|n| is_rels_part(n)).count());
            if all > 0 {
                self.warnings.push(if rels == 0 {
                    format!("{all} parts had no content type and were given {CT_OCTET}")
                } else if rels == all {
                    format!("{all} parts had no content type and were given the relationships type")
                } else {
                    format!(
                        "{all} parts had no content type: {rels} relationships parts were given the relationships type and the other {} {CT_OCTET}",
                        all - rels
                    )
                });
            }
            types_bytes = self.types.bytes()?;
            // Every part again, with the stream as it now is: a `Default` the reader does not count (a row with no `ContentType`) gave no type to the
            // parts it was added for, and a part that still has none gets an `Override` of its own.
            let still: Vec<String> = {
                let probe = PackageWriter::new(&types_bytes).map_err(WriteError::Package)?;
                names.iter().filter(|n| probe.content_type(n).is_none()).cloned().collect()
            };
            if !still.is_empty() {
                for name in &still {
                    self.types.set_override(name, if is_rels_part(name) { CT_RELS } else { CT_OCTET });
                }
                types_bytes = self.types.bytes()?;
            }
        }
        if self.types.compacted() {
            self.warnings.push(
                "the content types, with the file's own bytes, would have been larger than a package allows for them: they were written as their rows alone, and their comments and white space were left out".to_owned(),
            );
        }
        Ok(types_bytes)
    }

    /// The package bytes: the package relationships part second, the parts compressed.
    pub(super) fn write_package(&self, types_bytes: &[u8], names: &[String]) -> R<Vec<u8>> {
        let mut writer = PackageWriter::new(types_bytes).map_err(WriteError::Package)?;
        // The package relationships come second.
        let first = names.iter().find(|n| fold(n) == "/_rels/.rels");
        let mut parts: Vec<(&str, &[u8])> = Vec::new();
        parts.try_reserve_exact(names.len()).map_err(|_| WriteError::Package(diacraft_opc::WriteError::OutOfMemory))?;
        for name in first.into_iter().chain(names.iter().filter(|n| fold(n) != "/_rels/.rels")) {
            let bytes = self.bytes_of(name).ok_or(WriteError::Mismatch("a part that should be written is not there"))?;
            parts.push((name, bytes));
        }
        // The compression of the parts is made on workers when the save has them: the package is the same bytes at any number of threads.
        writer.add_all(&parts, diacraft_container::zip::Workers::new(self.threads)).map_err(WriteError::Package)?;
        drop(parts);
        writer.finish().map_err(WriteError::Package)
    }

    /// Lets go of the parts of the file being written, the original's as inflated and the new ones: the package made holds them, and the check of it holds them as it reads it.
    pub(super) fn let_go_of_parts(&mut self) {
        drop(std::mem::take(&mut self.pkg));
        drop(std::mem::take(&mut self.bodies));
    }

    /// Reads the package back and gives the baseline of the next save.
    pub(super) fn baseline_of(&mut self, out: &[u8], limits: &Limits) -> R<crate::read::ReadBack> {
        // The check: the package reads, and has the parts it should. The parts the model holds as bytes, written from them, are checked against them and not inflated (`read::Known`).
        let known = Known::of(self.doc)
            .with_parts(self.carried_blobs.iter().map(|(name, bytes)| (name.as_str(), bytes)))
            .written_from(self.doc, self.opts.check_room.unwrap_or(u64::MAX));
        let crate::read::ReadBack { doc: mut document, report: read_back, names: got } =
            crate::read::read_back(out, limits, &known).map_err(read_back_failed)?;
        // The parts the model holds as bytes are the model's: the baseline holds those, and not a second copy of what the check read (`read_back`). Unless the save wrote objects of the other format as
        // embeddings, or left a part out: then the parts are the ones the file holds (`objects::baseline_parts`).
        let left_out: Vec<String> = self.macros_dropped.iter().chain(&self.unread_left).cloned().collect();
        let mut made = self.made_embeddings();
        made.extend(self.held_embeddings());
        document.parts = objects::baseline_parts(self.doc, &self.natively_parts, &left_out, made);
        // The baseline the next save compares with is what the caller's model says, in the two places where the file may hold more than the model.
        // A drawing that was never opened from a file is the skeleton plus the model: the skeleton wrote a `DocumentSettings` that its model does not
        // hold, and a font table that may list more faces than the model's (the ones its cells name, or a default). **That is so for every save of
        // such a drawing, not only the first** (the second save, in place, reads the file the first wrote): the unknown elements of the document are
        // the caller's, and a later save compares them with its own, so the file's own `DocumentSettings` must not be taken for an edit the writer
        // cannot write ("a change to the unknown elements of the document"), nor the font table for the caller dropping faces (which would rewrite it).
        // For a file that was read, the model holds what the file does (an edit to either is refused above or written to the file), so this is the
        // same model.
        let file_words = document.snap_words();
        document.passthrough = self.doc.passthrough.clone();
        if self.words_left {
            document.set_snap_words(&file_words);
        }
        document.fonts = self.doc.fonts.clone();
        // DiaCraft's own data: when this save wrote the model's data and the file now has a part that reads, the file says what the model says, and the
        // baseline is the model's (a re-read of the same elements may differ in nothing the model keeps). When the save did not write it (the writer
        // refused, and said so in a warning), the baseline is what the file gives, so that the next save sees the same difference and refuses again.
        // A part this save wrote that does not read back is a warning, never a failed save.
        if self.diacraft_written && self.doc.diacraft.is_some() {
            if matches!(read_back.diacraft, Some(crate::DiacraftPart::Loaded { .. })) {
                document.diacraft = self.doc.diacraft.clone();
            } else {
                self.warnings.push(
                    "DiaCraft's own settings (the Snap and Glue options with no flag in the file) were not saved: the part just written does not read back"
                        .to_owned(),
                );
            }
        }
        Ok(crate::read::ReadBack { doc: document, report: read_back, names: got })
    }
}
