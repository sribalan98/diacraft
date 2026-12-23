//! What a shape, a page and the drawing say beside the shapes, shared by Copy as draw.io Diagram and Save As: the wrapper's properties, tooltip and
//! link, the page's data and the file's `vars` (M-OUT-DATA, W-R9).
//!
//! A shape that keeps a draw.io library name (`User.drawio_shape`) writes only the `Prop` rows it holds itself, so a draw.io file opened and saved
//! gains no data from DiaCraft's master. A section of more than [`MAX_ROWS_PER_SECTION`] rows, a shape's and its master's together, refuses the write
//! in words, as does a drawing past one budget of `Prop` rows for all its shapes and pages (`DRAWING_DATA_ROWS`); a shape's row text past
//! [`MAX_PROPERTY_BYTES`] refuses the page.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, MAX_ROWS_PER_SECTION, Origin, RowKey, SectionKey, ShapeRef, SheetRef, is_program_property};
use diacraft_mxfile::write_file::{Layer, Wrapper, property_name};
use diacraft_mxfile::write_html::placeholder_text;

use super::layers::rows::LayerRows;
use super::outline;
use super::shape::keeps_library_name;
use super::text;
use crate::draw::read::Reader;
use crate::draw::{Problem, links, shapedata};
use crate::drawiofile::Written;
use crate::shown;

/// The longest a case of the summary is, in characters.
const CASE_CHARS: usize = 120;

/// The properties whose names are worked out here, so that a placeholder can name them: past it the writer gives the rest their names (W-R9), and no placeholder points at one.
/// It is the most fields the shape data window lists, since a name is taken by looking at all taken before it.
const NAMED_HERE: usize = shapedata::MAX_FIELDS;

/// The most bytes the properties of one wrapper come to: past it the page is past what its file holds, and the writer refuses it.
const MAX_PROPERTY_BYTES: usize = 64 * 1024 * 1024;

/// The most links of a shape counted past those read.
const MAX_LINKS_COUNTED: usize = 100_000;

/// The name each `Prop` row was written under: row name → written name.
#[derive(Default)]
pub(super) struct PropNames(pub HashMap<String, String>);

/// What a page's root wrapper carries: its properties and tags.
pub(super) struct PageData {
    pub(super) properties: Vec<(String, String)>,
    pub(super) tags: Option<String>,
}

#[derive(Default)]
struct Data {
    properties: Vec<(String, String)>,
    tags: Option<String>,
    names: PropNames,
    /// Some row is more than plain text.
    as_text: bool,
}

/// The cell id of each written page of the drawing, by the page's `ID`, and the written id of the first page of each name.
#[derive(Clone, Debug, Default)]
pub(super) struct PageIds {
    pub(super) written: HashMap<u32, String>,
    pub(super) names: HashMap<String, Option<String>>,
}

impl PropNames {
    /// The written name of the row a formula names: as the formula spells it, else in any case.
    pub(super) fn name_of(&self, row: &str) -> Option<String> {
        self.0.get(row).or_else(|| self.0.iter().find(|(held, _)| held.eq_ignore_ascii_case(row)).map(|(_, name)| name)).cloned()
    }
}

/// The written ids of `written`, and the written id of the first page of each name among the drawing's pages.
pub(super) fn page_ids_of(doc: &Document, written: &[&diacraft_doc::Page]) -> PageIds {
    let ids: HashMap<u32, String> = written.iter().map(|page| (page.id, format!("p{}", page.id))).collect();
    let mut names = HashMap::new();
    for page in doc.pages.iter() {
        names.entry(page.name.to_string()).or_insert_with(|| ids.get(&page.id).cloned());
    }
    PageIds { written: ids, names }
}

/// What a wrapper of the shape at `at` carries beside its link, the link, and the names its properties were written under.
pub(super) fn wrapper(
    reader: &Reader<'_>,
    at: &ShapeRef,
    pages: &PageIds,
    written: &mut Written,
    budget: &outline::RowBudget,
) -> Result<(Wrapper, Option<String>, PropNames), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let case = text::case_of(reader, at);
    let own = keeps_library_name(reader, &sheet).then(|| own_rows(reader, at));
    let data = properties(reader, &sheet, &case, budget, own.as_ref(), None)?;
    if data.as_text {
        let case = case.clone();
        written.note("drawio_write_data_as_text", || case);
    }
    let (link, new_window) = link(reader, &sheet, pages, written, &case);
    let placeholders = text::has_placeholders(reader, at, &data.names);
    let tooltip = comment(reader, &sheet).map(|tip| if placeholders { placeholder_text(&[Ok(tip)]) } else { tip });
    let link_new_window = new_window && link.is_some();
    Ok((Wrapper { tooltip, link_new_window, placeholders, tags: data.tags, properties: data.properties }, link, data.names))
}

