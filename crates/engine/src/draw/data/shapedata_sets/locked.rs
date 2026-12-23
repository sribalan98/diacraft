//! The shapes a set's command writes that are on a locked layer: the command is refused for one. A master's shape is on no page's layer.

use diacraft_doc::{Document, Owner, ShapeRef};

use super::{holds_user, marked};
use crate::draw::{Problem, layers};

/// The holders of the set `name` ([`marked`]), refused when one that the command writes is on a locked layer: every holder, or with `rows` not empty those that hold one of those
/// `User` rows.
pub(super) fn marked_unlocked(doc: &Document, name: &str, rows: &[&str]) -> Result<Vec<(ShapeRef, Vec<String>)>, Problem> {
    let holders = marked(doc, name, false)?;
    let written = holders.iter().map(|(at, _)| at).filter(|at| rows.is_empty() || rows.iter().any(|row| holds_user(doc, at, row)));
    let on_pages = written.filter_map(|at| match at.owner {
        Owner::Page(page) => doc.shape(at).map(|shape| (page, shape.id)),
        _ => None,
    });
    layers::refuse_locked_on_pages(doc, on_pages)?;
    Ok(holders)
}
