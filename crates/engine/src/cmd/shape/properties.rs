//! Document metadata; the format writers use the same fields as the dialog and commands.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{CustomProp, DocProps, Document, Format, Part, RawAttrs, is_program_property};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::known_keys;
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::error::{Result, bad, failed};

const READ: &str = "document.properties";
const EDIT: &str = "document.set_properties";
const MAX_PROPERTY_CHARS: usize = 8_192;
const MAX_NAME_CHARS: usize = 255;
const MAX_CUSTOM: usize = 256;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "document.properties", "Document Properties", ["File"], None, "none", has_document, read),
        cmd!(
            "document.set_properties",
            "Set Document Properties",
            ["File"],
            None,
            "title: optional text; subject: optional text; author: optional text; manager: optional text; company: optional text; category: optional text; keywords: optional text; comments: optional text; custom: optional array of up to 256 operations, add {name,type,value}, change {index,name,type,value}, or remove {index,remove:true}. The index is zero-based in the original document.properties response. Types are text, number, date or yes_no",
            has_document,
            edit
        ),
    ]
}

fn read(s: &mut Session, _: &Value) -> Result<Value> {
    s.document().map(answer).ok_or_else(|| failed(READ, "no document open"))
}

/// The custom properties a person gave the drawing, each with its place in the list: what a program writes into a file for itself stays there unlisted.
fn persons(custom: &[CustomProp]) -> impl Iterator<Item = (usize, &CustomProp)> {
    custom.iter().enumerate().filter(|(_, prop)| !is_program_property(&prop.name))
}

fn answer(doc: &Document) -> Value {
    let props = &*doc.props;
    let custom: Vec<Value> = persons(&props.custom)
        .take(MAX_CUSTOM)
        .enumerate()
        .map(|(index, (_, prop))| {
            let kind = kind_of(&prop.value_type);
            json!({
                "index": index,
                "name": prop.name.chars().take(MAX_NAME_CHARS).collect::<String>(),
                "type": kind.unwrap_or("unsupported"),
                "value": prop.value.chars().take(MAX_PROPERTY_CHARS).collect::<String>(),
                "editable": kind.is_some() && prop.name.chars().take(MAX_NAME_CHARS + 1).count() <= MAX_NAME_CHARS
                    && prop.value.chars().take(MAX_PROPERTY_CHARS + 1).count() <= MAX_PROPERTY_CHARS,
            })
        })
        .collect();
    let mut result = json!({"custom":custom,"custom_total":persons(&props.custom).count()});
    let mut readonly = Vec::new();
    for (field, value) in [
        ("title", Some(doc.title.as_ref())),
        ("subject", props.subject.as_deref()),
        ("author", props.creator.as_deref()),
        ("manager", props.manager.as_deref()),
        ("company", props.company.as_deref()),
        ("category", props.category.as_deref()),
        ("keywords", props.keywords.as_deref()),
        ("comments", props.description.as_deref()),
    ] {
        let value = value.map(|value| {
            if value.chars().take(MAX_PROPERTY_CHARS + 1).count() > MAX_PROPERTY_CHARS {
                readonly.push(field);
            }
            value.chars().take(MAX_PROPERTY_CHARS).collect::<String>()
        });
        result[field] = json!(value);
    }
    result["readonly"] = json!(readonly);
    result
}

/// The part of custom properties of a VSDX file that says more than the list of [`DocProps::custom`] can (a property of many values, a comment): the reader keeps it as bytes, and the list is
/// empty.
pub(crate) fn held_custom(doc: &Document) -> Option<&Part> {
    let custom = "application/vnd.openxmlformats-officedocument.custom-properties+xml";
    doc.parts.iter().find(|part| part.format == Format::Vsdx && part.media_type.eq_ignore_ascii_case(custom)).map(|part| &**part)
}

