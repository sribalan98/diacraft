//! `meta.xml` written from the model.
//!
//! [`write()`] writes the title, the fields of [`DocProps`] both formats say, each user-defined property, and the fields the reader kept whole
//! ([`diacraft_doc::OdfDoc::meta`]) at their places: typed fields in the schema's order, a kept node after the number of typed fields it came after
//! (`read/kept/keep.rs`). Only a field with a value is written. The generator the model holds is kept while the content is unchanged,
//! DiaCraft's replaces it otherwise, and the dates are the model's: the writer reads no clock. A user-defined property from a VSDX file takes
//! its name, its value and the nearest ODF type ([`odf_custom`]); [`odf_props`] gives what a read of the file gives back.
//!
//! The root keeps the model's attributes and gets the `office`, `meta` and `dc` declarations when it has none; one that binds such a prefix to
//! another namespace is refused in words. The kept nodes are bounded by [`super::bounded`] before a tree is made of them.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{CustomProp, DocProps, Document, Format, Placed, RawNode, is_program_property};

use super::{Declared, WORDS_NAMES, WORDS_SMALL_PART, bounded, ensure_declarations, root_of, set_version};
use crate::limits::Limits;
use crate::package::base::VERSION;
use crate::write::{GENERATOR, WriteError, WriteWork};

use crate::ns::{DC as DC_URI, META as META_URI, OFFICE as OFFICE_URI};

/// The name of the part.
pub(crate) const PART: &str = "meta.xml";

/// The ODF type nearest to a VSDX property's type, read by its local name (`vt:i4` as `i4`): strings are strings, numbers floats, truth values booleans and times (`filetime`) dates; any
/// other type (a blob) is a string, which holds its text exactly.
fn odf_type(vsdx: &str) -> &'static str {
    let local = vsdx.rsplit(':').next().unwrap_or(vsdx);
    match local.to_ascii_lowercase().as_str() {
        "filetime" | "date" => "date",
        "i1" | "i2" | "i4" | "i8" | "int" | "ui1" | "ui2" | "ui4" | "ui8" | "uint" | "r4" | "r8" | "decimal" | "float" | "double" | "number"
        | "cy" => "float",
        "bool" | "boolean" => "boolean",
        _ => "string",
    }
}

/// A user-defined property as `meta.xml` says it, and as the reader gives it back: an ODF property is as it is; a VSDX one is an ODF one with the nearest ODF type and none of VSDX's
/// own attributes.
pub(crate) fn odf_custom(prop: &CustomProp) -> CustomProp {
    match prop.format {
        Format::Odf => prop.clone(),
        Format::Vsdx | Format::Native => CustomProp {
            format: Format::Odf,
            name: Arc::clone(&prop.name),
            value_type: Arc::from(odf_type(&prop.value_type)),
            value: Arc::clone(&prop.value),
            raw: diacraft_doc::RawAttrs::new(),
        },
    }
}

/// Whether a user-defined property goes into the file: every one but what a program writes for itself into a file of another format. One the `.odg` held itself stays.
fn goes_along(prop: &CustomProp) -> bool {
    prop.format == Format::Odf || !is_program_property(&prop.name)
}

/// The user-defined properties as `meta.xml` says them: those that [`goes_along`], as [`odf_custom`] makes them.
pub(crate) fn written(custom: &[CustomProp]) -> impl Iterator<Item = CustomProp> + '_ {
    custom.iter().filter(|p| goes_along(p)).map(odf_custom)
}

/// The properties a read of the file this module writes gives back: every property of the document but what does not go into it, the user-defined ones as [`written`] gives them.
/// The fields ODF has no place for are the caller's to have refused or left out first.
pub(crate) fn odf_props(props: &DocProps) -> DocProps {
    DocProps { custom: written(&props.custom).collect(), ..props.clone() }
}

/// A text element `<name>text</name>`.
fn text_el(name: &str, text: &str) -> El {
    El { name: name.to_owned(), attrs: Vec::new(), children: vec![Node::Text(text.to_owned())] }
}

