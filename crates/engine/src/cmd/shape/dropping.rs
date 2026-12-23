//! The phases of `shape.drop`: the masters a rule drops instead, the work inside the edit and the answer.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::{Held, add_snap, add_split, dropped_tops, hold, snap_dropped, split_landed};
use crate::Session;
use crate::cmd::params::page_scale;
use crate::cmd::snap_params::{self, Ask};
use crate::draw::{self, Problem};
use crate::error::Result;
use crate::stencil::hooks::Look;
use crate::stencil::{self, MasterSpec, PartKind};

/// What the drop knows before its edit: the page, the master, the place and the session's settings.
#[derive(Clone, Copy)]
pub(super) struct DropPlace<'a> {
    pub(super) page: u32,
    pub(super) spec: &'static MasterSpec,
    pub(super) from: Option<&'a str>,
    pub(super) at: (f64, f64),
    pub(super) above: u32,
    pub(super) ask: Option<Ask>,
    pub(super) read: Option<&'a snap_params::Settled>,
    pub(super) follow: bool,
    pub(super) today: jiff::civil::Date,
    pub(super) now: Option<i64>,
    pub(super) into_group: Option<u32>,
    /// Whether the page grows for the shape (a batch of drops grows it once, after the last).
    pub(super) fit: bool,
}

/// What the edit of a drop of a stencil's master does with the instance that was made: the page, the place and the session's settings.
#[derive(Clone, Copy)]
pub(super) struct Landing<'a> {
    pub(super) page: u32,
    pub(super) at: (f64, f64),
    pub(super) above: u32,
    pub(super) ask: Option<Ask>,
    pub(super) read: Option<&'a snap_params::Settled>,
    pub(super) follow: bool,
    pub(super) into_group: Option<u32>,
    /// Whether the page grows for the shape.
    pub(super) fit: bool,
}

/// The drop of a stencil's master after [`land`]: what was made, the snap, what was passed over, the connector split and the group joined.
pub(super) struct Landed {
    pub(super) done: stencil::OpenedDrop,
    pub(super) snapped: Option<Held>,
    pub(super) locked: Vec<String>,
    pub(super) split: Option<(u32, u32)>,
    pub(super) joined: draw::group_drop::Joined,
}

/// What the edit of a drop made.
pub(super) struct DropMade {
    pub(super) info: draw::DropInfo,
    pub(super) k: f64,
    pub(super) snapped: Option<Held>,
    pub(super) notes: Vec<String>,
    pub(super) linked: Option<draw::relayout::org::Dropped>,
    pub(super) split: Option<(u32, u32)>,
    pub(super) family: Option<Look>,
    pub(super) joined: draw::group_drop::Joined,
}

/// Runs the masters whose drop is done by a rule instead of a shape: a report, a built group, a lane or phase, a pool or a lane. Such a drop uses neither `snap` nor
/// `into_group` (`asked`: whether each was given), and its answer says so in `notes`, as a shape that does not join the group named does.
pub(super) fn dispatch_special(
    s: &mut Session,
    spec: &'static MasterSpec,
    page: u32,
    x: f64,
    y: f64,
    (snap, into_group): (bool, Option<u32>),
) -> Result<Option<Value>> {
    let Some(mut done) = run_special(s, spec, page, x, y)? else { return Ok(None) };
    let mut notes = Vec::new();
    if let Some(group) = into_group {
        notes.push(format!("`into_group` is not used by this master, which places what it makes by its own rule: nothing joined group {group}"));
    }
    if snap {
        notes.push("`snap` is not used by this master, which places what it makes by its own rule: nothing was snapped".to_owned());
    }
    super::add_notes(&mut done, notes);
    Ok(Some(done))
}

/// The rule of [`dispatch_special`] that drops `spec`, if one does.
fn run_special(s: &mut Session, spec: &'static MasterSpec, page: u32, x: f64, y: f64) -> Result<Option<Value>> {
    // A report master runs its report and places its table at the drop point, and no shape of its own (`cmd/file/report.rs`).
    if let Some(report) = spec.report() {
        return crate::cmd::report::run_dropped(s, report, page, (x, y)).map(Some);
    }
    // A master whose drop places a group a rule builds places that group and no shape of its own (`cmd/stencils.rs`).
    if let Some(group) = spec.built_group() {
        return crate::cmd::stencils::drop_built(s, group, page, (x, y)).map(Some);
    }
    // The Swimlane and the Separator of the Cross-Functional Flowchart stencil are inserted in the lanes and the phases, not dropped as shapes of their own.
    if stencil::hooks::lays_lanes(spec) {
        return crate::cmd::swimlane::drop_part(s, spec, page, x, y).map(Some);
    }
    // BPMN's Pool makes a structure of swimlanes, and its Lane is put into the pool under it (`cmd/containers/swimlane.rs`); a lane dropped anywhere else is the shape its master draws.
    match spec.part_kind() {
        Some(PartKind::Pool) => {
            // The Pool is made by code and not by an instance of its master, so the range of eight of the page's scale (`draw/page/drop_scale.rs`) is taken here, as the window's
            // preview takes it (`snap::drop_preview`): a built-in master is drawn at 1:1, and beyond the range of eight the pool keeps its size on paper (the master's times the ratio, which is `k`);
            // within it, its drawing size.
            let k = page_scale(s, page);
            // The size and the drawing units that one inch of it is in: the least of a lane is held to the size in its own unit.
            let (size, inch) = draw::drop_scale::built_in_fit(spec.width, spec.height, k);
            return crate::cmd::swimlane::drop_pool(s, page, (x, y), size, inch).map(Some);
        }
        Some(PartKind::Lane) => {
            if let Some(done) = crate::cmd::swimlane::drop_lane(s, page, x, y)? {
                return Ok(Some(done));
            }
        }
        _ => {}
    }
    Ok(None)
}