/// The page's data: the root cell's wrapper properties and tags. The rows that belong to the page's `layers` go into their wrappers.
pub(super) fn page_data(
    reader: &Reader<'_>,
    page: u32,
    written: &mut Written,
    budget: &outline::RowBudget,
    layers: &mut [Layer],
) -> Result<PageData, Problem> {
    let name = || reader.doc().page(page).map_or_else(String::new, |p| shown(&p.name, CASE_CHARS));
    let mut taken = LayerRows::new(layers);
    let data = properties(reader, &SheetRef::Page(page), &format!("the page \"{}\"", name()), budget, None, Some(&mut taken))?;
    for _ in 0..taken.links_dropped {
        written.note("drawio_write_link_dropped", name);
    }
    if data.as_text {
        written.note("drawio_write_data_as_text", name);
    }
    Ok(PageData { properties: data.properties, tags: data.tags })
}

/// The words of a section of more rows than are read.
fn too_many_rows(what: &str, rows: usize) -> Problem {
    Problem::too_large(format!("{what} has {rows} rows of shape data, more than the {MAX_ROWS_PER_SECTION} that can be written"))
}

/// The words of a write whose shapes and pages hold more `Prop` rows than a drawing's budget: the number is the budget, as [`too_many_rows`] names the section's.
fn too_many_rows_in_drawing() -> Problem {
    Problem::too_large(format!(
        "the shapes and pages of the drawing have more than {} rows of shape data in all, more than can be written",
        outline::DRAWING_DATA_ROWS
    ))
}

/// The drawing's own data: `mxfile`'s `vars`. What a program writes into a file for itself is none of it.
pub(super) fn vars(doc: &Document) -> Vec<(String, String)> {
    let own = doc.props.custom.iter().filter(|held| !is_program_property(&held.name));
    own.map(|held| (held.name.to_string(), held.value.to_string())).collect()
}

/// The names of the `Property` rows the sheet of the shape at `at` holds itself: a row of its own with a cell of its own (a value, or a formula, that is not the master's). A row that
/// only says what the master's says (a cell inherited), or is deleted here, is none of them.
fn own_rows(reader: &Reader<'_>, at: &ShapeRef) -> HashSet<String> {
    let Some(shape) = reader.resolver().shape(at) else { return HashSet::new() };
    let Some(section) = shape.sheet.section(&SectionKey::new("Property", None)) else { return HashSet::new() };
    section
        .rows
        .iter()
        .filter(|row| !row.del && row.cells.values().any(|cell| cell.origin() == Origin::Local))
        .filter_map(|row| row.name.as_deref().map(str::to_owned))
        .collect()
}

/// The `Prop` rows of a shape or a page as properties, in row order, and only the rows of `own` when it is given (a shape that keeps a library name, whose master's rows are no data of
/// the file's). `Err` when the section has more rows than are read, in the words of [`too_many_rows`], or when they would pass
/// what is left of the drawing's budget, in the words of [`too_many_rows_in_drawing`]. The rows of the shape or page that would pass are counted before any is read.
fn properties(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    what: &str,
    budget: &outline::RowBudget,
    own: Option<&HashSet<String>>,
    mut layers: Option<&mut LayerRows<'_>>,
) -> Result<Data, Problem> {
    let key = SectionKey::new("Property", None);
    let mut data = Data::default();
    let held = reader.resolver().rows_held(sheet, &key).unwrap_or(0);
    if held > MAX_ROWS_PER_SECTION {
        return Err(too_many_rows(what, held));
    }
    if held > budget.left() {
        return Err(too_many_rows_in_drawing());
    }
    let rows = match reader.resolver().effective_rows_within(sheet, &key, MAX_ROWS_PER_SECTION) {
        Some(Ok(rows)) => rows,
        Some(Err(count)) => return Err(too_many_rows(what, count)),
        None => return Ok(data),
    };
    budget.take(held);
    if rows.is_empty() {
        return Ok(data);
    }
    // The shape data window's own reading, for as many rows as it takes at once.
    let listed: HashMap<String, shapedata::Field> = (rows.len() <= shapedata::MAX_ROWS)
        .then(|| shapedata::read_sheet(reader.doc(), sheet).ok())
        .flatten()
        .map(|listed| listed.fields.into_iter().map(|field| (field.row.clone(), field)).collect())
        .unwrap_or_default();
    let mut taken: Vec<String> = Vec::new();
    let mut bytes = 0usize;
    for effective in &rows {
        let RowKey::Name(row_name) = &effective.key else { continue };
        if own.is_some_and(|own| !own.contains(row_name.as_ref() as &str)) {
            continue;
        }
        let (label, value, plain) = match listed.get(row_name.as_ref() as &str).filter(|field| !is_cut(field)) {
            Some(field) => (field.label.clone(), field.shown.clone(), is_plain(field)),
            None => {
                let row = reader.worked().row(sheet, &key, effective);
                let text = |name: &str| row.text(name).map(|t| t.to_string()).unwrap_or_default();
                let number = |name: &str| row.number(name).unwrap_or(0.0);
                let plain = number("Type") == 0.0
                    && ["Format", "Prompt", "SortKey"].iter().all(|name| text(name).trim().is_empty())
                    && number("Invisible") == 0.0
                    && number("Verify") == 0.0
                    && number("Calendar") == 0.0;
                (text("Label"), text("Value"), plain)
            }
        };
        if row_name.as_ref() == "drawio_tags" {
            if !value.is_empty() {
                data.tags = Some(value);
            }
            bytes = bytes.saturating_add("tags".len()).saturating_add(data.tags.as_ref().map_or(0, String::len));
            if bytes > MAX_PROPERTY_BYTES {
                break;
            }
            continue;
        }
        data.as_text |= !plain;
        if layers.as_deref_mut().is_some_and(|layers| layers.take(row_name, &label, &value)) {
            bytes = bytes.saturating_add(label.len()).saturating_add(value.len());
            if bytes > MAX_PROPERTY_BYTES {
                break;
            }
            continue;
        }
        let wanted = if label.is_empty() { row_name.to_string() } else { label };
        let name = if taken.len() < NAMED_HERE {
            let name = property_name(&wanted, &taken);
            taken.push(name.clone());
            data.names.0.insert(row_name.to_string(), name.clone());
            name
        } else {
            wanted
        };
        bytes = bytes.saturating_add(name.len()).saturating_add(value.len());
        data.properties.push((name, value));
        if bytes > MAX_PROPERTY_BYTES {
            break;
        }
    }
    Ok(data)
}

