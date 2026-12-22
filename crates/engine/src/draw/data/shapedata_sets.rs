//! Shape data sets: the named lists of field definitions a drawing keeps, and what the commands do with them.
//! The rules are in `docs/commands/data.md` "Shape data
//! sets".
//!
//! A set lives in the drawing's own [`diacraft_doc::ShapeDataSets`], since a set is no sheet: one text for each of ten cells of a field, its `LangID`
//! an LCID number, its Ask cell `Ask` and an empty `Type` a string. Apply writes `Property` rows through [`crate::draw::shapedata`] and
//! records the sets in `User.CPMSetList` and their rows in `User.DiaCraftSetRows`; Delete takes those rows away; Define brings the shapes the set was
//! applied to in line with it (`reach.rs`). A drawing holds at most [`diacraft_doc::MAX_SHAPE_DATA_SETS`] sets of [`diacraft_doc::MAX_SET_FIELDS`]
//! fields, and a text a shape's field may not hold is left out of what is written.

mod applying;
mod reach;
mod rows;

use applying::{Applying, clean, deleted_fields, has_value, spec_of, value_of};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Document, MAX_SET_FIELDS, MAX_SET_NAME_CHARS, MAX_SHAPE_DATA_SETS, MAX_SHAPE_DEPTH, Owner,
    Resolver, RowKey, SectionKey, SetField, ShapeDataSet, ShapeList, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome, lang,
};

use crate::draw::Problem;
use crate::draw::protect::{Lock, is_on};
use crate::draw::read::Reader;
use crate::draw::shapedata::{
    self, Field, FieldSpec, Kind, Listed, MAX_FIELDS, apply_at, is_hidden, is_language_tag, items_of, read_at, shown_typed, type_number, typed_value,
};
use crate::draw::worked::Worked;
use rows::{Given, Held, MAX_RECORD_BYTES, Record, given_by};

/// What the marker's `Prompt` begins with, before the labels of the fields of the sets it names.
const MARKER_PROMPT_TAG: &str = "[CPM11]";

/// The row of the `User` section that says which sets were applied to a shape.
pub const MARKER_ROW: &str = "CPMSetList";
/// The row of the `User` section that says which rows of the shape the fields of those sets are in.
pub(crate) const ROWS_ROW: &str = "DiaCraftSetRows";
/// The longest marker that is read, in bytes.
const MAX_MARKER_BYTES: usize = 64 * 1024;
/// The most shapes of a drawing one command looks through for markers.
const MAX_SHAPES_WALKED: usize = 2_000_000;
/// The most notes a call answers with.
const MAX_NOTES: usize = 20;

// ----------------------------------------------------------------------------------------------------------------------------------------------- the protection

/// The heading of the refusal a protected shape gives: the window shows it as the heading of its message, with [`PROTECTED_DETAIL`] under it.
pub const PROTECTED_HEADING: &str = "Shape Data definitions are protected";
/// What stands under [`PROTECTED_HEADING`]: which lock it is and how to clear it (`LockCustProp` has no box in the Protection dialog, so the ShapeSheet is the way).
pub const PROTECTED_DETAIL: &str = "One or more of the shapes have LockCustProp on, so nothing was changed. Set LockCustProp to 0 in the ShapeSheet of each of them, then try again.";

/// What a new set is made from.
#[derive(Clone, Debug)]
pub enum Source {
    /// One String field, `Property1`.
    New,
    /// A copy of the definitions of a shape's fields.
    Shape { page: u32, id: u32 },
    /// A copy of another set's fields.
    Set(String),
}

/// What a call to apply or delete sets did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Whether anything changed.
    pub changed: bool,
    /// How many shapes were written to.
    pub shapes: usize,
    /// What was left as it was, in words.
    pub notes: Vec<String>,
}

/// The fields of the sets that shapes have, worked out once for each set.
#[derive(Default)]
struct Known(HashMap<String, Vec<Given>>);

impl Known {
    /// Works out the sets `names` that the drawing has.
    fn learn(&mut self, doc: &Document, names: &[String]) {
        for name in names {
            if !self.0.contains_key(name) {
                self.0.insert(name.clone(), doc.shape_data_sets.set(name).map(|set| given_by(set)).unwrap_or_default());
            }
        }
    }

