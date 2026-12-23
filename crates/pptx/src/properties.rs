//! The three parts of document properties: `docProps/core.xml`, `docProps/app.xml` and, when a drawing has custom properties, `docProps/custom.xml`.

use std::collections::HashSet;

use super::xml::{DECL, attribute, content, write_text};
use diacraft_opc::dates::{is_date_time, is_w3cdtf};

const CORE: &str = "http://schemas.openxmlformats.org/package/2006/metadata/core-properties";
const EXTENDED: &str = "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties";
const CUSTOM: &str = "http://schemas.openxmlformats.org/officeDocument/2006/custom-properties";
const VALUES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes";

/// The program every presentation names.
const APPLICATION: &str = "DiaCraft";
/// The most custom properties a presentation holds. The rest are left out, and the caller is told.
const MAX_CUSTOM: usize = 1_000;
/// The most names of properties left out that are kept for the caller.
const MAX_LEFT_OUT: usize = 20;
/// The most characters of such a name.
const MAX_LEFT_OUT_CHARS: usize = 255;

/// What a presentation says of the document it was made from. A value of `None` is not written, and an empty one is written empty.
#[derive(Clone, Debug, Default)]
pub struct Properties<'a> {
    pub title: &'a str,
    pub subject: Option<&'a str>,
    pub author: Option<&'a str>,
    pub keywords: Option<&'a str>,
    pub comments: Option<&'a str>,
    pub category: Option<&'a str>,
    pub language: Option<&'a str>,
    pub last_editor: Option<&'a str>,
    /// A date and time of XML Schema; any other text is not written.
    pub last_printed: Option<&'a str>,
    /// A date as the Dublin Core writes one; with none, or with any other text, the time of the export.
    pub created: Option<&'a str>,
    pub manager: Option<&'a str>,
    pub company: Option<&'a str>,
    pub hyperlink_base: Option<&'a str>,
    /// The custom properties, in order.
    pub custom: Vec<CustomProperty<'a>>,
    /// The time of the export, `2026-12-12T18:30:00Z`; `None` when there is no clock.
    pub exported_at: Option<&'a str>,
}

/// What a custom property holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomKind {
    Text,
    Number,
    Date,
    YesNo,
}

/// A custom property of the document.
#[derive(Clone, Copy, Debug)]
pub struct CustomProperty<'a> {
    pub name: &'a str,
    /// `None` for a kind a presentation has no place for: the property is left out.
    pub kind: Option<CustomKind>,
    pub value: &'a str,
}

/// The custom properties as a presentation holds them.
pub(crate) struct Custom {
    /// `docProps/custom.xml`; `None` when there is no property to write.
    pub(crate) part: Option<String>,
    /// The names of those that were left out, the first [`MAX_LEFT_OUT`].
    pub(crate) left_out: Vec<String>,
}

fn element(out: &mut String, name: &str, text: Option<&str>) {
    if let Some(text) = text {
        write_text(out, format_args!("<{name}>{}</{name}>", content(text)));
    }
}

/// `docProps/core.xml`.
pub(crate) fn core(properties: &Properties<'_>) -> String {
    let mut xml = format!(
        r#"{DECL}<cp:coreProperties xmlns:cp="{CORE}" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#,
    );
    element(&mut xml, "dc:title", Some(properties.title));
    element(&mut xml, "dc:subject", properties.subject);
    element(&mut xml, "dc:creator", properties.author);
    element(&mut xml, "cp:keywords", properties.keywords);
    element(&mut xml, "dc:description", properties.comments);
    element(&mut xml, "cp:lastModifiedBy", properties.last_editor);
    element(&mut xml, "cp:lastPrinted", properties.last_printed.filter(|date| is_date_time(date)));
    let exported_at = properties.exported_at.filter(|date| is_date_time(date));
    let created = properties.created.filter(|date| is_w3cdtf(date)).or(exported_at);
    for (name, date) in [("created", created), ("modified", exported_at)] {
        if let Some(date) = date {
            write_text(&mut xml, format_args!(r#"<dcterms:{name} xsi:type="dcterms:W3CDTF">{}</dcterms:{name}>"#, content(date)));
        }
    }
    element(&mut xml, "cp:category", properties.category);
    element(&mut xml, "dc:language", properties.language);
    xml.push_str("</cp:coreProperties>");
    xml
}

/// `docProps/app.xml` up to the counts of slides, which [`app_end`] adds when they are known.
pub(crate) fn app(properties: &Properties<'_>) -> String {
    let mut xml = format!(r#"{DECL}<Properties xmlns="{EXTENDED}">"#);
    element(&mut xml, "Manager", properties.manager);
    element(&mut xml, "Company", properties.company);
    element(&mut xml, "HyperlinkBase", properties.hyperlink_base);
    element(&mut xml, "Application", Some(APPLICATION));
    xml
}

pub(crate) fn app_end(mut app: String, slides: usize, hidden: usize) -> String {
    write_text(&mut app, format_args!("<Slides>{slides}</Slides><HiddenSlides>{hidden}</HiddenSlides></Properties>"));
    app
}

pub(crate) fn custom(properties: &[CustomProperty<'_>]) -> Custom {
    let mut rows = String::new();
    let mut left_out = Vec::new();
    // The names written, letter case set aside: a presentation program takes no two that are the same then.
    let mut names = HashSet::new();
    for property in properties {
        let name = attribute(property.name);
        let kind = property.kind.filter(|_| !name.is_empty() && names.len() < MAX_CUSTOM && names.insert(name.to_lowercase()));
        let Some(kind) = kind else {
            if left_out.len() < MAX_LEFT_OUT {
                left_out.push(property.name.chars().take(MAX_LEFT_OUT_CHARS).collect());
            }
            continue;
        };
        let (value_type, value) = typed(kind, property.value);
        // The first number a property may have is 2, and each has its own.
        let pid = names.len().saturating_add(1);
        write_text(
            &mut rows,
            format_args!(
                r#"<property fmtid="{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}" pid="{pid}" name="{name}"><vt:{value_type}>{value}</vt:{value_type}></property>"#
            ),
        );
    }
    let part = (!rows.is_empty()).then(|| format!(r#"{DECL}<Properties xmlns="{CUSTOM}" xmlns:vt="{VALUES}">{rows}</Properties>"#));
    Custom { part, left_out }
}

/// The type and the content of a property's value: a value that does not read as its kind is a text.
fn typed(kind: CustomKind, value: &str) -> (&'static str, String) {
    let plain = value.trim();
    let read = match kind {
        CustomKind::Text => None,
        CustomKind::Number => plain.parse::<f64>().ok().filter(|n| n.is_finite()).map(|n| match whole(n) {
            Some(n) => ("i4", n.to_string()),
            None => ("r8", plain.to_owned()),
        }),
        CustomKind::Date => is_date_time(value).then(|| ("filetime", plain.to_owned())),
        CustomKind::YesNo => match plain {
            "true" | "1" => Some(("bool", "true".to_owned())),
            "false" | "0" => Some(("bool", "false".to_owned())),
            _ => None,
        },
    };
    read.unwrap_or_else(|| ("lpwstr", content(value)))
}

/// `number` as a whole number of 32 bits, when it is one.
pub(crate) fn whole(number: f64) -> Option<i32> {
    // The cast is exact: the number is whole and in range.
    (number >= f64::from(i32::MIN) && number <= f64::from(i32::MAX) && number.trunc() == number).then_some(number as i32)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/pptx/src/properties/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/pptx/src/properties/kani_proofs.rs"]
mod kani_proofs;
