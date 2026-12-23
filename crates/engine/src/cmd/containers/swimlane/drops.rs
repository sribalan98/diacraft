//! Drops of the Cross-Functional Flowchart's lanes into a drawing: [`drop_part`], [`drop_pool`] and [`drop_lane`].

use serde_json::{Value, json};

use super::{second_half, settle_new, within};
use crate::Session;
use crate::cmd::params::page_scale;
use crate::draw;
use crate::draw::container::Dir;
use crate::draw::container::swimlane::{self, Create, POOL_LANE_LABEL, Place, PoolCreate};
use crate::error::{Result, bad, failed};
use crate::stencil::swimlane::{LANE_LABEL, PHASE_LABEL};
use crate::stencil::{MasterSpec, xfunc};
use crate::undo_label;

/// A drop of a Swimlane or a Separator (horizontal or vertical) of the Cross-Functional Flowchart stencil at the paper-inch point (`x`, `y`) of page `page` (`shape.drop`): on a
/// page that has a structure of lanes a Swimlane is **inserted** in the list of lanes under the point, before the lane it is dropped on when the point is in its first half and after it when it is in
/// its second (at the end when no lane is under it), and a Separator splits the phase it is dropped across, at the point. **On a page with no lanes** a Swimlane makes a structure centred on the
/// point ([`create_by_drop`]) and a Separator is refused. → `{id, master: null, name, page, width, height}` as a drop answers.
pub(in crate::cmd) fn drop_part(s: &mut Session, spec: &MasterSpec, page: u32, x: f64, y: f64) -> Result<Value> {
    const ID: &str = "shape.drop";
    let found = {
        let doc = s.document_or(ID)?;
        swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?
    };
    let lane = matches!(spec.id, xfunc::SWIMLANE | xfunc::SWIMLANE_VERTICAL);
    // The structure the point is over, else the page's first.
    let at = found.iter().position(|st| within(&st.rect, x, y)).unwrap_or(0);
    let Some(here) = found.get(at) else {
        if lane {
            return create_by_drop(s, spec, page, (x, y));
        }
        return Err(bad(ID, "a separator needs a cross-functional flowchart: drop a Swimlane on the page first"));
    };
    let k = page_scale(s, page);
    let above = s.id_floor(page);
    if lane {
        let under = here.lanes.iter().find(|l| within(&l.rect, x, y));
        let (target, place) = match under {
            Some(lane) => {
                let [x0, y0, x1, y1] = lane.rect.unwrap_or([0.0; 4]);
                (Some(lane.id), if second_half(here, (x, y), [x0, y0, x1, y1]) { Place::After } else { Place::Before })
            }
            None => (Some(here.lane_list), Place::After),
        };
        // The tile dropped on a lane, or on the structure past its lanes, inserts a lane, as Insert, Swimlane does; the drop that makes a flowchart keeps its own name.
        let follow = s.apply_theme_to_new_shapes();
        let done = s.edit(undo_label::INSERT_SWIMLANE, |doc| {
            let done = swimlane::insert_lane(doc, page, target, place, LANE_LABEL, above).map_err(|e| e.into_engine(ID))?;
            settle_new(doc, page, &[done.id], follow).map_err(|e| e.into_engine(ID))?;
            Ok(done.id)
        })?;
        s.note_id(page, done);
        return Ok(dropped_json(s, page, done, spec.name));
    }
    // The Separator: across the phase it is dropped on, at the point; with the phases out of reach, the last.
    let phase = here.phases.iter().find(|p| within(&p.rect, x, y)).map(|p| p.id);
    let along = match here.dir {
        Dir::Down => x,
        Dir::Across => y,
    };
    let (target, split) = match phase {
        Some(id) => (Some(id), Some(along * k)),
        None => (here.phases.last().map(|p| p.id).or(Some(here.lane_list)), None),
    };
    let follow = s.apply_theme_to_new_shapes();
    let done = s.edit("Drop separator", |doc| {
        let done = swimlane::insert_phase(doc, page, target, Place::After, split, PHASE_LABEL, above).map_err(|e| e.into_engine(ID))?;
        let mut all = vec![done.id];
        if let Some(made) = &done.made {
            all.extend(made.phase_list);
            all.extend(&made.phases);
        }
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok((done.id, all))
    })?;
    s.note_id(page, done.1.iter().copied().max().unwrap_or(0));
    Ok(dropped_json(s, page, done.0, spec.name))
}

