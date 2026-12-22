//! The model writer's view: the rows the model holds for the parts pages had, and the parts the plan writes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, Placed, Shape};
use diacraft_opc::name::{fold, resolve};

use super::lead::Lead;
use super::sources::Sources;
use super::{Book, Leads, ObjectLead, R};

/// The most rows of one `Id` from parts that are not written that the search for a shape whose page is gone looks at (`ModelLeads::gone_row`). Past it the shape is given its picture: a
/// drawing whose taken-out pages hold more rows of one `Id` than this is a hostile one, and the search must not cost the shapes times those rows.
const MAX_GONE_TRIES: usize = 64;

/// The model writer's view: the rows the model holds for the parts pages had, and the parts the plan writes. **Every lookup is in a map made once** (the security scan):
/// the held rows of a part by `Id`, the rows of parts that are not written by `Id`, the targets each held part's own rows reach; and the answer for a shape whose page is gone is kept for its
/// `Id` and picture. Each row put in a map and each one looked at is counted in `work::model_rows_walked`, with the writer's other rows.
pub(in crate::write) struct ModelLeads<'b, 'a> {
    pub(super) book: &'b Book<'a>,
    pub(super) sources: Sources,
    pub(super) written: HashSet<String>,
    /// The held rows of each part a shape came from, by the folded part and then by `Id` (the first of an `Id`), each part's rows mapped once.
    pub(super) held_by_id: HashMap<String, HashMap<&'a str, &'a diacraft_doc::Rel>>,
    /// The rows held from parts that are not written (a page taken out), by `Id`, made when a shape's page is first not found: where a copy whose source is gone finds its row.
    pub(super) gone_rows: Option<HashMap<&'a str, Vec<&'a diacraft_doc::Rel>>>,
    /// The parts each held part's own rows reach, folded, by the folded name of the held part: made once, with `gone_rows`.
    pub(super) reaches: Option<HashMap<String, HashSet<String>>>,
    /// The answers of `gone_row`, by `Id` and the folded part of the picture.
    pub(super) gone_found: HashMap<(String, String), Option<Lead>>,
}

impl<'a> ModelLeads<'_, 'a> {
    /// The held row of `Id` `id` of the part `source`.
    fn held_row(&mut self, source: &str, id: &str) -> Option<&'a diacraft_doc::Rel> {
        let key = fold(source);
        let book = self.book;
        let by_id = self.held_by_id.entry(key.clone()).or_insert_with(|| {
            let mut map: HashMap<&'a str, &'a diacraft_doc::Rel> = HashMap::new();
            for row in book.held.get(&key).into_iter().flatten() {
                crate::work::model_row();
                let row: &'a diacraft_doc::Rel = row;
                map.entry(&*row.id).or_insert(row);
            }
            map
        });
        crate::work::model_row();
        by_id.get(id).copied()
    }

    /// The row of `Id` `id` from a part that is not written that leads to the picture `shown`, or to a part whose own row leads to it (an object and its picture): the row of the page a
    /// copy was made from, when that page is gone and nothing else names the shape. Answered once for each `Id` and picture, from at most [`MAX_GONE_TRIES`] rows.
    fn gone_row(&mut self, id: &str, shown: &Media) -> Option<Lead> {
        let picture = fold(&shown.part);
        let asked = (id.to_owned(), picture);
        if let Some(found) = self.gone_found.get(&asked) {
            return found.clone();
        }
        let (book, written) = (self.book, &self.written);
        let gone = self.gone_rows.get_or_insert_with(|| {
            let mut by_id: HashMap<&'a str, Vec<&'a diacraft_doc::Rel>> = HashMap::new();
            for (source, rows) in &book.held {
                if !written.contains(source) {
                    for row in rows {
                        crate::work::model_row();
                        let row: &'a diacraft_doc::Rel = row;
                        by_id.entry(&*row.id).or_default().push(row);
                    }
                }
            }
            by_id
        });
        let reaches = self.reaches.get_or_insert_with(|| {
            let mut map: HashMap<String, HashSet<String>> = HashMap::new();
            for part in book.doc.parts.iter().filter(|p| p.format == diacraft_doc::Format::Vsdx) {
                let set = map.entry(fold(&part.name)).or_default();
                for row in part.rels.iter().filter(|r| !r.external) {
                    crate::work::model_row();
                    if let Some(target) = resolve(&part.name, &row.target) {
                        set.insert(fold(&target));
                    }
                }
            }
            map
        });
        let mut found = None;
        for row in gone.get(id).into_iter().flatten().filter(|r| !r.external).take(MAX_GONE_TRIES) {
            crate::work::model_row();
            let Some(target) = resolve(&row.source, &row.target) else { continue };
            let key = fold(&target);
            if written.contains(&key) && (key == asked.1 || reaches.get(&key).is_some_and(|set| set.contains(&asked.1))) {
                found = Some(Lead { ty: row.kind.to_string(), target, external: false });
                break;
            }
        }
        self.gone_found.insert(asked, found.clone());
        found
    }
}

impl ModelLeads<'_, '_> {
    /// Where the held row of `Id` `id` of the part `source` leads, when it leads outside or to a part the plan writes.
    fn held_lead(&mut self, source: &str, id: &str) -> Option<Lead> {
        let row = self.held_row(source, id)?;
        if row.external {
            return Some(Lead { ty: row.kind.to_string(), target: row.target.to_string(), external: true });
        }
        resolve(source, &row.target).filter(|t| self.written.contains(&fold(t))).map(|target| Lead {
            ty: row.kind.to_string(),
            target,
            external: false,
        })
    }
}

impl Leads for ModelLeads<'_, '_> {
    fn named(&mut self, foreign: &Arc<ForeignData>) -> R<Option<Lead>> {
        let Some(id) = foreign.rel_id.as_deref() else { return Ok(None) };
        let Some(source) = self.sources.of(foreign).map(str::to_owned) else {
            return Ok(foreign.picture.as_ref().and_then(|shown| self.gone_row(id, shown)));
        };
        Ok(self.held_lead(&source, id))
    }

    /// A page taken out before the save is not searched for kept markup: with no picture read, the rows of gone pages that lead to it cannot be told apart (a copy whose source page is gone
    /// keeps its markup as it is).
    fn named_kept(&mut self, list: &Arc<Vec<Placed>>, at: usize, id: &str) -> R<Option<Lead>> {
        let Some(source) = self.sources.of_kept(list, at, id).map(str::to_owned) else { return Ok(None) };
        if let Some(lead) = self.held_lead(&source, id) {
            return Ok(Some(lead));
        }
        // A row that a picture that is read names is not held: the writer makes it from the picture (`attach`), so kept markup that names it leads to the part of that picture.
        match self.sources.picture_of_row(&source, id).cloned() {
            Some(media) => self.picture(&media),
            None => Ok(None),
        }
    }

    fn doc(&self) -> &Document {
        self.book.doc
    }

    fn picture(&mut self, media: &Arc<Media>) -> R<Option<Lead>> {
        Ok(self.book.media_of.get(&(Arc::as_ptr(media) as usize)).and_then(|i| self.book.media.get(*i)).map(|plan| Lead::picture(&plan.name)))
    }

    fn object(&mut self, shape: &Arc<Shape>) -> R<Option<ObjectLead>> {
        Ok(self.book.object_lead(shape))
    }
}
