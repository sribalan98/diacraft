//! The reference that lets a link's sub-address follow the page it names.
//!
//! A link of this drawing has no address, and its `SubAddress` names a page, or a shape of a page after a slash. The cell of such a link holds the formula
//! `Pages[<NameU of the page>]!ThePage!PAGENAME()`, with `&"/<shape>"` after it for a shape, and the text as its value: a rename of the page changes the text.
//! The cell stays plain text when the link has an address (the sub-address is then a fragment), when the text names no page of the drawing, when the text has blanks at its
//! ends, and when no reference finds the page by the name it is written with.

use std::sync::Arc;

use diacraft_doc::{CellEdit, Document, Value};
use diacraft_formula::{Formula, page_index_text};

use crate::draw::links::{PageNamed, page_in};

/// The edit that writes the `SubAddress` of a link whose `Address` is `address`: the formula that names the page when `sub_address` names one of this drawing, else the text alone.
/// The value is `sub_address` either way.
pub(in crate::draw) fn sub_address_edit(doc: &Document, address: &str, sub_address: &str) -> CellEdit {
    let value = Value::from_text(sub_address);
    match reference(doc, address, sub_address) {
        Some(formula) => CellEdit::Formula { formula: Arc::new(formula), value: Some(value) },
        None => CellEdit::Value(value),
    }
}

/// The formula that reads the name of the page `sub_address` names, and a shape's name after it; `None` when the cell is to hold the text alone.
fn reference(doc: &Document, address: &str, sub_address: &str) -> Option<Formula> {
    if !address.trim().is_empty() || sub_address.is_empty() || sub_address.trim() != sub_address {
        return None;
    }
    let PageNamed { page, shape, .. } = page_in(doc, sub_address)?;
    let page = doc.page(page)?;
    // The reference finds the first page of the list that has the name as its `NameU` or its `Name`: the name written is one that finds this page.
    let finds = |name: &str| doc.pages.iter().find(|p| p.name_u.as_deref() == Some(name) || &*p.name == name).map(|p| p.id) == Some(page.id);
    let index = [page.name_u.as_deref(), Some(&*page.name)].into_iter().flatten().find(|name| finds(name))?;
    let mut source = format!("Pages{}!ThePage!PAGENAME()", page_index_text(index));
    if let Some(shape) = shape {
        source.push_str("&\"/");
        source.push_str(&shape.replace('"', "\"\""));
        source.push('"');
    }
    let formula = diacraft_formula::parse(&source);
    formula.is_parsed().then_some(formula)
}
