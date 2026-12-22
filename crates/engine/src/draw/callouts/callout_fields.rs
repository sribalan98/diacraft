//! The data a data callout shows (S-R8). The three data callouts of the Callouts stencil tie to a shape
//! as the gallery's callouts do (`callouts.rs`) and show the Shape Data rows a person picks, each as its label, a separator and the value.
//!
//! Our rule: the reference's choosing dialog is an add-in's, which no tester saw; the spec asks for a dialog and a command of DiaCraft's own. The choice is the callout's
//! own `User` rows `DiaCraftCalloutRows` (the rows' names in the order shown, apart at semicolons), `DiaCraftCalloutSeparator` and `DiaCraftCalloutLabels`. The callout's text is made of
//! them: for each row the label and the separator (both left out when labels are off) and a **field** whose formula reads the tied shape's value (`Sheet.<id>!Prop.<row>`) through the
//! row's own format, one line each. A change of the tied shape's data is shown at once (the fields are refreshed with the data graphics' tags); a row the shape no longer holds shows nothing.
//! At most [`MAX_CHOSEN`] rows, and a separator of [`MAX_SEPARATOR_CHARS`] characters.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeRef, Text, TextPart, Value};

use crate::draw::callouts::{self, effective_user_text};
use crate::draw::shapedata::{self, Kind};
use crate::draw::{Problem, fields, require_shape, shape_mut};

/// The `User` row a data callout's master holds: it says the shape is a data callout.
pub(crate) const MARK_ROW: &str = "DiaCraftDataCallout";
/// The rows chosen, apart at semicolons.
pub(crate) const ROWS_ROW: &str = "DiaCraftCalloutRows";
/// What stands between a label and its value.
const SEPARATOR_ROW: &str = "DiaCraftCalloutSeparator";
/// Whether the labels are shown.
const LABELS_ROW: &str = "DiaCraftCalloutLabels";

/// The separator a callout has until one is given.
const DEFAULT_SEPARATOR: &str = ": ";
/// The most rows a callout shows.
pub const MAX_CHOSEN: usize = 32;
/// The most characters a separator holds.
pub const MAX_SEPARATOR_CHARS: usize = 16;

/// A Shape Data row of the tied shape, as the dialog offers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub row: String,
    pub label: String,
    pub shown: String,
    pub chosen: bool,
}

/// What a data callout shows and could show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub target: u32,
    /// The tied shape's rows that are not hidden, in the order Shape Data lists them.
    pub rows: Vec<Choice>,
    /// The chosen rows, in the order shown.
    pub chosen: Vec<String>,
    pub separator: String,
    pub labels: bool,
}

/// What [`set`] is asked: each part left out stays as it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub rows: Option<Vec<String>>,
    pub separator: Option<String>,
    pub labels: Option<bool>,
}

fn split(rows: &str) -> Vec<String> {
    rows.split(';').filter(|r| !r.is_empty()).take(MAX_CHOSEN).map(str::to_owned).collect()
}

/// What the data callout `id` shows and could show: refused in words for a shape that is no data callout and for one tied to no shape.
pub fn state(doc: &Document, page: u32, id: u32) -> Result<State, Problem> {
    let at = require_shape(doc, page, id)?;
    if effective_user_text(doc, &at, MARK_ROW).is_none() {
        return Err(Problem::bad(format!("shape {id} is not a data callout: drop one of the three data callouts of the Callouts stencil")));
    }
    let target = callouts::info(doc, page, id)?.target.ok_or_else(|| {
        Problem::failed(format!("callout {id} points at no shape: tie it to a shape first (drag its handle onto one, or callout.attach)"))
    })?;
    let listed = shapedata::read_fields(doc, page, target)?;
    let chosen = split(&effective_user_text(doc, &at, ROWS_ROW).unwrap_or_default());
    let picked: HashSet<&str> = chosen.iter().map(String::as_str).collect();
    let rows = listed
        .fields
        .iter()
        .filter(|f| !f.invisible)
        .map(|f| Choice {
            row: f.row.clone(),
            label: if f.label.is_empty() { f.row.clone() } else { f.label.clone() },
            shown: f.shown.clone(),
            chosen: picked.contains(f.row.as_str()),
        })
        .collect();
    let separator = effective_user_text(doc, &at, SEPARATOR_ROW).unwrap_or_else(|| DEFAULT_SEPARATOR.to_owned());
    let labels = effective_user_text(doc, &at, LABELS_ROW).is_none_or(|v| v != "0");
    Ok(State { target, rows, chosen, separator, labels })
}

