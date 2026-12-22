//! Naming a sheet (`docs/commands/sheet.md` "The sheet"): the params every `sheet.*` command takes, and the object a window's tab
//! holds.
//!
//! `id` with `page` optional is that shape, on `page` or else the first page that holds it (a group's member too); `page` alone its page sheet;
//! `master` with `id` that master's shape, and `master` alone its page sheet; `style` the style's sheet; `document: true` the document's. Any other
//! mix is refused in the words of [`ONE_SHEET`].
//!
//! A [`Place`] holds the sheet **by owner and `ID`, never by a path**: a structural edit changes paths, so a window that keeps a place asks
//! [`Place::sheet`] again at each revision, and an object that has gone is `None`.

mod place;

pub use place::Place;

use diacraft_doc::{Document, Owner, ShapeRef};
use serde_json::Value;

/// The words of a refusal of a bad mix of sheet params.
pub(crate) const ONE_SHEET: &str = "give one sheet: id (with page), page, master (with id), style or document";

/// The sheet a call names, **before the document is asked**: what the five keys of say and nothing more. A batch of writes parses each write's keys with
/// [`Target::from_params`] and finds all its shapes in one walk of each page, where [`Place::from_params`] asks the document for one sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A shape: on `page`, in the master `master`, or on the first page that holds it.
    Shape {
        id: u32,
        page: Option<u32>,
        master: Option<u32>,
    },
    Page(u32),
    Master(u32),
    Style(u32),
    Document,
}

impl Target {
    /// The sheet `p` names, by the five keys `id`, `page`, `master`, `style` and `document`: the words of a refusal for a key of the wrong kind and for a bad mix.
    pub fn from_params(p: &Value) -> Result<Target, String> {
        let (id, page, master, style) = (whole(p, "id")?, whole(p, "page")?, whole(p, "master")?, whole(p, "style")?);
        let document = match p.get("document") {
            None | Some(Value::Null) | Some(Value::Bool(false)) => false,
            Some(Value::Bool(true)) => true,
            Some(_) => return Err("`document` must be true or false".to_owned()),
        };
        match (id, page, master, style, document) {
            (Some(id), page, None, None, false) => Ok(Target::Shape { id, page, master: None }),
            (None, Some(page), None, None, false) => Ok(Target::Page(page)),
            (Some(id), None, Some(master), None, false) => Ok(Target::Shape { id, page: None, master: Some(master) }),
            (None, None, Some(master), None, false) => Ok(Target::Master(master)),
            (None, None, None, Some(style), false) => Ok(Target::Style(style)),
            (None, None, None, None, true) => Ok(Target::Document),
            _ => Err(ONE_SHEET.to_owned()),
        }
    }

    /// The place this target is in `doc`, by a search for each shape: the words of a refusal when the object is not there.
    pub fn resolve(&self, doc: &Document) -> Result<Place, String> {
        match *self {
            Target::Shape { id, page, master: None } => on_a_page(doc, id, page),
            Target::Shape { id, master: Some(master), .. } => {
                doc.master(master).ok_or_else(|| format!("the drawing has no master {master}"))?;
                match live(doc, Owner::Master(master), id) {
                    Some(_) => Ok(Place::Shape { owner: Owner::Master(master), id }),
                    None => Err(format!("master {master} has no shape {id}")),
                }
            }
            Target::Page(page) => doc.page(page).map(|_| Place::Page(page)).ok_or_else(|| format!("the drawing has no page {page}")),
            Target::Master(master) => doc.master(master).map(|_| Place::Master(master)).ok_or_else(|| format!("the drawing has no master {master}")),
            Target::Style(style) => doc.style(style).map(|_| Place::Style(style)).ok_or_else(|| format!("the drawing has no style {style}")),
            Target::Document => Ok(Place::Document),
        }
    }
}

/// A whole number `p` gives for `key`, if it gives one.
fn whole(p: &Value, key: &str) -> Result<Option<u32>, String> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| format!("`{key}` must be a whole number from 0 to {}", u32::MAX))
        }
    }
}

/// The first shape with `id` in a page or a master part that is not deleted (`Del`).
fn live(doc: &Document, owner: Owner, id: u32) -> Option<ShapeRef> {
    let at = doc.find_shape(owner, id)?;
    doc.shape(&at).filter(|shape| !shape.del).map(|_| at)
}

/// A shape on `page`, or on the first page that holds it.
fn on_a_page(doc: &Document, id: u32, page: Option<u32>) -> Result<Place, String> {
    match page {
        Some(page) => {
            doc.page(page).ok_or_else(|| format!("the drawing has no page {page}"))?;
            live(doc, Owner::Page(page), id)
                .map(|_| Place::Shape { owner: Owner::Page(page), id })
                .ok_or_else(|| format!("page {page} has no shape {id}"))
        }
        None => doc
            .pages
            .iter()
            .find(|p| live(doc, Owner::Page(p.id), id).is_some())
            .map(|p| Place::Shape { owner: Owner::Page(p.id), id })
            .ok_or_else(|| format!("no page has a shape {id}")),
    }
}