    /// The fields of the sets `names`, in their order.
    fn fields<'a>(&'a self, names: impl Iterator<Item = &'a String>) -> impl Iterator<Item = &'a Given> {
        names.filter_map(|name| self.0.get(name)).flatten()
    }

    /// The `Prompt` of a marker that names the sets `names`: `[CPM11]` and the labels of their fields, in the order of the names, apart at commas; empty for no name. A text past
    /// [`MAX_MARKER_BYTES`] is cut there, at a character.
    fn prompt(&mut self, doc: &Document, names: &[String]) -> String {
        if names.is_empty() {
            return String::new();
        }
        self.learn(doc, names);
        let mut text = String::from(MARKER_PROMPT_TAG);
        for (at, given) in self.fields(names.iter()).enumerate() {
            if at > 0 {
                text.push(',');
            }
            text.push_str(&given.label);
            if text.len() > MAX_MARKER_BYTES {
                break;
            }
        }
        let mut end = text.len().min(MAX_MARKER_BYTES);
        while !text.is_char_boundary(end) {
            end = end.saturating_sub(1);
        }
        text.truncate(end);
        text
    }
}

fn q(text: &str) -> String {
    format!("\"{}\"", crate::error::shown(text))
}

/// The name a set is given by a command: trimmed, not blank, at most [`MAX_SET_NAME_CHARS`] characters, with no control character and no semicolon (the marker lists names apart at them).
pub(crate) fn checked_name(text: &str) -> Result<String, Problem> {
    let name = text.trim();
    if name.is_empty() {
        return Err(Problem::bad("a shape data set needs a name"));
    }
    if name.chars().count() > MAX_SET_NAME_CHARS {
        return Err(Problem::bad(format!("the name of a shape data set is at most {MAX_SET_NAME_CHARS} characters")));
    }
    if name.chars().any(is_hidden) {
        return Err(Problem::bad("the name of a shape data set must not hold control characters or invisible marks"));
    }
    if name.contains(';') {
        return Err(Problem::bad("the name of a shape data set must not hold a semicolon: a shape lists its sets by name, apart at semicolons"));
    }
    Ok(name.to_owned())
}

/// The place of the set named `name`, which the drawing must have.
fn found(doc: &Document, name: &str) -> Result<usize, Problem> {
    doc.shape_data_sets.position(name).ok_or_else(|| {
        let have: Vec<String> = doc.shape_data_sets.sets.iter().take(20).map(|s| s.name.to_string()).collect();
        Problem::bad(format!(
            "the drawing has no shape data set named {} (it has {})",
            q(name),
            if have.is_empty() { "none".to_owned() } else { have.join(", ") }
        ))
    })
}

fn taken(name: &str) -> Problem {
    Problem::bad(format!("the drawing already has a shape data set named {}", q(name)))
}

/// The words delete and apply refuse in when a shape they would change is protected.
pub fn protected_words() -> String {
    format!("{PROTECTED_HEADING}. {PROTECTED_DETAIL}")
}

fn protected() -> Problem {
    Problem::failed(protected_words())
}

fn is_protected(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    is_on(reader, &SheetRef::Shape(at.clone()), Lock::CustProp)
}

/// Whether deleting the set `name` would be refused: some shape or master it was applied to has `LockCustProp` on. The window asks it before it asks whether to delete.
pub fn delete_is_protected(doc: &Document, name: &str) -> Result<bool, Problem> {
    found(doc, name)?;
    let holders = marked(doc, name, false)?;
    let reader = Reader::new(doc);
    Ok(holders.iter().any(|(shape, _)| is_protected(&reader, shape)))
}