/// The work a drop does inside its edit, from the master's rule to the split of a connector under the shape.
pub(super) fn place_dropped(doc: &mut Document, k: f64, place: &DropPlace<'_>) -> std::result::Result<DropMade, Problem> {
    let DropPlace { page, spec, from, at: (x, y), above, ask, read, follow, today, now, into_group, fit } = *place;
    // A position of the ten org chart families is dropped as the master of the same kind in the chart's family, in this same edit; one dropped in its
    // place is its own stencil's master, so the stencil asked for no longer names it.
    let dropping = draw::relayout::org_family::drop_master(doc, page, spec);
    let (spec, from) = (dropping.spec, if dropping.family.is_some() { None } else { from });
    // The new shape joins the layers the master names in the stencil it is dropped from.
    // The stencil is named to the drop by its id, whichever of its titles the caller wrote.
    let held = from.and_then(stencil::named_stencil).map(|stencil| stencil.id);
    let before = doc.page(page).map_or(0, |p| p.shapes.len());
    let mut info = draw::drop_shape_from(doc, page, spec, (x * k, y * k), above, draw::Follow::Page, held)?;
    // A drop from a stencil that lists another's master, where something differs, writes it on the instance.
    if let Some(stencil) = from.and_then(stencil::named_stencil)
        && let Some((width, height)) = draw::apply_membership(doc, page, info.id, stencil.id, spec)?
    {
        (info.width, info.height) = (width, height);
    }
    crate::draw::layers::join_active(doc, page, info.id)?;
    // The shape is snapped where it fell, in the same undo step.
    let snapped = snap_dropped(doc, read, page, k, (x, y), &info, ask)?;
    // A page with Auto Size on grows to take the shape in (`draw/page/page_fit.rs`), in the same undo step.
    if fit {
        draw::fit_page(doc, page, &[info.id])?;
    }
    // Pulled to a guide, it is held to it.
    let snapped = snapped.map(|sn| hold(doc, page, &[info.id], sn)).transpose()?;
    // A shape let go over a group that accepts drops joins it, and a container leaves it to the group.
    let joined = super::group_drop::join_dropped(doc, page, into_group, &[info.id])?;
    // A shape dropped inside a container joins it; one on a locked layer is passed over, and noted.
    let locked = if joined.ids.is_empty() { draw::container::arrive(doc, page, &[info.id])?.locked } else { Vec::new() };
    let notes = draw::container::locked_notes(doc, page, &locked)?;
    // A duct dropped with its point on another duct's turns into place, takes its size and glues to it, in the same undo step.
    crate::stencil::hooks::ducts_arrive(doc, page, &[info.id])?;
    // A position of an org chart dropped inside another becomes its report, and the chart is laid out again, in this same edit.
    let (linked, left) = draw::relayout::org::on_drop_with(doc, page, info.id, (x * k, y * k), above.max(info.id), dropping.positions.as_deref());
    let mut notes = notes;
    notes.extend(left);
    // The containers on a locked layer the layout passed over are noted too.
    if let Some(done) = &linked {
        notes.extend(draw::container::locked_notes(doc, page, &done.laid.done.passed)?);
    }
    // A calendar, a Gantt Chart frame or a timeline builds itself with its defaults, and a milestone or an event takes its dates from where it lands, in this same edit.
    notes.extend(crate::schedule::on_drop(doc, page, info.id, spec.id, (x * k, y * k), today, above.max(info.id))?);
    // A wireframe bar or list fills itself with its items, in this same edit.
    notes.extend(stencil::hooks::wireframe_items(doc, page, info.id, spec.id, above.max(info.id))?);
    // A UML classifier makes its items, in this same edit, and is as tall as they are: the answer says its size as it now stands.
    if !stencil::hooks::uml_items(doc, page, info.id, spec.id, above.max(info.id))?.is_empty()
        && let Some(frame) = draw::shape_frame(doc, page, info.id)
    {
        (info.width, info.height) = (frame.width, frame.height);
    }
    // A task list fills itself with its tasks, in this same edit.
    notes.extend(stencil::hooks::task_items(doc, page, info.id, spec.id, above.max(info.id))?);
    // A page that has a theme gives it to the new shape (`theme/apply.rs`), in the same undo step, once the builders above have made what the drop makes: the items a
    // list fills itself with, and every other top-level shape (a Gantt chart's rows and columns, a timeline's parts: the last ones of the page's list), in one pass, so that they
    // follow it through their masters too.
    let made = dropped_tops(doc, page, before, info.id);
    crate::theme::new_shapes(doc, page, &made, follow)?;
    // A valve dropped on a pipeline splits it, in this same edit; a split that fails leaves the valve where it fell, and says so.
    let split = match stencil::hooks::split_pipeline(doc, page, info.id, spec, (x * k, y * k), above.max(info.id)) {
        Ok(split) => split.map(|done| (done.cut, done.added)),
        Err(problem) => {
            notes.push(format!("the pipeline under the valve was not split: {}", problem.message));
            None
        }
    };
    // A dimension, a Room measure or a title block shows what its fields work out to where it lands.
    stencil::hooks::show_fields(doc, page, info.id, spec, now);
    // A shape dropped on a connector splits it, in this same edit. It comes last, so that it reads the shape where the hooks
    // above left it and as they built it; a valve that split a pipeline and a position that became a report made a connector of their own, and split nothing more.
    let split = match (split, &linked) {
        (Some(done), _) => Some(done),
        (None, Some(_)) => None,
        (None, None) if joined.ids.is_empty() => split_landed(doc, page, info.id, above.max(info.id), &mut notes),
        (None, None) => None,
    };
    Ok(DropMade { info, k, snapped, notes, linked, split, family: dropping.family, joined })
}

