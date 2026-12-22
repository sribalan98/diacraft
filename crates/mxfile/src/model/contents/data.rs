//! The data, the links, the tooltips and the tags of a shape and a page, and the file's own properties.
//!
//! A wrapper's attributes that are no part of the cell become `Property` rows ([`safe`] names them, [`RowNames`] makes the names unique), the root cell's wrapper
//! gives the page sheet its rows, and the file's `vars` are the document's custom properties, as the `.odg` reader's are. A link is the row `Row_1` of
//! `Hyperlink` ([`put_link`]); a link to a page that comes later waits for it ([`fixups`](crate::model::passes::fixups)). A tooltip is the shape's `Comment`.
//!
//! **The budget.** The properties of a cell are counted before any row is made, and the rows the cell would need are checked against the memory of the model
//! **before the first is made**: a wrapper of 320,000 properties that does not fit is refused in words with no row built. The text a row holds is charged in full.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::text::turns_text_round;
use diacraft_doc::{Cell as DocCell, CustomProp, Document, Format, FormulaSlot, MAX_ROWS_PER_SECTION, RawAttrs, Section, Value};
use diacraft_formula::page_index_text;

use super::lookup::cut;
use super::placeholders::{Expander, Piece};
use crate::error::DrawioError;
use crate::html::{self, Link};
use crate::model::passes::fixups::What;
use crate::model::passes::kit::named_row;
use crate::model::{Builder, PageFacts, ShapeOut, passes::cost};
use crate::read::cells::{Cell, CellId, Graph, UserObject, warn as cells_warn};
use crate::read::file::Mxfile;
use crate::report::{Reading, Unit, page_case};

/// The class words of the warnings of the data (M-WARN).
pub(crate) mod warn {
    /// A link that is none of the kinds a shape keeps (`javascript:`, custom actions, a file, another scheme), or that names a page the file does not have.
    pub const LINK_DROPPED: &str = "drawio_link_dropped";
    /// A thing the page's own data holds that has no place: its animation, its style rules, its data sources (M-LOST).
    pub const PAGE_DATA_DROPPED: &str = "drawio_page_data_dropped";
}

/// The longest row name a property makes, in characters: the engine's own cap of a row's name, less the room of a number.
pub(in crate::model) const MAX_ROW_NAME: usize = 120;

/// The longest label a row holds, in bytes.
pub(in crate::model) const MAX_LABEL_BYTES: usize = 4_096;

/// The longest id of a page that a link may name, and that a page is known by to the links: past it a page is not found by a link.
pub(in crate::model) const MAX_PAGE_ID: usize = 1_024;

/// The names of the page's root cell's wrapper that draw.io reserves for the page's animation, its style rules and its data sources.
const RESERVED: [&str; 3] = ["animation", "styleRules", "dataSources"];

/// The rows a cell's properties became: for each property, in order, the name of its row, or none for one that is dropped.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::model) struct Props {
    pub(in crate::model) rows: Vec<Option<Box<str>>>,
}

/// The row names taken in a section, ignoring case, and where each name's numbers have got to.
#[derive(Default)]
pub(in crate::model) struct RowNames {
    taken: HashSet<String>,
    /// The next number to try after a name (its lower case): kept for each name, so that a thousand names that make the same one are a try each and not the numbers the ones before them used.
    next: HashMap<String, u64>,
}

/// The rows of a list of properties, and the places of their names.
struct Made {
    section: Option<Arc<Section>>,
    rows: Vec<Option<Box<str>>>,
    /// Properties left out for want of room in the section.
    dropped: u64,
}

impl RowNames {
    /// Takes `name` for itself, as a name that is not to be given to a property.
    pub(in crate::model) fn reserve(&mut self, name: &str) {
        self.taken.insert(name.to_ascii_lowercase());
    }

    /// `base`, or `base_2`, `base_3` and so on until the name is free, ignoring case. Each name tried is charged before it is looked up.
    pub(in crate::model) fn unique(&mut self, base: &str, reading: &mut Reading<'_>) -> Result<String, DrawioError> {
        reading.charge(Unit::ModelItems, 1)?;
        let key = base.to_ascii_lowercase();
        if self.taken.insert(key.clone()) {
            return Ok(base.to_owned());
        }
        let mut n = self.next.get(&key).copied().unwrap_or(2).max(2);
        loop {
            reading.charge(Unit::ModelItems, 1)?;
            let candidate = format!("{base}_{n}");
            n = n.saturating_add(1);
            if self.taken.insert(candidate.to_ascii_lowercase()) {
                self.next.insert(key, n);
                return Ok(candidate);
            }
        }
    }
}