/// Whether applying sets to the shapes `ids` of the page `page` would be refused: some shape named has `LockCustProp` on.
pub fn apply_is_protected(doc: &Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    let (_, passed) = crate::draw::protect::split_own(doc, page, ids, Lock::CustProp)?;
    Ok(!passed.is_empty())
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- a set's field and a shape's

/// The language tag a set's `LangID` stands for: the tag of an LCID number, or the text when it is a tag already. A number no tag is paired with is none.
fn tag_of(cell: &str) -> Option<String> {
    let text = cell.trim();
    match text.parse::<u32>() {
        Ok(lcid) => lang::from_lcid(lcid).map(|tag| tag.as_str().to_owned()),
        Err(_) => is_language_tag(text).then(|| text.to_owned()),
    }
}

/// A shape's `LangID` as a set holds it: the LCID of its tag, a number as it is, and empty for a tag with no number.
fn lcid_of(lang_id: Option<&str>) -> String {
    let Some(text) = lang_id.map(str::trim) else { return String::new() };
    if text.parse::<u32>().is_ok() {
        return text.to_owned();
    }
    lang::parse(text).ok().and_then(|tag| lang::to_lcid(&tag)).map(|n| n.to_string()).unwrap_or_default()
}

fn flag_of(cell: &str) -> bool {
    match cell.trim().to_ascii_lowercase().as_str() {
        "" | "false" => false,
        "true" => true,
        other => other.parse::<f64>().is_ok_and(|n| n != 0.0 && !n.is_nan()),
    }
}

/// A set's field as a shape's field reads: what `shapedata.sets` lists, and what a definition of the set starts from. Its `value` is the typed text the set keeps.
pub fn field_of(field: &SetField) -> Field {
    let type_text = field.cell("Type").trim();
    let type_code = if type_text.is_empty() { Some(0) } else { type_text.parse::<f64>().ok().and_then(type_number) };
    let known = type_code.and_then(Kind::from_code);
    let kind = known.unwrap_or(Kind::String);
    let format = field.cell("Format").to_owned();
    let value = field.cell("Value").to_owned();
    let lang_cell = field.cell("LangID");
    Field {
        row: field.row.to_string(),
        label: field.cell("Label").to_owned(),
        kind,
        known: known.is_some(),
        type_code,
        shown: shown_typed(kind, &value, &format),
        items: if kind.is_list() { items_of(&format) } else { Vec::new() },
        format,
        value,
        unit: None,
        formula: None,
        prompt: field.cell("Prompt").to_owned(),
        sort_key: field.cell("SortKey").to_owned(),
        invisible: flag_of(field.cell("Invisible")),
        ask: flag_of(field.cell("Ask")),
        lang_id: tag_of(lang_cell).or_else(|| (!lang_cell.is_empty()).then(|| lang_cell.to_owned())),
        calendar: field.cell("Calendar").trim().parse().ok(),
    }
}

fn flag_text(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// The texts of the ten cells of a field made here: `value` is the typed text.
fn cell_text(field: &Field, value: &str, cell: &str) -> String {
    match cell {
        "Label" => field.label.clone(),
        "Prompt" => field.prompt.clone(),
        // 0, a string, is written as empty, as the files hold it.
        "Type" => field.type_code.filter(|c| *c != 0).map(|c| c.to_string()).unwrap_or_default(),
        "Format" => field.format.clone(),
        "Value" => value.to_owned(),
        "SortKey" => field.sort_key.clone(),
        "Invisible" => flag_text(field.invisible).to_owned(),
        "Ask" => flag_text(field.ask).to_owned(),
        "LangID" => lcid_of(field.lang_id.as_deref()),
        "Calendar" => field.calendar.map(|c| c.to_string()).unwrap_or_default(),
        _ => String::new(),
    }
}

fn new_set_field(field: &Field, value: &str) -> SetField {
    SetField::new(&field.row, |cell| cell_text(field, value, cell))
}

/// The one field a new set holds.
fn first_field() -> SetField {
    let blank = Field {
        row: "Property1".to_owned(),
        label: "Property1".to_owned(),
        kind: Kind::String,
        known: true,
        type_code: Some(0),
        format: String::new(),
        value: String::new(),
        unit: None,
        formula: None,
        shown: String::new(),
        prompt: String::new(),
        sort_key: String::new(),
        invisible: false,
        ask: false,
        lang_id: None,
        calendar: None,
        items: Vec::new(),
    };
    new_set_field(&blank, "")
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- add, rename, define

/// Adds a set named `name` made from `source`.
pub fn add(doc: &mut Document, name: &str, source: &Source) -> Result<(), Problem> {
    let name = checked_name(name)?;
    if doc.shape_data_sets.is_taken(&name, None) {
        return Err(taken(&name));
    }
    if doc.shape_data_sets.sets.len() >= MAX_SHAPE_DATA_SETS {
        return Err(Problem::bad(format!("a drawing holds at most {MAX_SHAPE_DATA_SETS} shape data sets")));
    }
    let fields = match source {
        Source::New => vec![first_field()],
        Source::Shape { page, id } => shapedata::read_fields(doc, *page, *id)?
            .fields
            .iter()
            .map(|f| new_set_field(f, &typed_value(f.kind, &f.value, f.unit.as_deref())))
            .collect(),
        Source::Set(from) => {
            let at = found(doc, from)?;
            doc.shape_data_sets.sets.get(at).map(|s| s.fields.clone()).unwrap_or_default()
        }
    };
    let set = ShapeDataSet { name: Arc::from(name.as_str()), fields, kept: Default::default() };
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    sets.add(set).map_err(|e| Problem::bad(e.to_string()))?;
    sets.check().map_err(|e| Problem::bad(e.to_string()))
}

/// Gives the set `from` the name `to`, and writes the new name into the marker of every shape that names it, so that Delete still finds them
/// (observed). → whether anything changed.
pub fn rename(doc: &mut Document, from: &str, to: &str) -> Result<bool, Problem> {
    let at = found(doc, from)?;
    let to = checked_name(to)?;
    if to == from {
        return Ok(false);
    }
    if doc.shape_data_sets.is_taken(&to, Some(at)) {
        return Err(taken(&to));
    }
    // Found before the set has its new name, which the markers are written with: a shape that takes its marker from a master would not name the set by then.
    let holders: Vec<(ShapeRef, Vec<String>)> = marked(doc, from, false)?;
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    let set = sets.sets.get_mut(at).ok_or_else(|| Problem::failed("the set went away"))?;
    Arc::make_mut(set).name = Arc::from(to.as_str());
    // Written where a shape holds the marker or the record itself: one that takes it from a master follows the master's.
    let mut known = Known::default();
    for (shape, names) in holders {
        if holds_user(doc, &shape, ROWS_ROW) {
            let mut record = on_shape(doc, &shape).1;
            record.rename(from, &to);
            write_user(doc, &shape, ROWS_ROW, record.text().as_deref())?;
        }
        if holds_user(doc, &shape, MARKER_ROW) {
            let renamed: Vec<String> = names.into_iter().map(|n| if n == from { to.clone() } else { n }).collect();
            write_marker(doc, &shape, &renamed, &mut known)?;
        }
    }
    Ok(true)
}

/// Defines the whole list of fields of the set `name`, as `shapedata.define` defines a shape's, and brings the shapes the set was applied to in line with it, in the same step.
/// A shape or master it was applied to that has `LockCustProp` on refuses the whole change, before anything is changed. → whether anything changed, and the
/// notes of a change of type, the shapes' too.
pub fn define(doc: &mut Document, name: &str, specs: &[FieldSpec]) -> Result<(bool, Vec<String>), Problem> {
    let at = found(doc, name)?;
    let set = Arc::clone(doc.shape_data_sets.sets.get(at).ok_or_else(|| Problem::failed("the set went away"))?);
    let current = Listed { fields: set.fields.iter().map(field_of).collect() };
    let (planned, mut notes) = shapedata::planned(&current, specs)?;
    if planned.len() > MAX_SET_FIELDS {
        return Err(Problem::bad(format!("a shape data set holds at most {MAX_SET_FIELDS} fields")));
    }
    let mut by_row: HashMap<&str, (&SetField, &Field)> = HashMap::new();
    for (old, read) in set.fields.iter().zip(current.fields.iter()) {
        by_row.entry(&old.row).or_insert((old, read));
    }
    let fields: Vec<SetField> = planned
        .iter()
        .map(|p| {
            let value = p.value.as_ref().map(|(v, u)| typed_value(p.field.kind, v, u.as_deref()));
            match by_row.get(p.field.row.as_str()).filter(|_| !p.is_new) {
                None => new_set_field(&p.field, value.as_deref().unwrap_or_default()),
                // A field the set had keeps every cell as written but those the definition changed.
                Some((old, read)) => {
                    let mut kept = (*old).clone();
                    let now = &p.field;
                    for (cell, differs) in [
                        ("Label", now.label != read.label),
                        ("Prompt", now.prompt != read.prompt),
                        ("Type", now.type_code != read.type_code),
                        ("Format", now.format != read.format),
                        ("SortKey", now.sort_key != read.sort_key),
                        ("Invisible", now.invisible != read.invisible),
                        ("Ask", now.ask != read.ask),
                        ("LangID", now.lang_id != read.lang_id),
                        ("Calendar", now.calendar != read.calendar),
                    ] {
                        if differs {
                            kept.put(cell, &cell_text(now, "", cell));
                        }
                    }
                    if let Some(value) = value.as_deref().filter(|v| *v != read.value) {
                        kept.put("Value", value);
                    }
                    kept
                }
            }
        })
        .collect();
    if fields == set.fields {
        return Ok((false, notes));
    }
    let holders = marked(doc, name, false)?;
    refuse_when_protected(doc, &holders)?;
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    let held = sets.sets.get_mut(at).ok_or_else(|| Problem::failed("the set went away"))?;
    Arc::make_mut(held).fields = fields;
    sets.check().map_err(|e| Problem::bad(e.to_string()))?;
    // Only a shape that holds the marker itself is written to: one that takes it from a master follows the master.
    let own: Vec<ShapeRef> = holders.into_iter().map(|(shape, _)| shape).filter(|shape| holds_user(doc, shape, MARKER_ROW)).collect();
    let now = doc.shape_data_sets.sets.get(at).map(Arc::clone).ok_or_else(|| Problem::failed("the set went away"))?;
    reach::through(doc, &set, &now, &own, &mut notes)?;
    Ok((true, notes))
}

/// Refuses, in words, a call whose `holders` (the shapes and masters a set was applied to) include one with `LockCustProp` on.
fn refuse_when_protected(doc: &Document, holders: &[(ShapeRef, Vec<String>)]) -> Result<(), Problem> {
    let reader = Reader::new(doc);
    if holders.iter().any(|(shape, _)| is_protected(&reader, shape)) {
        return Err(protected());
    }
    Ok(())
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- the marker

fn user() -> SectionKey {
    SectionKey::new("User", None)
}

/// The names a marker's text lists.
fn names_in(doc: &Document, text: &str) -> Vec<String> {
    if doc.shape_data_sets.set(text).is_some() {
        return vec![text.to_owned()];
    }
    text.split(';').map(str::trim).filter(|n| !n.is_empty()).take(MAX_SHAPE_DATA_SETS).map(str::to_owned).collect()
}

/// The text of the cell `cell` of the shape's `User` row `name`, its own or its master's, when it has one of at most `most` bytes.
fn user_text<'d>(res: &Resolver<'d>, worked: &Worked<'d>, at: &ShapeRef, name: &str, cell: &str, most: usize) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let section = user();
    let rows = res.effective_rows_within(&sheet, &section, shapedata::MAX_ROWS)?.ok()?;
    let row = rows.iter().find(|r| matches!(&r.key, RowKey::Name(n) if n.eq_ignore_ascii_case(name)))?;
    worked.row(&sheet, &section, row).text(cell).filter(|text| text.len() <= most)
}

/// The names the shape's marker lists, its own or its master's; none for a shape with no marker or an empty one.
fn marker_of<'d>(doc: &'d Document, res: &Resolver<'d>, worked: &Worked<'d>, at: &ShapeRef) -> Vec<String> {
    user_text(res, worked, at, MARKER_ROW, "Value", MAX_MARKER_BYTES).map(|text| names_in(doc, &text)).unwrap_or_default()
}

/// What the shape says of its sets: the names its marker lists and its record of their rows.
fn on_shape(doc: &Document, at: &ShapeRef) -> (Vec<String>, Record) {
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let record = user_text(&res, &worked, at, ROWS_ROW, "Value", MAX_RECORD_BYTES).map(|text| Record::read(&text)).unwrap_or_default();
    (marker_of(doc, &res, &worked, at), record)
}

/// Brings back the rows of the shape's section `section` that it has marked deleted (rows of its master it took away) and whose names `wanted` takes. → whether there was one.
fn revive(doc: &mut Document, at: &ShapeRef, section: &str, wanted: impl Fn(&str) -> bool) -> Result<bool, Problem> {
    let key = SectionKey::new(section, None);
    let deleted: Vec<Arc<str>> = doc
        .shape(at)
        .and_then(|s| s.sheet.section(&key))
        .map(|s| s.rows.iter().filter(|r| r.del).filter_map(|r| r.name.clone()).filter(|n| wanted(n)).take(MAX_FIELDS).collect())
        .unwrap_or_default();
    for name in &deleted {
        let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let mut counted = shape.counted_sheet();
        counted.row_mut(&key, &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?.del = false;
    }
    Ok(!deleted.is_empty())
}

/// Whether the shape has a `User` row `name` of its own (not only its master's).
fn holds_user(doc: &Document, at: &ShapeRef, name: &str) -> bool {
    doc.shape(at)
        .and_then(|s| s.sheet.section(&user()))
        .is_some_and(|s| s.rows.iter().any(|r| r.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name))))
}

/// Every shape of the drawing, those of the masters first and then those of the pages, group members after their group.
fn every_shape(doc: &Document) -> Result<Vec<ShapeRef>, Problem> {
    fn walk(top: &ShapeList, owner: Owner, out: &mut Vec<ShapeRef>) -> Result<(), Problem> {
        let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(top, Vec::new())];
        while let Some((list, path)) = stack.pop() {
            for (at, shape) in list.iter().enumerate() {
                if shape.del {
                    continue;
                }
                let mut here = path.clone();
                here.push(u32::try_from(at).unwrap_or(u32::MAX));
                if out.len() >= MAX_SHAPES_WALKED {
                    return Err(Problem::failed("the drawing has too many shapes to look through for shape data sets"));
                }
                out.push(ShapeRef { owner, path: here.clone() });
                if here.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                    stack.push((&shape.children, here));
                }
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    for master in doc.masters.iter() {
        walk(&master.shapes, Owner::Master(master.id), &mut out)?;
    }
    for page in doc.pages.iter() {
        walk(&page.shapes, Owner::Page(page.id), &mut out)?;
    }
    Ok(out)
}

/// The shapes whose marker names `set`, each with every name the marker lists; with `own` only those that hold the marker themselves.
fn marked(doc: &Document, set: &str, own: bool) -> Result<Vec<(ShapeRef, Vec<String>)>, Problem> {
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut out = Vec::new();
    for shape in every_shape(doc)? {
        if own && !holds_user(doc, &shape, MARKER_ROW) {
            continue;
        }
        let names = marker_of(doc, &res, &worked, &shape);
        if names.iter().any(|n| n == set) {
            out.push((shape, names));
        }
    }
    Ok(out)
}

/// Writes the shape's marker: the names apart at semicolons, and the `Prompt` of the labels of those sets' fields. With no name the row stays, with an empty `Value` and `Prompt`. A
/// marker the shape reads so already is left as it is.
fn write_marker(doc: &mut Document, at: &ShapeRef, names: &[String], known: &mut Known) -> Result<(), Problem> {
    let value = names.join(";");
    let prompt = known.prompt(doc, names);
    let now = {
        let (res, worked) = (Resolver::new(doc), Worked::new(doc));
        user_text(&res, &worked, at, MARKER_ROW, "Value", MAX_MARKER_BYTES)
            .map(|text| (text, user_text(&res, &worked, at, MARKER_ROW, "Prompt", MAX_MARKER_BYTES).unwrap_or_default()))
    };
    if now.is_some_and(|(text, shown)| text == value && shown == prompt) {
        return Ok(());
    }
    write_user_row(doc, at, MARKER_ROW, Some(&value), &prompt)
}

/// Writes the shape's record of rows: the text `value`, or no row at all for none.
fn write_user(doc: &mut Document, at: &ShapeRef, name: &str, value: Option<&str>) -> Result<(), Problem> {
    write_user_row(doc, at, name, value, "")
}

/// The text of the cell `cell` of the shape's own `User` row `name`.
fn own_user_text(doc: &Document, at: &ShapeRef, name: &str, cell: &str) -> Option<String> {
    let section = doc.shape(at)?.sheet.section(&user())?;
    let row = section.rows.iter().find(|r| r.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)))?;
    row.cells.get(cell)?.value.as_ref().map(|v| v.text().to_owned())
}

