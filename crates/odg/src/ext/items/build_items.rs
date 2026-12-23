//! The items the writer makes of a model, by the phases of [`build`]: the document, the parts and custom properties, the validation, the shape data sets, the data sets, the pages and the styles.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::Node;
use diacraft_doc::{Document, Format, Part, is_macro_part, is_object_part, is_program_property};
use diacraft_sheetxml::model::{BlobId, MemBlobs, encode, encode_page, encode_style};

use super::{Blob, Built, FOLDER, MAX_CARRIED_ENTRIES, NoSink, document_fp, item, refused};
use crate::ext::shell;
use crate::write::WriteError;

/// The document's own data.
pub(super) fn document_data(doc: &Document, b: &mut Built) -> Result<(), WriteError> {
    if let Some(shell) = shell::document_shell(doc) {
        let encoded = encode(&shell, &mut NoSink).map_err(refused)?;
        b.elements.push(item("document", Vec::new(), Some(document_fp(doc)), encoded.document));
        b.classes.push("document data");
    }
    Ok(())
}

/// The user-defined properties of the other formats that DiaCraft's document file carries: not what a program writes into a file for itself.
pub(super) fn carried_properties(doc: &Document) -> Vec<diacraft_doc::CustomProp> {
    doc.props.custom.iter().filter(|c| c.format != Format::Odf && !is_program_property(&c.name)).cloned().collect()
}

/// The parts and the custom properties of the other formats: one item, with no stamp.
pub(super) fn parts_data(doc: &Document, parts: &[Arc<Part>], sink: &mut MemBlobs, b: &mut Built) -> Result<(), WriteError> {
    let custom = carried_properties(doc);
    if !parts.is_empty() || !custom.is_empty() {
        let mut shell = Document::empty();
        shell.parts = diacraft_doc::SharedVec::from_vec(parts.to_vec());
        shell.props = Arc::new(diacraft_doc::DocProps { custom, ..diacraft_doc::DocProps::default() });
        let mut encoded = encode(&shell, sink).map_err(refused)?;
        // The records of the list name each entry by the path of its entry in the package.
        for node in &mut encoded.document.children {
            if let Node::El(record) = node
                && record.name.rsplit(':').next() == Some("blob")
            {
                let id: u32 = record.attrs.iter().find(|(k, _)| k == "id").and_then(|(_, v)| v.parse().ok()).unwrap_or(0);
                let media = sink.entry(BlobId(id)).map(|(_, m)| m.to_owned()).unwrap_or_default();
                let path = format!("{FOLDER}blob{id}.{}", diacraft_sheetxml::model::blob_extension(&media));
                match record.attrs.iter_mut().find(|(k, _)| k == "path") {
                    Some(slot) => slot.1 = path,
                    None => record.attrs.push(("path".to_owned(), path)),
                }
            }
        }
        for id in 0..sink.len() {
            let Some((bytes, media)) = u32::try_from(id).ok().and_then(|id| sink.entry(BlobId(id))) else { continue };
            b.blobs.push(Blob {
                name: format!("{FOLDER}blob{id}.{}", diacraft_sheetxml::model::blob_extension(media)),
                media_type: media.to_owned(),
                bytes: Arc::clone(bytes),
            });
        }
        if b.blobs.len() > MAX_CARRIED_ENTRIES {
            return Err(WriteError::Limit { what: "entries of DiaCraft's own that one .odg can carry", max: MAX_CARRIED_ENTRIES as u64 });
        }
        b.macros = parts.iter().any(|p| is_macro_part(p));
        b.objects = parts.iter().any(|p| is_object_part(p));
        if parts.iter().any(|p| !is_macro_part(p) && !is_object_part(p)) || !shell.props.custom.is_empty() {
            b.classes.push("package parts");
        }
        if b.macros {
            b.classes.push("macro project");
        }
        if b.objects {
            b.classes.push("embedded objects");
        }
        b.elements.push(item("parts", Vec::new(), None, encoded.document));
    }
    Ok(())
}

