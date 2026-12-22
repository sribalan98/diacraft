//! The language written into a drawing's cells: the document's language, and what a new drawing is made in.
//!
//! The document's language is two cells that always agree (`DocLangID` of the document sheet and the core properties' language), and changing it rewrites no run.
//! A **new** drawing also states the language on its root style, the `LangID` of the `Character` row 0 and the shape's own `LangID`, so that every run with no cell
//! of its own reads it. Nothing of the person's settings goes into a drawing but this one language.

use std::sync::Arc;

use diacraft_doc::lang::Tag;
use diacraft_doc::{Cell, CellAddr, DocError, Document, RowKey, Value};

/// The name of the document's language cell.
const DOC_LANG_ID: &str = "DocLangID";

/// Makes the document's language `tag`: `DocLangID` and the core properties' language, both as the tag in canonical case. No run is rewritten. → whether anything changed.
pub(crate) fn set_document_language(doc: &mut Document, tag: &Tag) -> Result<bool, DocError> {
    let text = tag.as_str();
    let mut changed = false;
    if doc.sheet.cell(DOC_LANG_ID).and_then(|cell| cell.value.as_ref()).map(Value::text) != Some(text) {
        Arc::make_mut(&mut doc.sheet).set_cell(&CellAddr::direct(DOC_LANG_ID), constant(text))?;
        changed = true;
    }
    if doc.props.language.as_deref() != Some(text) {
        Arc::make_mut(&mut doc.props).language = Some(Arc::from(text));
        changed = true;
    }
    Ok(changed)
}

/// Gives a new drawing its language: the document's, and the root style's `Character` row 0 and shape `LangID`. A drawing with no root style gets the document's alone.
pub(crate) fn give_new_drawing(doc: &mut Document, tag: &Tag) -> Result<(), DocError> {
    set_document_language(doc, tag)?;
    let Some(root) = doc.styles.iter().position(|style| style.id == 0) else { return Ok(()) };
    let Some(style) = doc.styles.get_mut(root) else { return Ok(()) };
    let sheet = Arc::make_mut(&mut Arc::make_mut(style).sheet);
    sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), "LangID"), constant(tag.as_str()))?;
    sheet.set_cell(&CellAddr::direct("LangID"), constant(tag.as_str()))?;
    Ok(())
}

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}