/// Writes the shape's `User` row `name`, one of the two that say what sets it has: the text `value` and the `Prompt` `prompt`, or no row at all for no value.
fn write_user_row(doc: &mut Document, at: &ShapeRef, name: &str, value: Option<&str>, prompt: &str) -> Result<(), Problem> {
    let before = doc.clone();
    let sheet = SheetRef::Shape(at.clone());
    let addr = |cell: &str| CellAddr::in_row("User", None, RowKey::name(name), cell);
    let Some(value) = value else {
        let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        if shape.sheet.section(&user()).is_some() {
            let mut counted = shape.counted_sheet();
            let section = counted.section_mut(&user()).map_err(|e| Problem::failed(e.to_string()))?;
            section.retain_rows(|row| !row.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)));
        }
        // A row the shape takes from its master is marked deleted here.
        let res = Resolver::new(doc);
        let inherited = matches!(res.effective_rows_within(&sheet, &user(), shapedata::MAX_ROWS), Some(Ok(rows))
            if rows.iter().any(|r| matches!(&r.key, RowKey::Name(n) if n.eq_ignore_ascii_case(name))));
        drop(res);
        let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
        if inherited {
            let mut counted = shape.counted_sheet();
            let row = counted.row_mut(&user(), &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?;
            row.del = true;
        } else if shape.sheet.section(&user()).is_some_and(|s| s.rows.is_empty() && s.cells.is_empty()) {
            shape.counted_sheet().retain_sections(|s| s.name.as_str() != "User");
        }
        return shapedata::settle_written(doc, &before, at, vec![(sheet, addr("Value"))]);
    };
    revive(doc, at, "User", |n| n.eq_ignore_ascii_case(name))?;
    let text = Cell::constant(Value::from_text(value)).with_unit("STR");
    let mut writes = vec![(sheet.clone(), CellWrite { addr: addr("Value"), edit: CellEdit::Cell(text), origin: WriteOrigin::AutomationForce })];
    // A new row has its prompt, and a row whose prompt is another gets this one.
    if own_user_text(doc, at, name, "Prompt").as_deref() != Some(prompt) {
        let shown = Cell::constant(Value::from_text(prompt)).with_unit("STR");
        writes.push((sheet.clone(), CellWrite { addr: addr("Prompt"), edit: CellEdit::Cell(shown), origin: WriteOrigin::Drawing }));
    }
    let outcomes = doc.write_batch(writes).map_err(Problem::from)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("the shape's record of its shape data sets is protected by GUARD and cannot be changed"));
    }
    // A value the shape took from its master has the master's unit until the shape's own cell has its own.
    let shape = shapedata::shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    let row = counted.row_mut(&user(), &RowKey::name(name)).map_err(|e| Problem::failed(e.to_string()))?;
    if let Some(cell) = row.cells.get_mut(&CellName::new("Value")) {
        cell.unit = Some(Arc::from("STR"));
    }
    shapedata::settle_written(doc, &before, at, vec![(sheet, addr("Value"))])
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- apply