/// The name a property's row has before it is made unique: its name with each character that is no letter of A-Z or a-z, no digit and no `_` made `_`, cut to
/// [`MAX_ROW_NAME`] characters, and a `_` first when it would start with a digit (a formula cannot read `Prop.1x`).
pub(in crate::model) fn safe(name: &str) -> String {
    let mut out: String = name.chars().take(MAX_ROW_NAME).map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if out.is_empty() {
        out.push('_');
    }
    out
}

/// Accounts for one row in the wrapper's preflight. Only the label and value bytes need a separate retained charge:
/// the enclosing sheet pays for the row, its cells and their allocator overhead.
pub(in crate::model) fn admit_property(preflight: &mut cost::Tally, label_len: usize, value_len: usize) -> Result<usize, DrawioError> {
    preflight.charge(cost::PROP_ROW_BYTES.saturating_add(cost::text_bytes(label_len)).saturating_add(cost::text_bytes(value_len)))?;
    Ok(label_len.saturating_add(value_len))
}

/// The `Property` rows of `props` but the names `skip` says, and a row for `tags`: charged before they are made, and refused in words when the memory of the model has no room for them.
fn rows_of(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    props: &[(String, String)],
    skip: fn(&str) -> bool,
    tags: Option<&str>,
) -> Result<Made, DrawioError> {
    let room = MAX_ROWS_PER_SECTION.saturating_sub(usize::from(tags.is_some()));
    let (mut kept, mut dropped) = (0usize, 0u64);
    let mut preflight = b.tally;
    let mut payload = match tags {
        Some(tags) => admit_property(&mut preflight, "tags".len(), tags.len())?,
        None => 0,
    };
    // Each property is charged as it is looked at, before it is: the loop ends at the first one that does not fit, so that a wrapper that the memory has no room for costs the few it took
    // to find that out and not all of them.
    for (name, value) in props.iter().filter(|(name, _)| !skip(name)) {
        reading.charge(Unit::ModelItems, 1)?;
        if kept == room {
            dropped = dropped.saturating_add(1);
            continue;
        }
        kept += 1;
        payload = payload.saturating_add(admit_property(&mut preflight, cut(name, MAX_LABEL_BYTES).len(), value.len())?);
    }
    // Reserve before copying. Commit the retained charge only if all rows were made.
    let mut retained = b.tally;
    retained.charge(payload)?;
    let mut section = Section::new("Property", None);
    let mut names = RowNames::default();
    if tags.is_some() {
        names.reserve("drawio_tags");
    }
    let mut rows: Vec<Option<Box<str>>> = Vec::new();
    rows.try_reserve_exact(props.len()).map_err(|_| DrawioError::out_of_memory())?;
    let mut made = 0usize;
    for (name, value) in props {
        if skip(name) || made == room {
            rows.push(None);
            continue;
        }
        made += 1;
        let row = names.unique(&safe(name), reading)?;
        let label = cut(name, MAX_LABEL_BYTES);
        section.rows.push(named_row(
            &row,
            vec![("Label", DocCell::text_constant(label)), ("Value", DocCell::text_constant(value).with_unit("STR")), ("Type", DocCell::number(0.0))],
        ));
        rows.push(Some(Box::from(row.as_str())));
    }
    if let Some(tags) = tags {
        section.rows.push(named_row(
            "drawio_tags",
            vec![("Label", DocCell::text_constant("tags")), ("Value", DocCell::text_constant(tags).with_unit("STR")), ("Type", DocCell::number(0.0))],
        ));
    }
    let section = (!section.rows.is_empty()).then(|| Arc::new(section));
    b.tally = retained;
    b.paid = b.paid.saturating_add(payload);
    Ok(Made { section, rows, dropped })
}

