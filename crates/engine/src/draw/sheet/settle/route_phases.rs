//! The phases of routing again the connectors an edit moved, within what one edit allows.

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::{CellAddr, CellWrite, Document, SheetRef};
use diacraft_route::Work;

use super::{commit_within, lanes_of, note_attempted, note_routed, reach_of, recalculate_routes, recalculate_within};
use crate::draw::Problem;
use crate::draw::connector_glue;
use crate::draw::connectors::{Planned, Routed, plan_route, plan_squared, write_planned};
use crate::draw::glue;
use crate::draw::jumps;
use crate::draw::label;
use crate::draw::obstacle_detour::ObstacleRouting;
use crate::draw::read::Reader;
use crate::draw::reroute::{EndIndex, Fate, RouteRequest, ToRoute, connectors_to_route};
use crate::draw::route_scene::with_scene;
use crate::draw::scan::Located;

/// The routing of the connectors of one edit, through the phases its steps run in.
pub(super) struct PhaseState<'a> {
    pub(super) doc: &'a mut Document,
    pub(super) before: &'a Document,
    pub(super) page: u32,
    pub(super) touched: &'a [u32],
    pub(super) extra: &'a [u32],
    pub(super) forced: &'a [u32],
    pub(super) steps: &'a mut u64,
    pub(super) limit: usize,
    pub(super) strict: bool,
    pub(super) anchors: Option<&'a HashMap<u32, label::Anchored>>,
    pub(super) follow: &'a [u32],
    pub(super) located: Located,
    pub(super) reach: BTreeSet<u32>,
    pub(super) inside: BTreeSet<u32>,
    pub(super) pending: Vec<ToRoute>,
    pub(super) left: Vec<u32>,
    pub(super) attempted: usize,
    pub(super) routed_ids: Vec<u32>,
    pub(super) routed_plans: Vec<Planned>,
    pub(super) label_cells: Vec<(SheetRef, CellAddr)>,
    pub(super) given_up: Vec<u32>,
}

/// What the rounds of glued followers carry from one round to the next.
struct Round<'a> {
    doc: &'a mut Document,
    before: &'a Document,
    page: u32,
    strict: bool,
    anchors: Option<&'a HashMap<u32, label::Anchored>>,
    steps: &'a mut u64,
    located: &'a mut Located,
    pending: Vec<ToRoute>,
    limit_left: usize,
    extra_points_left: usize,
    left: Vec<u32>,
    attempted: usize,
    routed_ids: Vec<u32>,
    routed_plans: Vec<Planned>,
    label_cells: Vec<(SheetRef, CellAddr)>,
    given_up: Vec<u32>,
}

/// The cells a round's label writes are of.
type LabelWrites = Vec<(SheetRef, CellWrite)>;

/// The shapes changed are found in one walk of the page, and the connectors linked to them and the shapes those are glued to in one more: not a search
/// each, which was a walk of the page each (a guide that carries a thousand shapes puts them all here).
pub(super) fn find_changed_shapes(state: &mut PhaseState<'_>) -> Result<(), Problem> {
    let page = state.page;
    let touched = state.touched;
    state.located.find(&*state.doc, page, touched.iter().copied())?;
    let (reach, inside) = reach_of(&*state.doc, &state.located, touched);
    state.reach = reach;
    state.inside = inside;
    Ok(())
}

/// The connectors are those with a row naming a shape in `reach` or with one of their own in it (what `glue::place_ends` and `connectors_to_route`
/// look at), and the shapes are what any row of those names: the far end of a connector too, which its placement reads.
pub(super) fn find_linked_shapes(state: &mut PhaseState<'_>) -> Result<(), Problem> {
    let page = state.page;
    let linked: Vec<u32> = state
        .doc
        .page(page)
        .map(|p| {
            let connectors: HashSet<u32> = p
                .connects
                .iter()
                .filter(|c| state.reach.contains(&c.to_sheet) || state.reach.contains(&c.from_sheet) || state.inside.contains(&c.from_sheet))
                .map(|c| c.from_sheet)
                .collect();
            p.connects.iter().filter(|c| connectors.contains(&c.from_sheet)).flat_map(|c| [c.from_sheet, c.to_sheet]).collect()
        })
        .unwrap_or_default();
    state.located.find(
        &*state.doc,
        page,
        linked.into_iter().chain(state.extra.iter().copied()).chain(state.forced.iter().copied()).chain(state.follow.iter().copied()),
    )?;
    Ok(())
}