/// The validation: an item of its own, with no stamp, as the parts are.
pub(super) fn validation_data(doc: &Document, b: &mut Built) -> Result<(), WriteError> {
    if !doc.validation.is_empty() || doc.validation.part.is_some() {
        let mut shell = Document::empty();
        shell.validation = Arc::clone(&doc.validation);
        let encoded = encode(&shell, &mut NoSink).map_err(refused)?;
        b.elements.push(item("validation", Vec::new(), None, encoded.document));
        b.classes.push("diagram validation");
    }
    Ok(())
}

/// The shape data sets (OpenDocument has no place for them): an item of its own, with no stamp. They are data of the drawing, and the
/// note names them so.
pub(super) fn shape_data_sets_data(doc: &Document, b: &mut Built) -> Result<(), WriteError> {
    if !doc.shape_data_sets.is_empty() {
        let mut shell = Document::empty();
        shell.shape_data_sets = Arc::clone(&doc.shape_data_sets);
        let encoded = encode(&shell, &mut NoSink).map_err(refused)?;
        b.elements.push(item("shape-data-sets", Vec::new(), None, encoded.document));
        if !b.classes.contains(&"document data") {
            b.classes.push("document data");
        }
    }
    Ok(())
}

/// The data sets, which an `.odg` has no place for: an item of their own, with no stamp, as the validation is.
pub(super) fn data_sets_data(doc: &Document, b: &mut Built) -> Result<(), WriteError> {
    if !doc.data_sets.is_unused() {
        let mut shell = Document::empty();
        shell.data_sets = Arc::clone(&doc.data_sets);
        let encoded = encode(&shell, &mut NoSink).map_err(refused)?;
        b.elements.push(item("data-recordsets", Vec::new(), None, encoded.document));
        if !b.classes.contains(&"document data") {
            b.classes.push("document data");
        }
    }
    Ok(())
}

/// The pages, by name and number among the pages of the name.
pub(super) fn pages_data(doc: &Document, b: &mut Built) -> Result<(), WriteError> {
    let mut seen: HashMap<&str, u32> = HashMap::new();
    for page in doc.pages.iter() {
        let count = seen.entry(&*page.name).or_insert(0);
        *count = count.saturating_add(1);
        let nth = *count;
        if let Some(shell) = shell::page_shell(page) {
            let fragment = encode_page(&shell, &mut NoSink).map_err(refused)?;
            let mut keys = vec![("name".to_owned(), page.name.to_string())];
            if nth > 1 {
                keys.push(("nth".to_owned(), nth.to_string()));
            }
            b.elements.push(item("page", keys, None, fragment));
            if !b.classes.contains(&"page data") {
                b.classes.push("page data");
            }
        }
    }
    Ok(())
}

/// The style sheets, by the name the file holds them by, else by their number.
pub(super) fn styles_data(doc: &Document, b: &mut Built) -> Result<(), WriteError> {
    let mut names: HashMap<&str, u32> = HashMap::new();
    for style in doc.styles.iter() {
        if let Some(n) = style.name_u.as_deref() {
            *names.entry(n).or_insert(0) += 1;
        }
    }
    for (at, style) in doc.styles.iter().enumerate() {
        let Some(shell) = shell::style_shell(style) else { continue };
        let fragment = encode_style(&shell, &mut NoSink).map_err(refused)?;
        // The root has no element of its own: it is keyed by its place (what the element of a VSDX file's root held that no field reads rides like any other style's).
        let keys = match style.name_u.as_deref() {
            _ if at == 0 => vec![("root".to_owned(), "1".to_owned())],
            Some(n) if names.get(n) == Some(&1) => vec![("name".to_owned(), n.to_owned())],
            _ => vec![("id".to_owned(), style.id.to_string())],
        };
        b.elements.push(item("style", keys, None, fragment));
        if !b.classes.contains(&"style data") {
            b.classes.push("style data");
        }
    }
    Ok(())
}