/// Gives the shape its data: its properties, its tags, the link of its wrapper and its tooltip. The rows of its properties are left in `out.props` for the fields of
/// its text. A cell with no wrapper has none of it.
///
/// # Errors
/// The work of the rows is past the read's budget, or the rows would not fit in the memory of the model.
pub(in crate::model) fn write(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    out: &mut ShapeOut,
    facts: &PageFacts<'_>,
    (cell, cid): (&Cell, CellId),
) -> Result<(), DrawioError> {
    let Some(user) = cell.user.as_deref() else { return Ok(()) };
    let tags = user.tags.as_deref().filter(|t| !t.is_empty());
    if !user.props.is_empty() || tags.is_some() {
        let made = rows_of(b, reading, &user.props, |_| false, tags)?;
        if made.dropped > 0 {
            let label = &b.label;
            reading.note_lazy(cells_warn::TOO_MANY_PROPERTIES, || page_case(label, &cell.id));
        }
        out.sheet.sections.extend(made.section);
        out.props = Props { rows: made.rows };
    }
    if let Some(address) = user.link.as_deref() {
        match html::link_of(address) {
            Some(link) => put_link(b, reading, out, facts, cell, (link, user.link_target.as_deref() == Some("_blank")))?,
            None => {
                let label = &b.label;
                reading.note_lazy(warn::LINK_DROPPED, || page_case(label, &cell.id));
            }
        }
    }
    if let Some(tip) = user.tooltip.as_deref().filter(|t| !t.is_empty()) {
        tooltip(b, reading, out, facts, (cell, cid), user, tip)?;
    }
    Ok(())
}

pub(in crate::model) fn page_ref_source(name: &str) -> Option<String> {
    if name.is_empty() || name.trim() != name {
        return None;
    }
    Some(format!("Pages{}!ThePage!PAGENAME()", page_index_text(name)))
}

pub(in crate::model) fn page_ref_cell(name: &str) -> DocCell {
    let Some(source) = page_ref_source(name) else {
        return DocCell::text_constant(name).with_unit("STR");
    };
    let mut budget = usize::MAX;
    let formula = FormulaSlot::read(&source, &mut budget);
    if matches!(&formula, FormulaSlot::Local(f) if f.is_parsed()) {
        DocCell { formula, value: Some(Value::from_text(name)), unit: Some(Arc::from("STR")), ..DocCell::default() }
    } else {
        DocCell::text_constant(name).with_unit("STR")
    }
}

/// The shape's link: the row `Row_1` of `Hyperlink`. An address is kept as it is; a page link is made at once for a page already read and waits for the last page for another.
pub(in crate::model) fn put_link(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    out: &mut ShapeOut,
    facts: &PageFacts<'_>,
    cell: &Cell,
    (link, new_window): (Link, bool),
) -> Result<(), DrawioError> {
    let mut cells = Vec::new();
    match link {
        Link::Url(address) => {
            b.tally.charge(cost::text_bytes(address.len()))?;
            cells.push(("Address", DocCell::text_constant(&address)));
            if new_window {
                cells.push(("NewWindow", DocCell::number(1.0)));
            }
        }
        Link::Page(id) => {
            let known = (id.len() <= MAX_PAGE_ID).then(|| b.page_names.get(id.as_str()).cloned()).flatten();
            if let Some(name) = known {
                let cell = match page_ref_source(&name) {
                    Some(source) => {
                        let cell = b.forms().text_formula(&source, &name)?;
                        if matches!(&cell.formula, FormulaSlot::Local(f) if f.is_parsed()) {
                            cell
                        } else {
                            DocCell::text_constant(&name).with_unit("STR")
                        }
                    }
                    None => DocCell::text_constant(&name).with_unit("STR"),
                };
                cells.push(("SubAddress", cell));
            } else if id.len() <= MAX_PAGE_ID {
                // A page that comes after this one may have the id: the row waits for it.
                b.wait_for(facts.text.page_id, out.id, What::Link(Box::from(id.as_str())))?;
                cells.push(("SubAddress", DocCell::text_constant("")));
            } else {
                let label = &b.label;
                reading.note_lazy(warn::LINK_DROPPED, || page_case(label, &cell.id));
                return Ok(());
            }
        }
    }
    let mut section = Section::new("Hyperlink", None);
    section.rows.push(named_row("Row_1", cells));
    out.sheet.sections.push(Arc::new(section));
    Ok(())
}