/// An end calc cannot work out is put where the engine's rule says, and what reads it is worked out in its turn.
pub(super) fn place_ends_and_find_pending(state: &mut PhaseState<'_>) -> Result<(), Problem> {
    let page = state.page;
    let strict = state.strict;
    let steps = &mut *state.steps;
    if glue::place_ends_within(&mut *state.doc, page, &state.reach, &state.inside, &mut state.located, steps, strict)? {
        recalculate_within(&mut *state.doc, state.before, page, steps)?;
    }
    let mut pending = connectors_to_route(
        RouteRequest { doc: &*state.doc, before: state.before, page, reach: &state.reach, located: &mut state.located },
        state.touched,
        state.extra,
        state.forced,
    )?;
    pending.extend(crate::draw::reroute::to_follow(&*state.doc, page, state.follow, &state.located)?);
    state.pending = pending;
    Ok(())
}

/// **A connector glued to a connector**: the connectors that are glued to a point of a connector or a line the edit changed follow it, and are routed after it, in rounds,
/// as a draw.io page's chains are placed: each round routes the connectors whose targets are done, then places again the rows that the ends of the followers are glued to on the
/// routes just made, and brings those ends up to date **before any line jump is made** (a connector glued to a routed one still held its old end then, crossed its target, and left a
/// hop on it). A page where no end is glued to a point of a changed connector or line makes the one round it always made.
pub(super) fn route_glued_connectors(state: &mut PhaseState<'_>) -> Result<(), Problem> {
    let pending = std::mem::take(&mut state.pending);
    let interest: BTreeSet<u32> = state
        .reach
        .iter()
        .copied()
        .chain(state.extra.iter().copied())
        .chain(state.forced.iter().copied())
        .chain(pending.iter().map(|next| next.id))
        .collect();
    let page = state.page;
    let doc = &mut *state.doc;
    let located = &mut state.located;
    let mut glued = connector_glue::Follow::new(&*doc, page, &*located, &interest);
    let mut run = Round {
        doc,
        before: state.before,
        page,
        strict: state.strict,
        anchors: state.anchors,
        steps: &mut *state.steps,
        located,
        pending,
        limit_left: state.limit,
        extra_points_left: crate::draw::hand::MAX_EXTRA_POINTS,
        left: Vec::new(),
        attempted: 0,
        routed_ids: Vec::new(),
        routed_plans: Vec::new(),
        label_cells: Vec::new(),
        given_up: Vec::new(),
    };
    let mut rounds = 0usize;
    loop {
        rounds += 1;
        if !route_round(&mut run, &mut glued, rounds)? {
            break;
        }
    }
    let Round { left, attempted, routed_ids, routed_plans, label_cells, given_up, .. } = run;
    state.left = left;
    state.attempted = attempted;
    state.routed_ids = routed_ids;
    state.routed_plans = routed_plans;
    state.label_cells = label_cells;
    state.given_up = given_up;
    Ok(())
}

