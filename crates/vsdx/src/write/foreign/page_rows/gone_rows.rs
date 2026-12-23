//! The rows the model holds from parts that are not written (a page taken out): where a copy whose source page is gone finds its row.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Format, Media};
use diacraft_opc::name::{fold, resolve};

use super::{Book, Lead, Led};

/// The most parts that reach one picture that the search for a shape whose page is gone looks at ([`GoneRows::lead`]). Past it the shape is given its picture, and the save says so: a drawing
/// with more objects than this behind one picture is a hostile one, and the search must not cost the shapes times those parts.
const MAX_GONE_TRIES: usize = 64;

/// The rows the model holds from parts that are not written, and the parts that reach each part, each in a map made once in the order of the model. Each row put in a map and each part looked at is
/// counted in `work::model_rows_walked`, with the writer's other rows.
pub(super) struct GoneRows<'a> {
    /// Where the rows of each `Id` lead, by the folded target: the parts that are written.
    by_id: HashMap<&'a str, HashMap<String, Lead>>,
    /// The held parts whose own rows reach a part, folded, by that part, folded.
    reached_by: HashMap<String, Vec<Arc<str>>>,
    /// The answers of [`GoneRows::lead`], by `Id` and the folded part of the picture.
    found: HashMap<(String, String), Led>,
}

impl<'a> GoneRows<'a> {
    /// The rows of the model of `book` whose part is not among `written`, the folded names of the parts the save writes.
    pub(super) fn of(book: &Book<'a>, written: &HashSet<String>) -> GoneRows<'a> {
        let mut by_id: HashMap<&'a str, HashMap<String, Lead>> = HashMap::new();
        for row in book.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| !row.external) {
            crate::work::model_row();
            if written.contains(&fold(&row.source)) {
                continue;
            }
            if let Some(target) = resolve(&row.source, &row.target).filter(|target| written.contains(&fold(target))) {
                let lead = Lead { ty: row.kind.to_string(), target, external: false };
                by_id.entry(&*row.id).or_default().entry(fold(&lead.target)).or_insert(lead);
            }
        }
        let mut reached_by: HashMap<String, Vec<Arc<str>>> = HashMap::new();
        for part in book.doc.parts.iter().filter(|part| part.format == Format::Vsdx) {
            let name: Arc<str> = Arc::from(fold(&part.name));
            for row in part.rels.iter().filter(|row| !row.external) {
                crate::work::model_row();
                if let Some(target) = resolve(&part.name, &row.target) {
                    reached_by.entry(fold(&target)).or_default().push(Arc::clone(&name));
                }
            }
        }
        GoneRows { by_id, reached_by, found: HashMap::new() }
    }

    /// Where the rows of `Id` `id` lead that lead to the picture `shown`, or to a part whose own row leads to it (an object and its picture).
    pub(super) fn lead(&mut self, id: &str, shown: &Media) -> Led {
        let asked = (id.to_owned(), fold(&shown.part));
        if let Some(led) = self.found.get(&asked) {
            return led.clone();
        }
        let led = self.search(&asked);
        self.found.insert(asked, led.clone());
        led
    }

    fn search(&self, (id, picture): &(String, String)) -> Led {
        let Some(targets) = self.by_id.get(id.as_str()) else { return Led::Nowhere };
        let mut led = targets.get(picture).cloned().map_or(Led::Nowhere, Led::To);
        let parts = self.reached_by.get(picture).map_or(&[][..], Vec::as_slice);
        for part in parts.iter().take(MAX_GONE_TRIES) {
            crate::work::model_row();
            if let Some(lead) = targets.get(&**part) {
                led = led.or(lead.clone());
            }
        }
        if parts.len() > MAX_GONE_TRIES { Led::Unclear } else { led }
    }
}