fn edit(s: &mut Session, params: &Value) -> Result<Value> {
    s.edit_if("Document Properties", |doc| {
        let (before_title, before_props) = (Arc::clone(&doc.title), Arc::clone(&doc.props));
        let title = field(params, "title", MAX_PROPERTY_CHARS)?;
        let custom = params
            .get("custom")
            .filter(|value| !value.is_null())
            .map(|value| value.as_array().ok_or_else(|| bad(EDIT, "custom must be an array of operations")))
            .transpose()?;
        if custom.is_some_and(|entries| !entries.is_empty()) && held_custom(doc).is_some() {
            return Err(bad(EDIT, "the drawing's custom properties are opaque and must be preserved unchanged"));
        }
        if !params.as_object().is_none_or(|fields| fields.is_empty())
            && doc.parts.iter().any(|part| part.format == Format::Odf && part.name.trim_start_matches('/') == "meta.xml")
        {
            return Err(bad(EDIT, "the drawing's metadata is opaque and must be preserved unchanged"));
        }
        let props = Arc::make_mut(&mut doc.props);
        for (key, slot) in [
            ("subject", &mut props.subject),
            ("author", &mut props.creator),
            ("manager", &mut props.manager),
            ("company", &mut props.company),
            ("category", &mut props.category),
            ("keywords", &mut props.keywords),
            ("comments", &mut props.description),
        ] {
            if let Some(value) = field(params, key, MAX_PROPERTY_CHARS)? {
                *slot = (!value.is_empty()).then_some(value);
            }
        }
        if let Some(value) = title {
            doc.title = value;
        }
        if let Some(entries) = custom {
            change_custom(props, entries)?;
        }
        let changed = doc.title != before_title || doc.props != before_props;
        Ok((answer(doc), changed))
    })
}

fn field(params: &Value, key: &str, limit: usize) -> Result<Option<Arc<str>>> {
    let Some(value) = optional_text(params, key, EDIT)? else { return Ok(None) };
    if value.chars().take(limit + 1).count() > limit || value.chars().any(refused_char) {
        return Err(bad(EDIT, format!("{key} must have at most {limit} characters and no control characters")));
    }
    Ok(Some(Arc::from(value)))
}

/// Whether a property's text may not hold `c`: a control character other than a tab, a carriage return and a line feed (a pasted Windows line end is kept), and the two
/// non-characters XML 1.0 cannot hold. What is left is a character every format the properties are written to holds.
fn refused_char(c: char) -> bool {
    matches!(c, '\u{fffe}' | '\u{ffff}') || (c.is_control() && !matches!(c, '\t' | '\r' | '\n'))
}

/// What a custom property of the type `ty` holds, as the answer names it. `None` for a type no command edits.
pub(crate) fn kind_of(ty: &str) -> Option<&'static str> {
    match ty.rsplit(':').next().unwrap_or_default() {
        "" | "lpwstr" | "lpstr" | "bstr" | "string" => Some("text"),
        "i1" | "i2" | "i4" | "i8" | "ui1" | "ui2" | "ui4" | "ui8" | "int" | "uint" | "r4" | "r8" | "decimal" | "float" => Some("number"),
        "filetime" | "date" => Some("date"),
        "bool" | "boolean" => Some("yes_no"),
        _ => None,
    }
}