/// Applies the sets named to each shape:. With `remove_existing` the sets the shapes had are replaced by these.
pub fn apply(doc: &mut Document, targets: &[ShapeRef], names: &[String], remove_existing: bool) -> Result<Outcome, Problem> {
    if names.is_empty() {
        return Err(Problem::bad("name at least one shape data set"));
    }
    let mut at = Vec::with_capacity(names.len());
    for name in names {
        at.push(found(doc, name)?);
    }
    at.sort_unstable();
    at.dedup();
    // One protected shape refuses the whole call, before any shape is written to.
    {
        let reader = Reader::new(doc);
        if targets.iter().any(|target| is_protected(&reader, target)) {
            return Err(protected());
        }
    }
    let sets: Vec<Arc<ShapeDataSet>> = at.iter().filter_map(|at| doc.shape_data_sets.sets.get(*at).cloned()).collect();
    let work = Applying {
        ticked: sets.iter().map(|s| s.name.to_string()).collect(),
        given: sets.iter().flat_map(|s| given_by(s)).collect(),
        remove_existing,
    };
    let mut known = Known::default();
    let mut out = Outcome::default();
    for target in targets {
        if work.to_shape(doc, target, &mut known, &mut out.notes)? {
            out.changed = true;
            out.shapes = out.shapes.saturating_add(1);
        }
    }
    Ok(out)
}

