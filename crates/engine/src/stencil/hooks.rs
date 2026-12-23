//! The stencil hooks: what the shapes of a drawing ask of their master that must keep working with no family table in the program, in one registry
//! keyed by master id (`docs/architecture.md`, "The stencil hooks").
//!
//! Every caller outside this module reaches through it: the effects of a master's menu rows and the dialog of its drop (
//! [`declaration`]), the cells a drop from a stencil that lists another's master writes ([`member_change`]), the drag laws of control
//! handles ([`control_drag_writes`]), the drops a rule makes in place of a shape (the swimlanes, BPMN's Pool
//! and Lane), what a drop writes besides the master, and what runs after a drop. A hook reads the shape, the shape's own master in the drawing and
//! the stencil index, never a family table or a stencil file; the little data it needs beyond the index stands beside it, and `tests` holds each such
//! table to the family's own for every master. A catalogue with no index (a test's synthetic one, and the generator of the index) answers from its
//! tables.

mod arms;
pub(in crate::stencil) mod blocks;
mod border;
pub(in crate::stencil) mod bpmn;
pub(in crate::stencil) mod charts;
mod declared;
pub(in crate::stencil) mod dims;
mod duct_join;
pub(in crate::stencil) mod evidence;
pub(in crate::stencil) mod extras;
mod fields;
pub(in crate::stencil) mod kinds;
mod legend;
pub(in crate::stencil) mod org;
pub(in crate::stencil) mod parking;
mod pipe_split;
mod road_width;
pub(in crate::stencil) mod smart_roads;
pub(in crate::stencil) mod sticky;
pub(in crate::stencil) mod todo;
pub(in crate::stencil) mod topics;
mod uml_lists;
mod wireframe_lists;

use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef, Text, TextPart};

use super::family::BuiltGroup;
use super::{MasterSpec, PartKind, ShapeChange, catalogue, dress, index};
use crate::draw::Problem;
use crate::report::{REPORTS, Report};

pub(crate) use declared::declaration;
pub(crate) use org::{Kind, Look, dressing, family_of, master_of};
pub(crate) use pipe_split::Split;

/// The groups a rule builds in place of a shape.
static BUILT: [&BuiltGroup; 1] = [&crate::draw::garden::key::PLANTING_KEY];

/// Whether the catalogue answers from the stencil index. It reads nothing and makes nothing, so a hook may ask while the catalogue is being made.
fn indexed() -> bool {
    catalogue::current().records().is_some()
}

/// What the index holds of the built-in master `id`.
fn record(id: &str) -> Option<&'static index::Master> {
    static BY_ID: LazyLock<HashMap<&'static str, &'static index::Master>> = LazyLock::new(|| {
        let mut by_id = HashMap::new();
        for master in index::records().unwrap_or_default().iter().flat_map(|stencil| stencil.masters.iter()) {
            by_id.entry(master.id.as_str()).or_insert(master);
        }
        by_id
    });
    BY_ID.get(id).copied()
}

/// The number the cell `addr` of shape `id` of `page` holds or inherits.
pub(super) fn shape_number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

// ---- what a drop writes ------------------------------------------------------------------------------------------------------------------------------------------------------

/// The cells a drop of `spec` from the stencil `stencil` writes on the instance, where its listing there says some.
pub(crate) fn member_change(stencil: &str, spec: &MasterSpec) -> Option<ShapeChange> {
    if indexed() { blocks::change(stencil, spec.id) } else { catalogue::current().context_of(stencil, spec.id).and_then(|context| context.instance) }
}

/// The text a shape dropped from `spec` holds of its own: the shown form of the fields of the master's text, which lives in the text that holds it, or a placeholder. `None` for a master
/// whose drops show the master's.
pub(crate) fn dropped_text(spec: &MasterSpec) -> Option<Text> {
    if !indexed() {
        return spec.dress().and_then(dress::dropped_text);
    }
    match record(spec.id)?.says.as_ref()? {
        index::Says::Fields(fields) => Some(dress::shown_text(fields.iter().map(|field| (field.chars, field.text.as_str(), field.line_after)))),
        index::Says::Words(words) => Some(Text { parts: vec![TextPart::Chars(Arc::from(words.as_str()))], ..Text::default() }),
    }
}

/// Whether a drop of the built-in master `id` makes more shapes than its own: a wireframe bar or list, a task list, a UML classifier, a Crow's Foot entity, an alternative fragment.
#[cfg_attr(
    not(any(test, feature = "test-support")),
    expect(dead_code, reason = "a test that counts a drop's shapes reads it through `test-support`")
)]
pub(crate) fn fills_on_drop(id: &str) -> bool {
    wireframe_lists::fills_on_drop(id) || todo::fills_on_drop(id) || uml_lists::fills_on_drop(id)
}

// ---- the drops a rule makes --------------------------------------------------------------------------------------------------------------------------------------------------

/// The report a drop of `spec` runs in place of a shape.
pub(crate) fn report_of(spec: &MasterSpec) -> Option<&'static Report> {
    if !indexed() {
        return super::meta::catalog_of(spec).and_then(|catalog| catalog.report);
    }
    let id = record(spec.id)?.report.as_deref()?;
    REPORTS.iter().find(|report| report.id == id).copied()
}

