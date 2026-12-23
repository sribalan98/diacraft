//! A data list of the file that DiaCraft could not read, and what a save does with it.
//!
//! The read holds such a list as the bytes it is, and no save hides it: a save into the file is refused while the drawing holds a data set of its own, and a save that makes another file writes the
//! drawing's own sets and leaves the unread list, its rows and its connections out of it.

use std::collections::HashSet;

use diacraft_opc::name::{fold, is_rels_part, resolve};

use crate::parts::data_parts::{connections_type, recordset_type, recordsets_type};
use crate::write::from_model::held::Book;
use crate::write::{Plan, R, WriteError};

/// What a save that makes another file says of the list it leaves out.
const LEFT_OUT: &str = "the data of the file that DiaCraft could not read is not in the new file, which holds the drawing's own data sets: the file it was read from keeps it";

impl Plan<'_> {
    /// What a save into the file, or a Save As made from its bytes, does with data the read did not take: `false` when the drawing has no data set of its own, so that nothing is written and
    /// the parts stay as they are. A save into the file is refused when it has one; a Save As leaves the parts out and says so.
    pub(super) fn settle_unread_lists(&mut self) -> R<bool> {
        let unread = self.unread_data_lists()?;
        if unread.is_empty() {
            return Ok(true);
        }
        if self.doc.data_sets.iter().next().is_none() {
            return Ok(false);
        }
        if !self.opts.save_as {
            return Err(WriteError::UnreadData);
        }
        self.leave_out_data_lists(&unread)?;
        self.warnings.push(LEFT_OUT.to_owned());
        Ok(true)
    }

    /// The parts of the file's data that were not read: those the document's relationships of the two types lead to that the baseline took no data from.
    fn unread_data_lists(&mut self) -> R<Vec<String>> {
        let record = self.base.data_sets.file_record();
        let taken: HashSet<String> =
            record.iter().flat_map(|r| [r.recordsets_part.as_deref(), r.connections_part.as_deref()]).flatten().map(fold).collect();
        let document = self.document_part.clone();
        let types = types();
        let rows = self.rels_mut(&document)?.rows();
        let found = rows.iter().filter(|r| !r.external && types.contains(&r.ty)).filter_map(|r| resolve(&document, &r.target));
        Ok(found.filter(|part| self.alive(part) && !taken.contains(&fold(part))).collect())
    }

    /// Takes the unread lists, and the rows their relationships lead to, out of the file, but any part that something else of the drawing names. The document's relationships to the
    /// lists the read took stay: the drawing's own sets are written there.
    fn leave_out_data_lists(&mut self, lists: &[String]) -> R<()> {
        let document = self.document_part.clone();
        let types = types();
        let unread: HashSet<String> = lists.iter().map(|list| fold(list)).collect();
        let rels = self.rels_mut(&document)?;
        let ids: HashSet<String> = rels
            .rows()
            .into_iter()
            .filter(|r| types.contains(&r.ty) && (r.external || resolve(&document, &r.target).is_some_and(|target| unread.contains(&fold(&target)))))
            .map(|r| r.id)
            .collect();
        rels.remove_ids(&ids.iter().map(String::as_str).collect());
        for list in lists {
            let mut candidates = vec![list.clone()];
            let rows = self.rels_mut(list)?.rows();
            candidates.extend(rows.iter().filter(|r| !r.external && r.ty == recordset_type()).filter_map(|r| resolve(list, &r.target)));
            // What the list's own relationships name is let go with it: a part that anything else names stays.
            let named = self.targets_elsewhere(list)?;
            let gone: Vec<String> = candidates.into_iter().filter(|c| self.alive(c) && !is_rels_part(c) && !named.contains(&fold(c))).collect();
            for part in &gone {
                self.remove_part(part);
            }
            self.unread_left.extend(gone);
        }
        self.edited = true;
        Ok(())
    }
}

impl Book<'_> {
    /// As [`Plan::settle_unread_lists`] for a file written from the model alone, which is a new file: `false` leaves the held parts as they are.
    pub(super) fn settle_unread_lists(&mut self) -> bool {
        let unread = self.unread_data_lists();
        if unread.is_empty() {
            return true;
        }
        if self.doc.data_sets.iter().next().is_none() {
            return false;
        }
        self.leave_out_data_lists(&unread);
        self.warn(LEFT_OUT.to_owned());
        true
    }

    /// The parts of the drawing's data that were not read: those a document relationship of the two types leads to that are held as bytes.
    fn unread_data_lists(&mut self) -> Vec<String> {
        let document = self.document_part.clone();
        let types = types();
        let targets: Vec<String> = self
            .rows_of(&document)
            .rows
            .iter()
            .filter(|r| !r.external && types.contains(&r.ty))
            .filter_map(|r| resolve(&document, &r.target))
            .collect();
        let held: HashSet<String> = self.held_parts.iter().map(|p| fold(&p.name)).collect();
        targets.into_iter().map(|t| self.as_held(t)).filter(|t| held.contains(&fold(t))).collect()
    }

    /// Takes the unread lists, and the rows their relationships lead to, out of what is written, but any part that something else of the drawing names.
    fn leave_out_data_lists(&mut self, lists: &[String]) {
        for ty in types() {
            self.drop_document_rows(&ty);
        }
        let lists: HashSet<String> = lists.iter().map(|l| fold(l)).collect();
        let mut candidates: HashSet<String> = lists.clone();
        for part in self.held_parts.iter().filter(|p| lists.contains(&fold(&p.name))) {
            let rows = part.rels.iter().filter(|r| !r.external && *r.kind == *recordset_type());
            candidates.extend(rows.filter_map(|r| resolve(&part.name, &r.target)).map(|t| fold(&t)));
        }
        let named = self.named_but_by(&lists);
        let gone: HashSet<String> = candidates.into_iter().filter(|c| !named.contains(c)).collect();
        let left: Vec<String> = self.held_parts.iter().filter(|p| gone.contains(&fold(&p.name))).map(|p| p.name.to_string()).collect();
        self.held_parts.retain(|p| !gone.contains(&fold(&p.name)));
        self.unread_left.extend(left);
    }

    /// Every part a relationship names but one of the parts of `lists`: the held parts' own, the held rows of the sources no row was made for, and the rows the writer made or edited.
    fn named_but_by(&self, lists: &HashSet<String>) -> HashSet<String> {
        let mut out = HashSet::new();
        for part in self.held_parts.iter().filter(|p| !lists.contains(&fold(&p.name))) {
            out.extend(part.rels.iter().filter(|r| !r.external).filter_map(|r| resolve(&part.name, &r.target)).map(|t| fold(&t)));
        }
        for (source, rows) in &self.held {
            if !lists.contains(source) && !self.rows.contains_key(source) {
                out.extend(rows.iter().filter(|r| !r.external).filter_map(|r| resolve(&r.source, &r.target)).map(|t| fold(&t)));
            }
        }
        for (source, rows) in &self.rows {
            out.extend(rows.rows.iter().filter(|r| !r.external).filter_map(|r| resolve(source, &r.target)).map(|t| fold(&t)));
        }
        out
    }
}

/// The two relationship types of a document's data: its list of data sets and its connections.
fn types() -> [String; 2] {
    [recordsets_type(), connections_type()]
}
