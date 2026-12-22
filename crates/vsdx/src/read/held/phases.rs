//! The phases that finish a read's held parts: the rebuilt names, the relationships, the parts and the unowned relationships.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, PartRole, Rel};
use diacraft_opc::Package;
use diacraft_opc::name::{fold, is_rels_part, rels_source};

use super::{PendingPart, role_of_content_type};
use crate::error::VsdxError;
use crate::read::cost;
use crate::read::reader::Reader;
use crate::work;

impl<'p> Reader<'p> {
    /// The names of the parts the model rebuilds, by folded name, and the charge of their scratch set.
    pub(super) fn rebuilt_parts(&mut self, doc: &Document) -> Result<(HashSet<String>, u64), VsdxError> {
        let scratch = (self.held.rebuilt.len() + self.parsed.len() + doc.themes.len() + self.media.entries()) as u64 * 192;
        self.take_bytes(scratch)?;
        let mut rebuilt: HashSet<String> = HashSet::with_capacity(self.held.rebuilt.len() + self.parsed.len() + doc.themes.len());
        rebuilt.extend(self.held.rebuilt.iter().map(|name| fold(name)));
        rebuilt.extend(self.parsed.iter().filter(|(_, parsed)| parsed.is_some()).map(|(key, _)| key.get(2..).unwrap_or("").to_owned()));
        rebuilt.extend(doc.themes.iter().map(|theme| fold(&theme.part)));
        rebuilt.extend(self.media.loaded().map(str::to_owned));
        Ok((rebuilt, scratch))
    }

    /// Pass 1: holds the rows of the relationships parts of rebuilt parts and gathers the rows of the parts that are held.
    pub(super) fn relationships_pass(&mut self, rebuilt: &HashSet<String>) -> Result<Vec<(&'p str, Vec<Rel>)>, VsdxError> {
        let pkg: &'p Package = self.pkg;
        let mut pending: Vec<(&'p str, Vec<Rel>)> = Vec::new();
        for name in pkg.parts() {
            work::held_part();
            if is_rels_part(name) {
                if let Some(source) = rels_source(name)
                    && (source == "/" || (pkg.part(&source).is_some() && !is_rels_part(&source)))
                    && (source == "/" || rebuilt.contains(&fold(&source)))
                {
                    self.hold_rels_of(&source, name)?;
                }
                continue;
            }
            if rebuilt.contains(&fold(name)) {
                continue;
            }
            let rows = self.rows_of_held(name)?;
            pending.push((name, rows));
        }
        Ok(pending)
    }

    /// Pass 2: makes the held parts, their roles from every row there is, and returns them with an empty relationship list they share.
    pub(super) fn parts_pass(&mut self, pending: Vec<(&'p str, Vec<Rel>)>) -> Result<(Vec<PendingPart>, Arc<Vec<Rel>>), VsdxError> {
        let pkg: &'p Package = self.pkg;
        let empty: Arc<Vec<Rel>> = Arc::new(Vec::new());
        let mut parts: Vec<PendingPart> = Vec::new();
        for (name, rows) in pending {
            let len = pkg.part(name).map_or(0, <[u8]>::len);
            let content_type = pkg.content_type(name).unwrap_or("");
            let role = self.held.roles.get(&fold(name)).copied().or_else(|| role_of_content_type(content_type)).unwrap_or(PartRole::Other);
            let rels = if rows.is_empty() {
                Arc::clone(&empty)
            } else {
                self.take_bytes(cost::HELD_RELS_BYTES)?;
                Arc::new(rows)
            };
            let part = self.plan_part(name, content_type, role, len, rels, parts.len())?;
            parts.push(part);
        }
        Ok((parts, empty))
    }

    /// The relationships parts nothing can own: held as the bytes they are.
    pub(super) fn unowned_rels(&mut self, empty: &Arc<Vec<Rel>>, parts: &mut Vec<PendingPart>) -> Result<(), VsdxError> {
        let pkg: &'p Package = self.pkg;
        for name in pkg.parts() {
            if !is_rels_part(name) {
                continue;
            }
            let owned = rels_source(name).is_some_and(|source| source == "/" || (pkg.part(&source).is_some() && !is_rels_part(&source)));
            if owned && !self.held.unreadable_rels.contains(&fold(name)) {
                continue;
            }
            let len = pkg.part(name).map_or(0, <[u8]>::len);
            let content_type = pkg.content_type(name).unwrap_or("");
            let part = self.plan_part(name, content_type, PartRole::Other, len, Arc::clone(empty), parts.len())?;
            parts.push(part);
        }
        Ok(())
    }
}
