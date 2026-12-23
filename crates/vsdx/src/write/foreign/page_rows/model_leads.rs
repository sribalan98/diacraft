//! The model writer's view: the rows the model holds for the parts pages had, and the parts the plan writes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Media, Shape};
use diacraft_opc::name::{fold, resolve};

use super::gone_rows::GoneRows;
use super::sources::Sources;
use super::{Book, Lead, Leads, Led, ObjectLead, R};

/// The model writer's view: the rows the model holds for the parts pages had, and the parts the plan writes. **Every lookup is in a map made once**:
/// the held rows of a part by `Id`, and the rows of parts that are not written ([`GoneRows`]). Each row put in a map and each one looked at is counted in `work::model_rows_walked`, with the writer's other rows.
pub(in crate::write) struct ModelLeads<'b, 'a> {
    pub(super) book: &'b Book<'a>,
    pub(super) sources: Sources,
    pub(super) written: HashSet<String>,
    /// The held rows of each part a shape came from, by the folded part and then by `Id` (the first of an `Id`), each part's rows mapped once.
    pub(super) held_by_id: HashMap<String, HashMap<&'a str, &'a diacraft_doc::Rel>>,
    /// The rows held from parts that are not written (a page taken out), made when a shape first asks for one.
    pub(super) gone: Option<GoneRows<'a>>,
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
    fn sources(&mut self) -> &mut Sources {
        &mut self.sources
    }

    fn has_source(&mut self, part: &str) -> bool {
        self.sources.says(part).unwrap_or_else(|| self.book.held.contains_key(&fold(part)))
    }

    fn row(&mut self, part: &str, id: &str) -> R<Option<Lead>> {
        Ok(self.held_lead(part, id))
    }

    fn kept_row(&mut self, part: &str, id: &str) -> R<Option<Lead>> {
        if let Some(lead) = self.held_lead(part, id) {
            return Ok(Some(lead));
        }
        // A row that a picture that is read names is not held: the writer makes it from the picture (`attach`), so kept markup that names it leads to the part of that picture.
        match self.sources.picture_of_row(part, id).cloned() {
            Some(media) => self.picture(&media),
            None => Ok(None),
        }
    }

    fn gone(&mut self, id: &str, shown: &Media) -> Led {
        let (book, written) = (self.book, &self.written);
        self.gone.get_or_insert_with(|| GoneRows::of(book, written)).lead(id, shown)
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