/// The rows of the shape (`held`) that the fields `given` are in.
fn homes<'g>(held: &Held<'_>, record: &Record, given: impl Iterator<Item = &'g Given>) -> HashSet<String> {
    given.filter_map(|g| held.home(record, g)).map(|f| f.row.clone()).collect()
}

/// A field of the shape that a list of fields keeps as it is.
fn kept(field: &Field) -> FieldSpec {
    FieldSpec { row: Some(field.row.clone()), ..FieldSpec::default() }
}

/// Takes the rows `gone` away from the shape and leaves its others as they are. → whether it had one of them.
fn take_rows(doc: &mut Document, at: &ShapeRef, gone: &HashSet<String>) -> Result<bool, Problem> {
    let current = read_at(doc, at)?;
    let keep: Vec<FieldSpec> = current.fields.iter().filter(|f| !gone.contains(&f.row)).map(kept).collect();
    if keep.len() == current.fields.len() {
        return Ok(false);
    }
    apply_at(doc, at, &keep, true)?;
    Ok(true)
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- delete

/// Deletes the set `name` and takes the rows it put on shapes away from them: from each shape whose marker names it, the rows its fields are in and what the marker and the record say
/// of it. A row that is a field of a set still applied there too stays. A shape or master it was applied to that has `LockCustProp` on refuses the whole delete,
/// before anything is changed. The drawing's element of the sets stays, empty when this was the last.
pub fn delete(doc: &mut Document, name: &str) -> Result<Outcome, Problem> {
    let at = found(doc, name)?;
    // Found before any is changed: a shape that takes the marker from its master would not show it once the master's is gone.
    let holders = marked(doc, name, false)?;
    refuse_when_protected(doc, &holders)?;
    // What each is to lose is worked out before any is changed too: a shape whose master has lost the set's field would show only the field that stays.
    let mut known = Known::default();
    let mut losses = Vec::with_capacity(holders.len());
    for (shape, mut names) in holders {
        known.learn(doc, &names);
        names.retain(|n| n != name);
        let record = on_shape(doc, &shape).1;
        let current = read_at(doc, &shape)?;
        let held = Held::of(&current.fields);
        let mut gone = homes(&held, &record, known.fields(std::iter::once(&name.to_owned())));
        let still = homes(&held, &record, known.fields(names.iter()));
        gone.retain(|row| !still.contains(row));
        losses.push((shape, names, record, gone));
    }
    let mut out = Outcome { changed: true, ..Outcome::default() };
    for (shape, remaining, mut record, gone) in losses {
        take_rows(doc, &shape, &gone)?;
        record.remove(name);
        // A shape that takes the two from a master that was rewritten before it says so already, and keeps following the master.
        let record_now = on_shape(doc, &shape).1;
        write_marker(doc, &shape, &remaining, &mut known)?;
        if record_now != record {
            write_user(doc, &shape, ROWS_ROW, record.text().as_deref())?;
        }
        out.shapes = out.shapes.saturating_add(1);
    }
    let sets = Arc::make_mut(&mut doc.shape_data_sets);
    if at < sets.sets.len() {
        sets.sets.remove(at);
    }
    Ok(out)
}
