//! The shapes of a master window as a tree, for the Master Explorer: each shape's `ID`, name, type and members.

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Shape, ShapeList, ShapeType};
use serde_json::{Value, json};

use super::open::WINDOW_PAGE;

/// The most characters of a shape's name a listing shows.
const MOST_NAME_CHARS: usize = 255;

/// The most rows a listing holds, a member counted as a row.
pub(crate) const MAX_LISTED_ROWS: usize = 5_000;

/// The shapes of the window's page.
pub(crate) struct Listing {
    /// The top-level shapes, each `{id, name, type}` and, for a shape that holds members, `members`.
    pub shapes: Vec<Value>,
    /// How many shapes are listed, members included.
    pub rows: usize,
    /// Whether shapes were left out for the cap.
    pub truncated: bool,
}

/// The word for what a shape is.
fn type_word(kind: &ShapeType) -> &'static str {
    match kind {
        ShapeType::Group => "group",
        ShapeType::Foreign => "foreign",
        ShapeType::Guide => "guide",
        _ => "shape",
    }
}

/// The name a shape is listed under: its `Name`, else its `NameU`, else `Sheet.<ID>`.
fn name_of(shape: &Shape) -> String {
    let name = [shape.name.as_deref(), shape.name_u.as_deref()].into_iter().flatten().map(str::trim).find(|n| !n.is_empty());
    name.map_or_else(|| format!("Sheet.{}", shape.id), |name| crate::text::shown(name, MOST_NAME_CHARS))
}

/// The rows of `list`, to any depth the model allows, no more than `left` more.
fn rows(list: &ShapeList, depth: usize, left: &mut usize, truncated: &mut bool) -> Vec<Value> {
    let mut out = Vec::new();
    for shape in list.iter().filter(|shape| !shape.del) {
        if *left == 0 {
            *truncated = true;
            break;
        }
        *left = left.saturating_sub(1);
        let mut row = json!({ "id": shape.id, "name": name_of(shape), "type": type_word(&shape.kind) });
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            let members = rows(&shape.children, depth + 1, left, truncated);
            if let Value::Object(map) = &mut row {
                map.insert("members".to_owned(), Value::Array(members));
            }
        }
        out.push(row);
    }
    out
}

/// The tree of the shapes of the page of a master window's document, at most [`MAX_LISTED_ROWS`] rows.
pub(crate) fn listing(doc: &Document) -> Listing {
    let mut left = MAX_LISTED_ROWS;
    let mut truncated = false;
    let shapes = doc.page(WINDOW_PAGE).map_or_else(Vec::new, |page| rows(&page.shapes, 1, &mut left, &mut truncated));
    Listing { shapes, rows: MAX_LISTED_ROWS.saturating_sub(left), truncated }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/master_window/parts/tests.rs"]
mod tests;