/// The formula of the field that shows row `row` of shape `target`: a date never set is a plain 0, which shows nothing, and a row gone shows nothing.
fn field_formula(target: u32, row: &str, kind: Kind) -> String {
    let value = format!("Sheet.{target}!Prop.{row}");
    if kind == Kind::Date { format!("IFERROR(IF({value}=0,\"\",{value}),\"\")") } else { format!("IFERROR({value},\"\")") }
}

/// Puts the chosen rows on the data callout `id` as its words → whether anything changed.
pub fn set(doc: &mut Document, page: u32, id: u32, request: &Request) -> Result<bool, Problem> {
    let now = state(doc, page, id)?;
    if request.rows.as_ref().is_some_and(|rows| rows.len() > MAX_CHOSEN) {
        return Err(Problem::bad(format!("a callout shows at most {MAX_CHOSEN} rows")));
    }
    let separator = request.separator.clone().unwrap_or_else(|| now.separator.clone());
    if separator.chars().count() > MAX_SEPARATOR_CHARS || separator.chars().any(|c| c == '\n' || c == '\r') {
        return Err(Problem::bad(format!("a separator is one line of at most {MAX_SEPARATOR_CHARS} characters")));
    }
    let labels = request.labels.unwrap_or(now.labels);
    let listed = shapedata::read_fields(doc, page, now.target)?;
    // Rows asked for must be there; rows the callout showed already and the shape holds no more are left out.
    let (names, asked) = match &request.rows {
        Some(rows) => (rows, true),
        None => (&now.chosen, false),
    };
    let mut seen = HashSet::new();
    let mut wanted = Vec::with_capacity(names.len());
    for name in names {
        let Some(field) = listed.fields.iter().find(|f| f.row.eq_ignore_ascii_case(name)) else {
            if asked {
                return Err(Problem::bad(format!("shape {} has no Shape Data row \"{}\"", now.target, crate::error::shown(name))));
            }
            continue;
        };
        if seen.insert(field.row.clone()) {
            wanted.push(field.clone());
        }
    }
    let rows_text = wanted.iter().map(|f| f.row.as_str()).collect::<Vec<_>>().join(";");
    if rows_text == now.chosen.join(";") && separator == now.separator && labels == now.labels {
        return Ok(false);
    }
    let before = doc.clone();
    let at = require_shape(doc, page, id)?;
    {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the callout went away"))?;
        shape.text = Some(Arc::new(Text::default()));
        let mut sheet = shape.counted_sheet();
        sheet.retain_sections(|s| s.name.as_str() != "Field");
        for (row, value) in [(ROWS_ROW, rows_text.as_str()), (SEPARATOR_ROW, separator.as_str()), (LABELS_ROW, if labels { "1" } else { "0" })] {
            let address = CellAddr::in_row("User", None, RowKey::name(row), "Value");
            sheet.set_cell(&address, Cell::constant(Value::from_text(value)).with_unit("STR"))?;
        }
    }
    for (n, field) in wanted.iter().enumerate() {
        let mut lead = String::new();
        if n > 0 {
            lead.push('\n');
        }
        if labels {
            lead.push_str(if field.label.is_empty() { &field.row } else { &field.label });
            lead.push_str(&separator);
        }
        if !lead.is_empty() {
            let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the callout went away"))?;
            let text = Arc::make_mut(shape.text.get_or_insert_with(|| Arc::new(Text::default())));
            text.parts.push(TextPart::Chars(Arc::from(lead)));
        }
        let formula = field_formula(now.target, &field.row, field.kind);
        let tag = ShapeRef { owner: Owner::Page(page), path: at.path.clone() };
        let format = Some(field.format.as_str())
            .filter(|f| !f.is_empty() && matches!(field.kind, Kind::Number | Kind::Date | Kind::Currency | Kind::Duration));
        let planned = fields::plan(doc, &tag, "custom", None, Some(&formula), format)?;
        fields::insert_field(doc, page, id, None, &planned, &fields::Env::none())?;
    }
    crate::draw::settle(doc, &before, page, &[id], &[])?;
    Ok(*doc != before)
}