/// One round of the glued followers: the connectors whose targets are done are routed and written, then the rows glued to the routes just made are placed again.
fn route_round(run: &mut Round<'_>, glued: &mut Option<connector_glue::Follow>, rounds: usize) -> Result<bool, Problem> {
    let strict = run.strict;
    let (to_route, later) = match glued.as_ref() {
        Some(glued) if rounds < connector_glue::MAX_ROUNDS => glued.split(std::mem::take(&mut run.pending)),
        _ => (std::mem::take(&mut run.pending), Vec::new()),
    };
    // The limit is on the tries: a connector whose route comes back as none cost what one that is routed does, and so does the test of a fixed route for a crossing
    // (a test is not made outside the limit).
    let (tried, past) = to_route.split_at(to_route.len().min(run.limit_left));
    run.left.extend(past.iter().map(|next| next.id));
    run.limit_left = run.limit_left.saturating_sub(tried.len());
    run.attempted += tried.len();
    note_attempted(tried.len());
    // The glue of the ends of every connector tried is read in one pass over the page's `Connect` rows, and the shapes it names are found with the others (
    // a routing searched the page for the connector and for the shape at each end, and passed over the page's `Connect` rows for each end).
    let ids: HashSet<u32> = tried.iter().map(|next| next.id).collect();
    let mut index = EndIndex::new(&*run.doc, run.page, &ids, run.located)?;
    // A way past other shapes is looked for in an edit's routes, and in no import's (an import routes as `connector.reset` does, and keeps the places its file gives the labels).
    let available = super::OBSTACLE_STEPS.with(std::cell::Cell::get);
    let (mut plans, labels) = if tried.is_empty() || run.anchors.is_some() || available == 0 {
        plan_routes(run, &mut index, tried, None)?
    } else {
        let mut work = Work::new(available);
        let lanes = lanes_of(run.page);
        let result =
            with_scene(run.page, |scene| plan_routes(run, &mut index, tried, Some(ObstacleRouting::new(scene, &mut work, lanes.as_deref()))));
        super::OBSTACLE_STEPS.with(|left| left.set(work.left()));
        result?
    };
    run.given_up.extend(plans.iter().filter(|plan| plan.given_up).map(|plan| plan.id));
    let framed: Vec<(SheetRef, CellAddr)> = plans.iter().flat_map(Planned::frame_written).collect();
    write_planned(&mut *run.doc, run.page, &mut plans)?;
    let round_cells: Vec<(SheetRef, CellAddr)> = labels.iter().map(|(sheet, write)| (sheet.clone(), write.addr.clone())).chain(framed).collect();
    label::write(&mut *run.doc, labels)?;
    crate::drawiofile::room::observe(&*run.doc)?;
    run.routed_ids.extend(plans.iter().map(|plan| plan.id));
    let Some(follow_up) = glued.as_mut() else {
        run.label_cells.extend(round_cells);
        run.routed_plans.extend(plans);
        return Ok(false);
    };
    // What reads the routes just made (the path a row is placed on, a shape tied to it) is worked out before the rows are placed: a row placed on a route that still holds the old
    // legs would put the follower's end where the target was.
    match recalculate_routes(&mut *run.doc, run.page, &plans, Vec::new(), round_cells.clone(), &mut *run.steps) {
        Err(problem) if strict => return Err(problem),
        Ok(()) | Err(_) => {}
    }
    run.label_cells.extend(round_cells);
    run.routed_plans.extend(plans);
    // The rows the followers' ends are glued to are placed on the routes just made, and the ends are worked out from them, before the followers are looked for and routed.
    let tried_ids: Vec<u32> = tried.iter().map(|next| next.id).collect();
    follow_up.note_routed(&*run.doc, run.page, &tried_ids);
    let connector_glue::Placed { changed: rows, targets, moved } = follow_up.place(&mut *run.doc, run.before, run.page, &tried_ids, rounds == 1)?;
    if !rows.is_empty() {
        let changes = connector_glue::changes_of(rows);
        match commit_within(&mut *run.doc, run.page, &changes, &mut *run.steps) {
            Err(problem) if strict => return Err(problem),
            Ok(()) | Err(_) => {}
        }
    }
    run.pending = later;
    let next_round: BTreeSet<u32> = follow_up.next_round(&*run.doc, run.page, &targets, &moved);
    if !next_round.is_empty() {
        let reached: BTreeSet<u32> = targets.iter().chain(&next_round).copied().collect();
        let mut found = connectors_to_route(
            RouteRequest { doc: &*run.doc, before: run.before, page: run.page, reach: &reached, located: &mut *run.located },
            &[],
            &[],
            &[],
        )?;
        found.retain(|next| next_round.contains(&next.id) && !run.pending.iter().any(|held| held.id == next.id));
        run.pending.extend(found);
    }
    if run.pending.is_empty() || rounds >= connector_glue::MAX_ROUNDS || run.limit_left == 0 {
        run.left.extend(run.pending.iter().map(|next| next.id));
        return Ok(false);
    }
    Ok(true)
}