/// The shape's `Comment`: the tooltip, with its placeholders copied when the wrapper has them on.
fn tooltip(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    out: &mut ShapeOut,
    facts: &PageFacts<'_>,
    (cell, cid): (&Cell, CellId),
    user: &UserObject,
    tip: &str,
) -> Result<(), DrawioError> {
    let shown = if user.placeholders {
        let room = reading.limits.max_label_bytes;
        let mut expander = Expander::new(facts, (cell, cid), (false, false), room, reading.limits.max_placeholders);
        let mut shown = String::new();
        for piece in expander.run(reading, &mut b.lookups, tip)? {
            match piece {
                Piece::Text(t) | Piece::Field(_, t) => shown.push_str(&t),
            }
        }
        if expander.cut {
            let label = &b.label;
            reading.note_lazy(html::warn::LABEL_TOO_LONG, || page_case(label, &cell.id));
        }
        shown
    } else {
        tip.to_owned()
    };
    let shown: String = shown.chars().filter(|c| !turns_text_round(*c)).collect();
    b.tally.charge(cost::text_bytes(shown.len()))?;
    out.sheet.cells.put("Comment", DocCell::text_constant(&shown));
    Ok(())
}

/// The page's own data: the `Property` rows of the root cell's wrapper but for the names draw.io reserves, which are lost and counted, and its `tags` as the `drawio_tags` row.
///
/// # Errors
/// The work of the rows is past the read's budget, or the rows would not fit in the memory of the model.
pub(in crate::model) fn page(b: &mut Builder, reading: &mut Reading<'_>, graph: &Graph) -> Result<Option<Arc<Section>>, DrawioError> {
    let Some(cell) = graph.root.and_then(|r| graph.cell(r)) else { return Ok(None) };
    let Some(user) = cell.user.as_deref() else { return Ok(None) };
    let tags = user.tags.as_deref().filter(|tags| !tags.is_empty());
    // The names are looked at for the reserved three before the rows are made: charged as the properties are, before the look.
    reading.charge(Unit::ModelItems, u64::try_from(user.props.len()).unwrap_or(u64::MAX))?;
    for (name, _) in user.props.iter().filter(|(name, _)| RESERVED.contains(&name.as_str())) {
        let label = &b.label;
        reading.note_lazy(warn::PAGE_DATA_DROPPED, || format!("{label}: {name}"));
    }
    let made = rows_of(b, reading, &user.props, |name| RESERVED.contains(&name), tags)?;
    if made.dropped > 0 {
        let label = &b.label;
        reading.note_lazy(cells_warn::TOO_MANY_PROPERTIES, || page_case(label, &cell.id));
    }
    Ok(made.section)
}

/// Gives the drawing the file's own properties: each of `vars` a custom property that is a string, in the form the `.odg` reader's are.
///
/// # Errors
/// The work is past the read's budget, or the properties would not fit in the memory of the model.
pub(in crate::model) fn vars(b: &mut Builder, reading: &mut Reading<'_>, doc: &mut Document, file: &Mxfile) -> Result<(), DrawioError> {
    if file.vars.is_empty() {
        return Ok(());
    }
    reading.charge(Unit::ModelItems, u64::try_from(file.vars.len()).unwrap_or(u64::MAX))?;
    let bytes: usize =
        file.vars.iter().map(|(n, v)| cost::text_bytes(n.len()).saturating_add(cost::text_bytes(v.len()))).fold(0, usize::saturating_add);
    b.tally.charge(bytes.saturating_add(file.vars.len().saturating_mul(std::mem::size_of::<CustomProp>())))?;
    let custom = &mut Arc::make_mut(&mut doc.props).custom;
    custom.try_reserve(file.vars.len()).map_err(|_| DrawioError::out_of_memory())?;
    for (name, value) in &file.vars {
        custom.push(CustomProp {
            format: Format::Odf,
            name: Arc::from(name.as_str()),
            value_type: Arc::from("string"),
            value: Arc::from(value.as_str()),
            raw: RawAttrs::new(),
        });
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/contents/data/tests.rs"]
mod tests;