/// What every drop of a stencil's master does after the instance is made (`done`), in the drop's own edit; `k` is the page's drawing units to a paper inch.
pub(super) fn land(doc: &mut Document, k: f64, done: stencil::OpenedDrop, landing: &Landing<'_>) -> std::result::Result<Landed, Problem> {
    let Landing { page, at: (x, y), above, ask, read, follow, into_group, fit } = *landing;
    // The instance and its members follow the page's theme where the master gives them no style, or keep their own look.
    crate::theme::new_shapes(doc, page, &[done.info.id], follow)?;
    crate::draw::layers::join_active(doc, page, done.info.id)?;
    let snapped = snap_dropped(doc, read, page, k, (x, y), &done.info, ask)?;
    if fit {
        draw::fit_page(doc, page, &[done.info.id])?;
    }
    let snapped = snapped.map(|sn| hold(doc, page, &[done.info.id], sn)).transpose()?;
    // A shape let go over a group that accepts drops joins it, and a container leaves it to the group.
    let joined = super::group_drop::join_dropped(doc, page, into_group, &[done.info.id])?;
    let held = if joined.ids.is_empty() { draw::container::arrive(doc, page, &[done.info.id])?.locked } else { Vec::new() };
    let mut locked = draw::container::locked_notes(doc, page, &held)?;
    // A shape dropped on a connector splits it, in this same edit, after the hooks above as for a built-in master.
    let split = if joined.ids.is_empty() { split_landed(doc, page, done.info.id, above.max(done.highest_id), &mut locked) } else { None };
    Ok(Landed { done, snapped, locked, split, joined })
}

/// The answer of `shape.drop`: the shape's place and size, notes, scale factor, split, family, join and snap.
pub(super) fn drop_answer(page: u32, made: DropMade) -> Value {
    let DropMade { info, k, snapped, mut notes, linked, split, family, joined } = made;
    let mut out =
        json!({ "id": info.id, "master": info.master, "name": info.name, "page": page, "width": info.width / k, "height": info.height / k });
    // A drop beyond the range of eight of the page's drawing scale says the factor it wrote (`draw/page/drop_scale.rs`), and one whose ratio could not be used says why.
    notes.extend(info.note.clone());
    if let Some(factor) = info.drop_scale {
        out["drop_on_page_scale"] = json!(factor);
    }
    if !notes.is_empty() {
        out["notes"] = json!(notes);
    }
    super::group_drop::note_joined(&mut out, &joined);
    if let Some(done) = &linked {
        out["reports_to"] = json!(done.manager);
        out["connector"] = json!(done.linked.connector);
    }
    add_split(&mut out, split);
    // The chart's family, when the master dropped is not the one asked for.
    if let Some(look) = family {
        out["family"] = json!(look.word());
    }
    add_snap(&mut out, snapped.as_ref());
    out
}