/// Whether the window's reading may have cut the field's value or label at its cap: the stored text is written whole in its place.
fn is_cut(field: &shapedata::Field) -> bool {
    let at_cap = |text: &str, cap: usize| text.len() >= cap && text.chars().count() >= cap;
    at_cap(&field.value, shapedata::MAX_VALUE_CHARS) || at_cap(&field.label, shapedata::MAX_TEXT_CHARS)
}

/// A row the file keeps as it is: text, shown as it is stored, with nothing else.
fn is_plain(field: &shapedata::Field) -> bool {
    field.type_code == Some(0)
        && field.format.trim().is_empty()
        && field.prompt.is_empty()
        && field.sort_key.is_empty()
        && !field.invisible
        && !field.ask
        && field.calendar.is_none_or(|calendar| calendar == 0)
}

/// The text of the `Comment` cell, when it has any.
fn comment(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    let addr = diacraft_doc::CellAddr::direct("Comment");
    let found = reader.resolver().resolve(sheet, &addr)?;
    reader.worked().text_of(sheet, &addr, &found).map(|text| text.to_string()).filter(|text| !text.is_empty())
}

/// The link of the first `Hyperlink` row that leads anywhere, and whether it opens a new window.
fn link(reader: &Reader<'_>, sheet: &SheetRef, pages: &PageIds, written: &mut Written, case: &str) -> (Option<String>, bool) {
    let key = SectionKey::new("Hyperlink", None);
    let rows = match reader.resolver().effective_rows_within(sheet, &key, links::MAX_ROWS) {
        Some(Ok(rows)) => rows,
        Some(Err(count)) => {
            for _ in 0..count.min(MAX_LINKS_COUNTED) {
                written.note("drawio_write_link_dropped", || case.to_owned());
            }
            return (None, false);
        }
        None => return (None, false),
    };
    let mut first = None;
    let mut met = false;
    for effective in &rows {
        let row = reader.worked().row(sheet, &key, effective);
        let text = |name: &str| row.text(name).map(|t| t.to_string()).unwrap_or_default();
        let (address, sub_address) = (text("Address"), text("SubAddress"));
        if address.trim().is_empty() && sub_address.trim().is_empty() {
            continue;
        }
        if met {
            written.note("drawio_write_link_dropped", || case.to_owned());
            continue;
        }
        met = true;
        let leads = if address.trim().is_empty() { page_link(&sub_address, pages) } else { web_link(&address) };
        match leads {
            Some(link) => first = Some((link, row.number("NewWindow").is_some_and(|n| n != 0.0))),
            None => written.note("drawio_write_link_dropped", || case.to_owned()),
        }
    }
    first.map_or((None, false), |(link, new_window)| (Some(link), new_window))
}

/// An `http`, `https` or `mailto` address, as it is; any other has no place.
pub(super) fn web_link(address: &str) -> Option<String> {
    let (scheme, _) = address.trim_start().split_once(':')?;
    ["http", "https", "mailto"].iter().any(|known| scheme.eq_ignore_ascii_case(known)).then(|| address.to_owned())
}

/// The page a sub-address names, alone or before a `/` and a shape, as a link to it, when the file writes that page.
fn page_link(sub_address: &str, pages: &PageIds) -> Option<String> {
    let text = sub_address.trim();
    let named = |name: &str| pages.names.get(name).map(|id| id.as_deref());
    let page = named(text).or_else(|| text.match_indices('/').take(64).find_map(|(at, _)| named(text.get(..at)?)))?;
    page.map(|id| format!("data:page/id,{id}"))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/data/tests.rs"]
mod tests;