fn change_custom(props: &mut DocProps, entries: &[Value]) -> Result<()> {
    if entries.len() > MAX_CUSTOM {
        return Err(bad(EDIT, "at most 256 custom operations can be applied at once"));
    }
    // The index of an operation is a property's place among those the answer listed; the sets below hold places in the drawing's list.
    let listed: Vec<usize> = persons(&props.custom).map(|(at, _)| at).collect();
    let mut held = listed.len();
    let mut next_pid = props.custom.iter().filter_map(|prop| prop.raw.get("pid").and_then(|id| id.parse::<u32>().ok())).max().unwrap_or(1);
    let mut changed = BTreeSet::new();
    let mut removed = BTreeSet::new();
    for edit in entries {
        if let Some(map) = edit.as_object() {
            known_keys(
                map,
                &["index", "name", "type", "value", "remove"],
                "a custom property",
                "it takes index, name, type, value and remove",
                EDIT,
            )?;
        }
        let position = match edit.get("index") {
            None => None,
            Some(value) => {
                let at = value
                    .as_u64()
                    .and_then(|index| usize::try_from(index).ok())
                    .and_then(|index| listed.get(index).copied())
                    .ok_or_else(|| bad(EDIT, "a custom property index must name an original property"))?;
                if !changed.insert(at) {
                    return Err(bad(EDIT, "a custom property can only be edited once in an operation"));
                }
                Some(at)
            }
        };
        let old = position.and_then(|index| props.custom.get(index));
        if old.is_some_and(|property| kind_of(&property.value_type).is_none()) {
            return Err(bad(EDIT, "an unsupported custom property cannot be changed"));
        }
        if edit.get("remove") == Some(&Value::Bool(true)) {
            let index = position.ok_or_else(|| bad(EDIT, "removing a custom property needs its index"))?;
            removed.insert(index);
            continue;
        }
        let mut property = new_value(edit, old)?;
        if let Some(index) = position {
            let slot = props.custom.get_mut(index).ok_or_else(|| bad(EDIT, "a custom property changed while it was edited"))?;
            *slot = property;
        } else {
            if held.saturating_sub(removed.len()) >= MAX_CUSTOM {
                return Err(bad(EDIT, "this drawing already has 256 or more custom properties"));
            }
            held = held.saturating_add(1);
            next_pid = next_pid
                .checked_add(1)
                .filter(|id| i32::try_from(*id).is_ok())
                .ok_or_else(|| bad(EDIT, "no custom property identifier is available"))?;
            property.raw.push("fmtid", "{D5CDD505-2E9C-101B-9397-08002B2CF9AE}");
            property.raw.push("pid", &next_pid.to_string());
            props.custom.push(property);
        }
    }
    for index in removed.into_iter().rev() {
        props.custom.remove(index);
    }
    Ok(())
}

fn new_value(edit: &Value, old: Option<&CustomProp>) -> Result<CustomProp> {
    let required = |key, limit| field(edit, key, limit)?.ok_or_else(|| bad(EDIT, format!("a custom property needs {key}")));
    let name = required("name", MAX_NAME_CHARS)?;
    if name.trim().is_empty() {
        return Err(bad(EDIT, "a custom property needs a name"));
    }
    if is_program_property(&name) {
        return Err(bad(EDIT, "programs write a property of that name into a file for themselves; give the property another name"));
    }
    let kind = required("type", 12)?;
    let value = required("value", MAX_PROPERTY_CHARS)?;
    if let Some(old) = old.filter(|property| kind_of(&property.value_type) == Some(kind.as_ref()) && property.value == value) {
        return Ok(CustomProp { name, ..old.clone() });
    }
    let format = old.map_or(Format::Vsdx, |property| property.format);
    let (vsdx, odf, value) = match &*kind {
        "text" => ("vt:lpwstr", "string", value),
        "number" => {
            if !value.parse::<f64>().is_ok_and(f64::is_finite) {
                return Err(bad(EDIT, "a number custom property needs a finite number"));
            }
            ("vt:r8", "float", value)
        }
        "yes_no" if matches!(&*value, "true" | "false") => ("vt:bool", "boolean", value),
        "yes_no" => return Err(bad(EDIT, "a yes/no custom property takes true or false")),
        "date" => {
            let date = if let Ok(date) = value.parse::<jiff::civil::Date>() {
                format!("{date}T00:00:00Z")
            } else {
                value.parse::<jiff::Timestamp>().map_err(|_| bad(EDIT, "a date must be YYYY-MM-DD or an ISO timestamp"))?.to_string()
            };
            ("vt:filetime", "date", Arc::from(date))
        }
        _ => return Err(bad(EDIT, "custom type must be text, number, date or yes_no")),
    };
    Ok(CustomProp {
        format,
        name,
        value_type: Arc::from(if format == Format::Odf { odf } else { vsdx }),
        value,
        raw: old.map_or_else(RawAttrs::new, |property| property.raw.clone()),
    })
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/cmd/shape/properties/kani_proofs.rs"]
mod kani_proofs;
