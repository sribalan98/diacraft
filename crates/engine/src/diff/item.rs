//! One change.

use serde_json::{Value, json};

use super::{Kind, MarkStyle};

/// A page, in the drawing it is told in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRef {
    pub id: u32,
    pub name: String,
}

/// A shape, in the drawing it is told in: its `ID`, name and the first characters of its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShapeFacts {
    pub id: u32,
    pub name: String,
    pub text: String,
}

/// Where the subject of an item is in the **other** drawing, when it stands only there (a removed shape of the newer view, an added one of the older).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtherAt {
    pub page: u32,
    pub shape: Option<u32>,
}

/// The outline a window draws for an item: the page of **this** drawing it is on, the box of the shape in paper inches (left, bottom, right, top) and how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub page: u32,
    pub bbox: [f64; 4],
    pub style: MarkStyle,
}

/// One change.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub kind: Kind,
    /// The sentence a person reads: `Rectangle 3 · Cost: was 5, now 7`.
    pub words: String,
    /// The page: in this drawing, or in the other where the subject stands only there. `None` for a change of the drawing itself (a master, a style, a property).
    pub page: Option<PageRef>,
    pub shape: Option<ShapeFacts>,
    pub other: Option<OtherAt>,
    /// The cell, row or section, named as the ShapeSheet names it.
    pub item: Option<String>,
    /// The older drawing's value as plain text.
    pub was: Option<String>,
    /// The newer drawing's value as plain text.
    pub now: Option<String>,
    /// The outline of the shape on a page of this drawing, for a window to draw.
    pub mark: Option<Mark>,
}

impl Item {
    /// The item as the answer's JSON holds it.
    pub fn to_json(&self) -> Value {
        let mut out = json!({ "kind": self.kind.id(), "words": self.words });
        if let Some(page) = &self.page {
            out["page"] = json!({ "id": page.id, "name": page.name });
        }
        if let Some(shape) = &self.shape {
            out["shape"] = json!({ "id": shape.id, "name": shape.name, "text": shape.text });
        }
        if let Some(other) = &self.other {
            out["other"] = match other.shape {
                Some(shape) => json!({ "page": other.page, "shape": shape }),
                None => json!({ "page": other.page }),
            };
        }
        if let Some(item) = &self.item {
            out["item"] = json!(item);
        }
        if let Some(was) = &self.was {
            out["was"] = json!(was);
        }
        if let Some(now) = &self.now {
            out["now"] = json!(now);
        }
        if let Some(mark) = &self.mark {
            out["mark"] = json!({ "page": mark.page, "box": mark.bbox, "style": mark.style.id() });
        }
        out
    }
}