/// The fields of the document, typed, in the order of the schema, each with a value.
fn typed_fields(doc: &Document) -> Vec<El> {
    let p = &doc.props;
    let mut out = Vec::new();
    let mut put = |name: &str, value: &str| {
        if !value.is_empty() {
            out.push(text_el(name, value));
        }
    };
    put("dc:title", &doc.title);
    put("dc:description", p.description.as_deref().unwrap_or_default());
    put("dc:subject", p.subject.as_deref().unwrap_or_default());
    put("meta:keyword", p.keywords.as_deref().unwrap_or_default());
    put("meta:initial-creator", p.creator.as_deref().unwrap_or_default());
    put("dc:creator", p.last_modified_by.as_deref().unwrap_or_default());
    put("meta:creation-date", p.created.as_deref().unwrap_or_default());
    put("dc:date", p.modified.as_deref().unwrap_or_default());
    put("meta:print-date", p.last_printed.as_deref().unwrap_or_default());
    // The drawing's language is the core language as the model holds it, and, where it holds none, `DocLangID` when that is a language tag.
    let language = p.language.as_deref().map(str::to_owned).or_else(|| crate::lang::declared(doc).map(|tag| tag.to_string()));
    put("dc:language", language.as_deref().unwrap_or_default());
    for (name, value) in summary_copies(p) {
        if let Some(value) = value {
            out.push(El {
                name: "meta:user-defined".to_owned(),
                attrs: vec![
                    ("meta:name".to_owned(), format!("DiaCraft.{name}")),
                    ("meta:value-type".to_owned(), "string".to_owned()),
                    ("dia:summary-property".to_owned(), name.to_owned()),
                ],
                children: vec![Node::Text(value.to_owned())],
            });
        }
    }
    for custom in p.custom.iter().filter(|p| goes_along(p)) {
        let prop = odf_custom(custom);
        let mut attrs = vec![("meta:name".to_owned(), prop.name.to_string())];
        if !prop.value_type.is_empty() {
            attrs.push(("meta:value-type".to_owned(), prop.value_type.to_string()));
        }
        attrs.extend(prop.raw.iter().map(|(k, v)| (k.to_owned(), v.to_owned())));
        out.push(El { name: "meta:user-defined".to_owned(), attrs, children: vec![Node::Text(prop.value.to_string())] });
    }
    out
}

/// Whether the node is a `meta:generator` element, by the prefix the root binds to the meta namespace.
fn is_generator(node: &RawNode, prefixes: &[&str]) -> bool {
    let RawNode::Element(el) = node else { return false };
    el.name.split_once(':').is_some_and(|(prefix, local)| local == "generator" && prefixes.contains(&prefix))
}