/// The group a drop of `spec` places in place of a shape.
pub(crate) fn built_of(spec: &MasterSpec) -> Option<&'static BuiltGroup> {
    if !indexed() {
        return catalogue::current().built_of(spec.id);
    }
    let word = record(spec.id)?.built.as_deref()?;
    BUILT.iter().find(|group| group.id == word).copied()
}

/// Whether a drop of `spec` is put in a structure of lanes by rule, and makes no shape of its own there: the Swimlanes and the Separators of the Cross-Functional Flowchart
/// stencil, told by their ids.
pub(crate) fn lays_lanes(spec: &MasterSpec) -> bool {
    super::xfunc::is_part(spec.id)
}

/// What part of a structure `spec` is, where its drop is put in one: BPMN's Pool and Lane.
pub(crate) fn part_kind(spec: &MasterSpec) -> Option<PartKind> {
    if !indexed() {
        return match spec.dress().map(|dress| dress.role) {
            Some(super::Role::Part(kind)) => Some(kind),
            _ => None,
        };
    }
    match record(spec.id)?.part_kind.as_deref()? {
        "swimlane" => Some(PartKind::Swimlane),
        "separator" => Some(PartKind::Separator),
        "pool" => Some(PartKind::Pool),
        "lane" => Some(PartKind::Lane),
        _ => None,
    }
}

/// The connection points of `spec` at a box of `width` by `height`, as [`MasterSpec::connection_offsets_at`] gives them.
pub(crate) fn connection_offsets(spec: &MasterSpec, width: f64, height: f64) -> Vec<(f64, f64)> {
    if !indexed() {
        return spec.connection_offsets_at(width, height);
    }
    let value = |[w, h, min, k, rad, rs]: index::Coordinate| super::Co { w, h, min, k, rad, rs }.value(width, height);
    record(spec.id).map_or_else(Vec::new, |master| master.points.iter().map(|[x, y]| (value(*x), value(*y))).collect())
}

// ---- the drag of a control handle --------------------------------------------------------------------------------------------------------------------------------------------

/// The writes of a drag of the control handle `row` of shape `id` that the master `spec` gives a law of its own, as a `sheet.set_cells` request; `None` leaves the drag
/// to the generic rule. Each law looks at the master's id before it reads the drawing.
pub(crate) fn control_drag_writes(spec: &MasterSpec, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<serde_json::Value> {
    let master = spec.id;
    evidence::control_drag_writes(master, doc, page, id, row, delta)
        .or_else(|| road_width::control_drag_writes(master, doc, page, id, row, delta))
        .or_else(|| legend::ride_writes(master, doc, page, id, row, delta))
        .or_else(|| spec.border_control_writes(doc, page, id, None, row, delta))
        .or_else(|| arms::arm_writes(master, doc, page, id, row, delta))
        .or_else(|| charts::drag(master, doc, page, id, row, delta))
        .or_else(|| todo::drag(master, doc, page, id, row, delta))
        .or_else(|| uml_lists::control_drag_writes(spec, doc, page, id, row, delta))
}

// ---- after a drop, a move or a change of the page ----------------------------------------------------------------------------------------------------------------------------

/// A wireframe bar or list dropped as shape `id` makes its items: words for the drop's answer. The new `ID`s are above `above`.
pub(crate) fn wireframe_items(doc: &mut Document, page: u32, id: u32, master: &str, above: u32) -> Result<Option<String>, Problem> {
    wireframe_lists::on_drop(doc, page, id, master, above)
}

/// A UML classifier or a Crow's Foot entity dropped as shape `id` makes its items: their `ID`s, none for any other master.
pub(crate) fn uml_items(doc: &mut Document, page: u32, id: u32, master: &str, above: u32) -> Result<Vec<u32>, Problem> {
    uml_lists::on_drop(doc, page, id, master, above)
}

/// A task list dropped as shape `id` makes its tasks: words for the drop's answer.
pub(crate) fn task_items(doc: &mut Document, page: u32, id: u32, master: &str, above: u32) -> Result<Option<String>, Problem> {
    todo::on_drop(doc, page, id, master, above)
}

/// The ducts among `ids`, just dropped or moved, join the ducts under their points.
pub(crate) fn ducts_arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    duct_join::arrive(doc, page, ids)
}

/// A valve dropped as shape `id` with its centre at `at` splits the pipeline under it.
pub(crate) fn split_pipeline(
    doc: &mut Document,
    page: u32,
    id: u32,
    spec: &MasterSpec,
    at: (f64, f64),
    above: u32,
) -> Result<Option<Split>, Problem> {
    pipe_split::on_drop(doc, page, id, spec, at, above)
}

/// The fields of a dimension, a Room measure, a banner or a title block dropped as shape `id` take their formulas and show what they work out to.
pub(crate) fn show_fields(doc: &mut Document, page: u32, id: u32, spec: &MasterSpec, now: Option<i64>) {
    fields::on_drop(doc, page, id, spec, now);
}

/// [`show_fields`] again for every such shape of `page`, after a change of the page's drawing scale or units.
pub(crate) fn refresh_fields(doc: &mut Document, page: u32) {
    fields::refresh_page(doc, page);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/hooks/tests.rs"]
mod tests;
