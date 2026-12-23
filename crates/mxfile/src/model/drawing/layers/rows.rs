//! The data of a page's layers as rows of the page's Shape Data.
//!
//! A layer has no place for data, so every attribute of its wrapper but `id` and `label` becomes a `Property` row of the page sheet: the properties in the order written, then `tooltip`,
//! `link`, `linkTarget`, `placeholders` and `tags`. A row is named [`LAYER_ROW_PREFIX`] and the attribute's name made safe, and is labelled `<layer>: <attribute>`, with the layer's name
//! as its `Layer` row holds it. The save reads the two back and gives each row to its layer (`draw/diagram_copy/layers/rows.rs` of the engine). A layer that is renamed or removed after the
//! open has no wrapper to take its rows back: the save writes them as the page's own data, and nothing is lost. A link that is no web address is left out, as a shape's is.

use std::sync::Arc;

use diacraft_doc::{Cell, MAX_ROWS_PER_SECTION, Section};

use crate::error::DrawioError;
use crate::html::{self, Link};
use crate::model::Builder;
use crate::model::contents::data::{MAX_LABEL_BYTES, MAX_ROW_NAME, RowNames, admit_property, safe, warn};
use crate::model::contents::lookup::cut;
use crate::model::passes::kit::named_row;
use crate::read::cells::{CellId, Graph, UserObject, warn as cells_warn};
use crate::report::{Reading, Unit, page_case};
use crate::write::file::LAYER_ROW_PREFIX;

/// A layer whose wrapper has rows to make: its row's name, its wrapper and the web address its link holds.
struct Held<'a> {
    name: &'a str,
    user: &'a UserObject,
    link: Option<String>,
}

impl Held<'_> {
    /// The attributes that become rows, each with its value, in the order of their rows.
    fn attributes(&self) -> Vec<(&str, &str)> {
        fn filled(held: &Option<String>) -> Option<&str> {
            held.as_deref().filter(|text| !text.is_empty())
        }
        let mut out: Vec<(&str, &str)> = self.user.props.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
        out.extend(filled(&self.user.tooltip).map(|tip| ("tooltip", tip)));
        if let Some(link) = self.link.as_deref() {
            out.push(("link", link));
            out.extend(self.user.link_target.as_deref().map(|target| ("linkTarget", target)));
        }
        if self.user.placeholders {
            out.push(("placeholders", "1"));
        }
        out.extend(filled(&self.user.tags).map(|tags| ("tags", tags)));
        out
    }
}

/// Whether the wrapper holds anything that becomes a row. A page's only layer that holds nothing gets no `Layer` row.
pub(super) fn holds_rows(user: &UserObject) -> bool {
    let held = Held { name: "", user, link: web_address(user) };
    !held.attributes().is_empty()
}

/// The wrapper's link when it is a web address.
fn web_address(user: &UserObject) -> Option<String> {
    match html::link_of(user.link.as_deref()?) {
        Some(Link::Url(address)) => Some(address),
        _ => None,
    }
}

/// The layers of the page that have rows to make, in order. A link that is no web address is counted as dropped.
fn held<'a>(
    b: &Builder,
    reading: &mut Reading<'_>,
    graph: &'a Graph,
    cells: &[CellId],
    layers: Option<&'a Section>,
) -> Result<Vec<Held<'a>>, DrawioError> {
    let mut out = Vec::new();
    for (position, id) in cells.iter().enumerate() {
        let Some(cell) = graph.cell(*id) else { continue };
        let Some(user) = cell.user.as_deref() else { continue };
        reading.charge(Unit::ModelItems, u64::try_from(user.props.len()).unwrap_or(u64::MAX))?;
        let link = web_address(user);
        if user.link.is_some() && link.is_none() {
            let label = &b.label;
            reading.note_lazy(warn::LINK_DROPPED, || page_case(label, &cell.id));
        }
        let name = layers.and_then(|section| section.rows.get(position)).and_then(|row| row.cells.get("Name")).and_then(|c| c.value.as_ref());
        if let Some(name) = name {
            out.push(Held { name: name.text(), user, link });
        }
    }
    Ok(out)
}

/// The label of a layer's row: `<layer>: <attribute>`, cut as a shape's row's is.
fn label_of(layer: &str, attribute: &str) -> String {
    let tagged = format!("{layer}: {attribute}");
    cut(&tagged, MAX_LABEL_BYTES).to_owned()
}

/// The page's rows with those of its layers' wrappers added. `cells` are the layer cells that are rows, and `layers` is the page's `Layer` section, whose names tag the rows. The rows are charged to the model before any is made,
/// as the rows of a shape's wrapper are.
///
/// # Errors
/// The work of the rows is past the read's budget, or the rows would not fit in the memory of the model.
pub(in crate::model) fn add(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    graph: &Graph,
    cells: &[CellId],
    layers: Option<&Section>,
    page: Option<Arc<Section>>,
) -> Result<Option<Arc<Section>>, DrawioError> {
    let wrappers = held(b, reading, graph, cells, layers)?;
    let made = || wrappers.iter().flat_map(|held| held.attributes().into_iter().map(move |(attribute, value)| (held.name, attribute, value)));
    let room = MAX_ROWS_PER_SECTION.saturating_sub(page.as_ref().map_or(0, |section| section.rows.len()));
    let mut preflight = b.tally;
    let (mut payload, mut count, mut dropped) = (0usize, 0usize, 0u64);
    for (layer, attribute, value) in made() {
        reading.charge(Unit::ModelItems, 1)?;
        if count == room {
            dropped = dropped.saturating_add(1);
            continue;
        }
        count += 1;
        payload = payload.saturating_add(admit_property(&mut preflight, label_of(layer, attribute).len(), value.len())?);
    }
    if dropped > 0 {
        let label = &b.label;
        reading.note_lazy(cells_warn::TOO_MANY_PROPERTIES, || label.clone());
    }
    if count == 0 {
        return Ok(page);
    }
    // Reserve before copying. Commit the retained charge only if all rows were made.
    let mut retained = b.tally;
    retained.charge(payload)?;
    let mut section = page.map_or_else(|| Section::new("Property", None), Arc::unwrap_or_clone);
    let mut names = RowNames::default();
    for row in &section.rows {
        if let Some(name) = row.name.as_deref() {
            names.reserve(name);
        }
    }
    for (layer, attribute, value) in made().take(count) {
        let base: String = format!("{LAYER_ROW_PREFIX}{}", safe(attribute)).chars().take(MAX_ROW_NAME).collect();
        let name = names.unique(&base, reading)?;
        let label = label_of(layer, attribute);
        section.rows.push(named_row(
            &name,
            vec![("Label", Cell::text_constant(&label)), ("Value", Cell::text_constant(value).with_unit("STR")), ("Type", Cell::number(0.0))],
        ));
    }
    b.tally = retained;
    b.paid = b.paid.saturating_add(payload);
    Ok(Some(Arc::new(section)))
}
