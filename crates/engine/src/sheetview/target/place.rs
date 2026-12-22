//! Which object a sheet is of, by what names it in a file.

use diacraft_doc::{Document, Owner, SheetKind, SheetRef};
use serde_json::{Map, Value, json};

use super::{Target, live};

/// The most characters of a name in a title: a name is the file's and may be as long as the model allows.
const TITLE_CHARS: usize = 200;

/// Which object a sheet is of, by what names it in a file.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// A shape of a page or a master part, by the part and the shape's `ID`.
    Shape { owner: Owner, id: u32 },
    /// A page's sheet.
    Page(u32),
    /// A master's page sheet.
    Master(u32),
    /// A style.
    Style(u32),
    /// The document.
    Document,
}

impl Place {
    /// The sheet `p` names, which the document must have: the words of a refusal otherwise. The keys it reads are `id`, `page`, `master`, `style` and `document`.
    pub fn from_params(doc: &Document, p: &Value) -> Result<Place, String> {
        Target::from_params(p)?.resolve(doc)
    }

    /// The place of the sheet `sheet` of `doc`: a shape by its owner and `ID`, never by its path. `None` for a sheet that is not there.
    pub fn of(doc: &Document, sheet: &SheetRef) -> Option<Place> {
        match sheet {
            SheetRef::Shape(at) => doc.shape(at).map(|shape| Place::Shape { owner: at.owner, id: shape.id }),
            SheetRef::Page(id) => doc.page(*id).map(|_| Place::Page(*id)),
            SheetRef::Master(id) => doc.master(*id).map(|_| Place::Master(*id)),
            SheetRef::Style(id) => doc.style(*id).map(|_| Place::Style(*id)),
            SheetRef::Document => Some(Place::Document),
        }
    }

    /// The sheet this place is in `doc` now, if the object is still there: a shape is found by its `ID` (the first with it in the part, a deleted one not counting).
    pub fn sheet(&self, doc: &Document) -> Option<SheetRef> {
        match self {
            Place::Shape { owner, id } => live(doc, *owner, *id).map(SheetRef::Shape),
            Place::Page(id) => doc.page(*id).map(|_| SheetRef::Page(*id)),
            Place::Master(id) => doc.master(*id).map(|_| SheetRef::Master(*id)),
            Place::Style(id) => doc.style(*id).map(|_| SheetRef::Style(*id)),
            Place::Document => Some(SheetRef::Document),
        }
    }

    /// The kind of sheet it is.
    pub fn kind(&self) -> SheetKind {
        match self {
            Place::Shape { .. } => SheetKind::Shape,
            Place::Page(_) | Place::Master(_) => SheetKind::Page,
            Place::Style(_) => SheetKind::Style,
            Place::Document => SheetKind::Document,
        }
    }

    /// The place as an answer names the sheet back: `{kind, page, master, style, id}` with the keys that apply.
    pub fn json(&self) -> Value {
        let mut out = Map::new();
        match self {
            Place::Shape { owner: Owner::Page(page), id } => {
                out.insert("kind".into(), json!("shape"));
                out.insert("page".into(), json!(page));
                out.insert("id".into(), json!(id));
            }
            Place::Shape { owner: Owner::Master(master), id } => {
                out.insert("kind".into(), json!("shape"));
                out.insert("master".into(), json!(master));
                out.insert("id".into(), json!(id));
            }
            Place::Page(page) => {
                out.insert("kind".into(), json!("page"));
                out.insert("page".into(), json!(page));
            }
            Place::Master(master) => {
                out.insert("kind".into(), json!("master"));
                out.insert("master".into(), json!(master));
            }
            Place::Style(style) => {
                out.insert("kind".into(), json!("style"));
                out.insert("style".into(), json!(style));
            }
            Place::Document => {
                out.insert("kind".into(), json!("document"));
            }
        }
        Value::Object(out)
    }

    /// The title of a tab: the shape's `Name`, else `NameU`, else `Sheet.<id>`, and the page (`Process.4, Page-1`); the page's name; `Document`; the style's name
    /// with "(style)"; the master's name with "(master)". A name longer than 200 characters is cut.
    pub fn title(&self, doc: &Document) -> String {
        let clip = |text: &str| super::super::text::cut(text, TITLE_CHARS).0;
        let master_name =
            |id: u32| doc.master(id).and_then(|m| m.name.clone().or_else(|| m.name_u.clone())).map_or_else(|| format!("Master {id}"), |n| clip(&n));
        match self {
            Place::Shape { owner, id } => {
                let name = live(doc, *owner, *id)
                    .and_then(|at| doc.shape(&at).and_then(|s| s.name.clone().or_else(|| s.name_u.clone())))
                    .map_or_else(|| format!("Sheet.{id}"), |n| clip(&n));
                match owner {
                    Owner::Page(page) => format!("{name}, {}", doc.page(*page).map_or_else(|| format!("Page {page}"), |p| clip(&p.name))),
                    Owner::Master(master) => format!("{name}, {} (master)", master_name(*master)),
                }
            }
            Place::Page(id) => doc.page(*id).map_or_else(|| format!("Page {id}"), |p| clip(&p.name)),
            Place::Master(id) => format!("{} (master)", master_name(*id)),
            Place::Style(id) => {
                format!(
                    "{} (style)",
                    doc.style(*id).and_then(|s| s.name.clone().or_else(|| s.name_u.clone())).map_or_else(|| format!("Style {id}"), |n| clip(&n))
                )
            }
            Place::Document => "Document".to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/sheetview/target/place/tests.rs"]
mod tests;
