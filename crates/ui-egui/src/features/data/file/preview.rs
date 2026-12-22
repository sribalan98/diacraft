//! What `data.preview` answered.

use serde_json::Value;

/// What `data.preview` answered.
#[derive(Clone, Debug, Default)]
pub(crate) struct Preview {
    pub choices: Vec<Choice>,
    pub selection: Option<String>,
    /// The selection is a named range, not a worksheet of the same name.
    pub named_range: bool,
    pub delimiter: Option<String>,
    pub encoding: Option<String>,
    pub encoding_label: Option<String>,
    pub headings: Vec<String>,
    /// The first rows, a blank cell as an empty text.
    pub rows: Vec<Vec<String>>,
    pub row_count: usize,
    /// The headings of the key an import would take; empty for the order of the rows.
    pub key: Vec<String>,
    /// The reader's words when it refused the file or the selection.
    pub refusal: Option<String>,
}

/// One table of a file as the preview lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Choice {
    pub name: String,
    /// What the person reads: the name, and for a named range the sheet it is on.
    pub label: String,
    /// What `data.import`'s `selection` takes for it.
    pub selection: String,
    /// The worksheet its cells are on.
    pub sheet: String,
    pub worksheet: bool,
}

impl Preview {
    pub(super) fn of(answer: &Value) -> Preview {
        let entries: Vec<&Value> = answer["choices"].as_array().into_iter().flatten().collect();
        let ranges: Vec<&str> = entries.iter().filter(|e| e["kind"] == "named_range").filter_map(|e| e["name"].as_str()).collect();
        Preview {
            choices: entries.iter().filter(|e| e["kind"] != "text").map(|e| choice_of(e, &ranges)).collect(),
            selection: text_of(&answer["selection"]),
            named_range: answer["named_range"].as_bool().unwrap_or(false),
            delimiter: text_of(&answer["delimiter"]),
            encoding: text_of(&answer["encoding"]),
            encoding_label: text_of(&answer["encoding_label"]),
            headings: answer["columns"].as_array().into_iter().flatten().filter_map(|c| text_of(&c["heading"])).collect(),
            rows: answer["rows"].as_array().into_iter().flatten().map(texts_of).collect(),
            row_count: answer["row_count"].as_u64().and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
            key: texts_of(&answer["key"]["columns"]),
            refusal: text_of(&answer["refusal"]),
        }
    }
}

fn text_of(value: &Value) -> Option<String> {
    value.as_str().map(str::to_owned)
}

fn texts_of(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(|v| v.as_str().unwrap_or_default().to_owned()).collect()
}

fn choice_of(entry: &Value, names: &[&str]) -> Choice {
    let name = entry["name"].as_str().unwrap_or_default().to_owned();
    let sheet = entry["sheet"].as_str().unwrap_or_default().to_owned();
    let worksheet = entry["kind"] == "worksheet";
    // A name a sheet keeps to itself and that another sheet has too is told apart by its sheet.
    let shared = !worksheet && names.iter().filter(|other| other.eq_ignore_ascii_case(&name)).count() > 1;
    let selection = match entry["scope"].as_str() {
        Some(scope) if shared => format!("{scope}!{name}"),
        _ => name.clone(),
    };
    let label = if worksheet { name.clone() } else { format!("{name} (range of {sheet})") };
    Choice { name, label, selection, sheet, worksheet }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/file/preview/tests.rs"]
mod tests;