/// A Swimlane dropped on a page with no lanes: the frame, the list of lanes with one lane of the master's size, lying across the page or standing as the master says, and the list of phases
/// with one phase, the lane centred on the point. As a pool's, the size is the master's on paper where the page's scale is beyond the range of eight (`draw::drop_scale::built_in_fit`).
fn create_by_drop(s: &mut Session, spec: &MasterSpec, page: u32, (x, y): (f64, f64)) -> Result<Value> {
    const ID: &str = "shape.drop";
    let dir = if spec.id == xfunc::SWIMLANE_VERTICAL { Dir::Across } else { Dir::Down };
    let k = page_scale(s, page);
    let ((width, height), inch) = draw::drop_scale::built_in_fit(spec.width, spec.height, k);
    let (length, thickness) = match dir {
        Dir::Down => (width, height),
        Dir::Across => (height, width),
    };
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let made = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let request = Create {
            dir,
            lanes: 1,
            phases: 1,
            left: x * k - width / 2.0,
            top: y * k + height / 2.0,
            length,
            thickness,
            lane_label: LANE_LABEL,
            phase_label: PHASE_LABEL,
            lane_labels: &[],
            thicknesses: &[],
            margin: None,
            phase_band: None,
            above,
        };
        let made = swimlane::create_in_unit(doc, page, request, inch).map_err(|e| e.into_engine(ID))?;
        let mut all = vec![made.frame, made.lane_list];
        all.extend(made.phase_list);
        all.extend(made.lanes.iter().chain(&made.phases));
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok(made)
    })?;
    let highest = made.lanes.iter().chain(&made.phases).copied().chain([made.frame, made.lane_list]).chain(made.phase_list).max().unwrap_or(0);
    s.note_id(page, highest);
    let lane = made.lanes.first().copied().ok_or_else(|| failed(ID, "the structure has no lane"))?;
    Ok(dropped_json(s, page, lane, spec.name))
}

/// A drop of BPMN's Pool at the paper-inch point (`x`, `y`) of page `page`, the master being `width` by `height` drawing units, an inch of the master's measure being `inch` drawing units
/// (`shape.drop`, ours: puts a pool on the swimlane structure): **a structure is made**, a frame with the pool's name in a strip on its left and one lane, centred on the
/// point, whatever the page holds. → `{id, master: null, name, page, width, height}` with the frame's `ID`.
pub(in crate::cmd) fn drop_pool(s: &mut Session, page: u32, (x, y): (f64, f64), (width, height): (f64, f64), inch: f64) -> Result<Value> {
    const ID: &str = "shape.drop";
    // The master's size is in drawing units, as every master's is (a drop gives the shape that size): on a page drawn at 2 to 1 the pool is half the paper inches.
    let k = page_scale(s, page);
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let made = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let made = swimlane::create_pool(
            doc,
            page,
            PoolCreate {
                left: x * k - width / 2.0,
                top: y * k + height / 2.0,
                width,
                height,
                inch,
                name: "Pool",
                lane_label: POOL_LANE_LABEL,
                above,
            },
        )
        .map_err(|e| e.into_engine(ID))?;
        let mut all = vec![made.frame, made.lane_list];
        all.extend(&made.lanes);
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok(made)
    })?;
    let highest = made.lanes.iter().copied().chain([made.frame, made.lane_list]).max().unwrap_or(0);
    s.note_id(page, highest);
    Ok(json!({ "id": made.frame, "master": Value::Null, "name": "Pool", "page": page, "width": width / k, "height": height / k }))
}

/// A drop of BPMN's Lane at the paper-inch point (`x`, `y`): **put into the pool under the point**, as puts a Swimlane into a structure: before the lane it is dropped on when the
/// point is in its first half and after it when it is in its second, a new lane as thick as that one. **Anywhere else it is no part of a structure** (`None`: the caller drops the master, a
/// shape of the lane's outline), and so it is over a cross-functional flowchart that is no pool.
pub(in crate::cmd) fn drop_lane(s: &mut Session, page: u32, x: f64, y: f64) -> Result<Option<Value>> {
    const ID: &str = "shape.drop";
    let found = {
        let doc = s.document_or(ID)?;
        swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?
    };
    let Some(here) = found.iter().find(|st| st.pool && within(&st.rect, x, y)) else { return Ok(None) };
    let above = s.id_floor(page);
    let under = here.lanes.iter().find(|l| within(&l.rect, x, y));
    let (target, place) = match under {
        Some(lane) => {
            let [x0, y0, x1, y1] = lane.rect.unwrap_or([0.0; 4]);
            (Some(lane.id), if second_half(here, (x, y), [x0, y0, x1, y1]) { Place::After } else { Place::Before })
        }
        None => (Some(here.lane_list), Place::After),
    };
    let follow = s.apply_theme_to_new_shapes();
    let done = s.edit("Drop lane", |doc| {
        let done = swimlane::insert_lane(doc, page, target, place, POOL_LANE_LABEL, above).map_err(|e| e.into_engine(ID))?;
        settle_new(doc, page, &[done.id], follow).map_err(|e| e.into_engine(ID))?;
        Ok(done.id)
    })?;
    s.note_id(page, done);
    Ok(Some(dropped_json(s, page, done, "Lane")))
}

/// The answer of a drop that inserted or made the part `id`: its box's size as the drop of a master tells it.
fn dropped_json(s: &Session, page: u32, id: u32, name: &str) -> Value {
    let size = s
        .document()
        .and_then(|doc| swimlane::describe(doc, page).ok())
        .and_then(|found| found.iter().flat_map(|st| st.lanes.iter().chain(st.phases.iter())).find(|p| p.id == id).and_then(|p| p.rect))
        .map_or((0.0, 0.0), |[x0, y0, x1, y1]| (x1 - x0, y1 - y0));
    json!({ "id": id, "master": Value::Null, "name": name, "page": page, "width": size.0, "height": size.1 })
}