/// The category, the company and the manager by the names of their user-defined fields in `meta.xml`, each with its text when it holds some: an empty one rides in DiaCraft's document
/// file alone, as an empty field of `meta.xml` does (`ext::shell`).
fn summary_copies(p: &DocProps) -> [(&'static str, Option<&str>); 3] {
    [
        ("category", p.category.as_deref().filter(|text| !text.is_empty())),
        ("company", p.company.as_deref().filter(|text| !text.is_empty())),
        ("manager", p.manager.as_deref().filter(|text| !text.is_empty())),
    ]
}

/// The prefixes a root binds to the meta namespace.
fn meta_prefixes(declared: &Declared) -> Vec<&str> {
    declared.bound(META_URI)
}

/// `meta.xml` as the model says it. `keep_generator` says to write the generator the model holds as it is (the content is as it was read).
pub(in crate::write) fn write(doc: &Document, keep_generator: bool, limits: &Limits, work: &mut WriteWork) -> Result<Vec<u8>, WriteError> {
    let held = doc.ext.get().map(|d| &d.odf);
    let mut attrs = root_of(held.map(|o| o.roots.as_slice()), PART, VERSION);
    let mut namespaces = vec![("office", OFFICE_URI), ("meta", META_URI), ("dc", DC_URI)];
    if summary_copies(&doc.props).iter().any(|(_, value)| value.is_some()) {
        namespaces.push(("dia", diacraft_doc::DIACRAFT_URN));
    }
    let declared = ensure_declarations(&mut attrs, &namespaces)?;
    set_version(&mut attrs, &declared, OFFICE_URI, VERSION);
    let kept: Vec<&Placed> = held.map(|o| o.meta.iter().collect()).unwrap_or_default();
    work.charge_steps(kept.len().saturating_add(doc.props.custom.len()))?;
    // The whole of what is written is bounded before a tree is made of it: the kept nodes, and the strings of the fields.
    let field_bytes = typed_fields_bytes(doc);
    if !bounded(kept.iter().map(|p| &p.node), usize::try_from(limits.max_small_part_bytes).unwrap_or(usize::MAX).saturating_sub(field_bytes)) {
        return Err(WriteError::Unsupported(WORDS_SMALL_PART));
    }
    let typed = typed_fields(doc);
    let prefixes = meta_prefixes(&declared);
    let holds_generator = kept.iter().any(|p| is_generator(&p.node, &prefixes));
    let own_generator = El { name: "meta:generator".to_owned(), attrs: Vec::new(), children: vec![Node::Text(GENERATOR.to_owned())] };
    let mut children: Vec<Node> = Vec::new();
    // DiaCraft's generator comes first, where the schema puts it, unless the content is as it was read and the model holds one.
    let drop_held = !keep_generator;
    if drop_held || !holds_generator {
        children.push(Node::El(own_generator));
    }
    let mut typed = typed.into_iter();
    let mut written = 0u32;
    for placed in kept.iter().filter(|p| !(drop_held && is_generator(&p.node, &prefixes))) {
        while written < placed.after {
            let Some(field) = typed.next() else { break };
            children.push(Node::El(field));
            written += 1;
        }
        children.push(diacraft_sheetxml::passthrough::node_to_tree(&placed.node));
    }
    children.extend(typed.map(Node::El));
    let holder = El { name: "office:meta".to_owned(), attrs: Vec::new(), children };
    let root = El { name: "office:document-meta".to_owned(), attrs, children: vec![Node::El(holder)] };
    let bytes = diacraft_container::xml::to_bytes(&root, b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", b"\n", true)
        .map_err(|_| WriteError::Unsupported(WORDS_NAMES))?;
    work.charge_copy(bytes.len(), limits)?;
    if bytes.len() as u64 > limits.max_small_part_bytes {
        return Err(WriteError::Unsupported(WORDS_SMALL_PART));
    }
    Ok(bytes)
}

/// The bytes the typed fields come to, for the bound on what is written: the length of every string a field is written from, and a fixed overhead for each field and each property.
fn typed_fields_bytes(doc: &Document) -> usize {
    /// What the name of an element and the punctuation of a field take, at most.
    const FIELD: usize = 64;
    let p = &doc.props;
    let fields = [
        Some(&doc.title),
        p.description.as_ref(),
        p.subject.as_ref(),
        p.keywords.as_ref(),
        p.creator.as_ref(),
        p.last_modified_by.as_ref(),
        p.created.as_ref(),
        p.modified.as_ref(),
        p.last_printed.as_ref(),
        p.language.as_ref(),
        p.category.as_ref(),
        p.company.as_ref(),
        p.manager.as_ref(),
    ];
    let mut total = fields.iter().fold(0usize, |sum, s| sum.saturating_add(s.map_or(0, |s| s.len())).saturating_add(FIELD));
    // The language `DocLangID` says when the model holds no core language.
    total = total.saturating_add(diacraft_doc::lang::MAX_TAG_BYTES);
    for c in &p.custom {
        let raw: usize = c.raw.iter().fold(0usize, |sum, (k, v)| sum.saturating_add(k.len()).saturating_add(v.len()).saturating_add(4));
        total = total
            .saturating_add(c.name.len())
            .saturating_add(c.value_type.len())
            .saturating_add(c.value.len())
            .saturating_add(raw)
            .saturating_add(FIELD);
    }
    total
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/meta/tests.rs"]
mod tests;