/// The routes and the label writes of the connectors tried in one round, read from the page as it is before any of them is written.
/// The tests of the fixed routes set to reroute as needed or on crossover, the routes and the labels are worked out on one reading of the page as it is before any
/// connector is routed again here (a route reads its connector, the page's cells and the shapes its ends are glued to, which no other route or label writes), and
/// then written.
fn plan_routes(
    round: &mut Round<'_>,
    index: &mut EndIndex,
    tried: &[ToRoute],
    mut detours: Option<ObstacleRouting<'_>>,
) -> Result<(Vec<Planned>, LabelWrites), Problem> {
    let Round { doc, before, page, anchors, located, extra_points_left, .. } = round;
    let doc: &Document = doc;
    let before: &Document = before;
    let page = *page;
    let anchors = *anchors;
    let located: &Located = located;
    let reader = Reader::new(doc);
    let mut plans = Vec::new();
    let mut labels = Vec::new();
    // The document as the command found it: a fixed route whose ends moved is followed from the route it had there.
    let old = Reader::new(before);
    for next in tried {
        let Some(at) = located.get(&next.id) else { continue };
        let (planned, bend_fraction) = match index.fate(&reader, located, &old, next, extra_points_left) {
            Fate::Stays => continue,
            Fate::Square(moved) if moved.same_rows => {
                // The native route's endpoint formulas already drew it in the new frame. Its pin and baseline still need that frame.
                let routed = Routed { points: moved.route.points, pose: reader.pose(&SheetRef::Shape(at.clone())), ours: true };
                labels.extend(label::writes_for(&reader, at, &routed, true, Some(&old)));
                labels.extend(crate::draw::hand::bend_write(&reader, at, moved.bend_fraction));
                continue;
            }
            Fate::Square(moved) => (plan_squared(&reader, next.id, at, moved.route.points, index), moved.bend_fraction),
            // A connector routed again because a leg crossed a shape it is glued to keeps the setting that asked for it.
            Fate::Route => (plan_route(&reader, page, next, at, index, located, detours.as_mut())?, None),
        };
        if let Some(plan) = planned {
            labels.extend(crate::draw::hand::bend_write(&reader, at, bend_fraction));
            match anchors.and_then(|held| held.get(&plan.id)) {
                Some(anchor) => labels.extend(label::anchored_writes(&reader, &plan.at, &plan.routed, anchor)),
                None => labels.extend(label::writes_placed(&reader, &plan.at, &plan.routed, plan.routed.ours, Some(&old), plan.label_at)),
            }
            plans.push(plan);
        }
    }
    Ok((plans, labels))
}

/// A connector routed in two rounds is listed once, at the place of its first.
pub(super) fn list_routed_once(state: &mut PhaseState<'_>) {
    let mut listed: HashSet<u32> = HashSet::new();
    state.routed_ids.retain(|id| listed.insert(*id));
    note_routed(state.routed_ids.len());
}

/// The jumps of the connectors routed and of those they cross.
pub(super) fn rewrite_jumps(state: &mut PhaseState<'_>) -> Result<(), Problem> {
    let page = state.page;
    let strict = state.strict;
    if !state.routed_ids.is_empty() || !state.label_cells.is_empty() {
        let hopped =
            if state.routed_ids.is_empty() { Vec::new() } else { jumps::rewrite(&mut *state.doc, state.before, page, &state.routed_ids, false)? };
        crate::drawiofile::room::observe(&*state.doc)?;
        // The routes are written after the recalculation of the edit, so what reads one (a shape tied to it by `POINTALONGPATH`, a text that shows its length) is worked out again now,
        // with what reads the label cells that were written and the routes the jumps wrote, in one commit within the steps the call has: the drawing holds what a full evaluation gives, and
        // the shape follows the route in the edit that moved it. Past the steps left it is no refusal of the edit (a refit of a group, which is strict, refuses): what was not
        // reached holds what it held, as it did before it was worked out here, and the steps taken are spent.
        let label_cells = std::mem::take(&mut state.label_cells);
        match recalculate_routes(&mut *state.doc, page, &state.routed_plans, hopped, label_cells, &mut *state.steps) {
            Err(problem) if strict => return Err(problem),
            Ok(()) | Err(_) => {}
        }
    }
    state.given_up.sort_unstable();
    state.given_up.dedup();
    Ok(())
}
