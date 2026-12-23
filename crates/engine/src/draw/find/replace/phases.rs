//! The phases of a replacement: the plan, the writes, the tally and the recalculation.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};

use super::{Block, MAX_SKIPPED_LISTED, PlacePlan, Planning, Replaced, ShapePlan, Skipped, plan_place, rewritten};
use crate::draw::find::pattern::{Pattern, Refused, Work};
use crate::draw::find::source::{CellHow, How, Kind, Source, Why, Within, quoted, sources};
use crate::draw::find::walk::{Flow, Scope, Visit, walk};
use crate::draw::find::{Cursor, MAX_FIND_STEPS, MAX_REPLACEMENTS, Spot, check_scope, too_big};
use crate::draw::layers::Locks;
use crate::draw::settle::settle_cells_on_pages;
use crate::draw::text_edit::kept_over;
use crate::draw::worked::Worked;
use crate::draw::{Problem, Renames, shape_mut};

/// What the planning walk found and what the later phases need of it.
pub(super) struct Run {
    plans: Vec<ShapePlan>,
    pub(super) result: Replaced,
    renames: Option<Renames>,
    was: Document,
    guarded: Vec<(usize, usize)>,
    touched: Vec<(SheetRef, CellAddr)>,
    pages: Vec<u32>,
    by_page: Vec<(u32, Vec<(SheetRef, CellAddr)>)>,
}

/// What planning a replacement leaves: the answer when nothing is written, or the state for the writes.
pub(super) enum Planned {
    Done(Replaced),
    Replace(Box<Run>),
}

/// The state of the planning walk.
struct PlanState<'a> {
    doc: &'a Document,
    pattern: &'a Pattern,
    with: &'a str,
    within: Within,
    at: Option<(&'a Spot, usize, usize)>,
    locks: Locks,
    locked: usize,
    renames: Renames,
    planned: usize,
    refusal: Option<Problem>,
    skipped_total: usize,
    skipped: Vec<Skipped>,
    planning: Planning,
    plans: Vec<ShapePlan>,
    places: Vec<PlacePlan>,
}

/// The matches on locked layers are left, and counted: each shape by its own list, a member of a group by its own.
pub(super) fn plan(
    doc: &Document,
    scope: &Scope,
    pattern: &Pattern,
    with: &str,
    within: Within,
    at: Option<(&Spot, usize, usize)>,
    remaining: u64,
) -> Result<Planned, Problem> {
    check_scope(doc, scope)?;
    crate::draw::text_edit::check_text(with)?;
    let mut work = Work::new(MAX_FIND_STEPS);
    let mut state = PlanState {
        doc,
        pattern,
        with,
        within,
        at,
        locks: Locks::default(),
        locked: 0,
        renames: Renames::default(),
        planned: 0,
        refusal: None,
        skipped_total: 0,
        skipped: Vec::new(),
        planning: Planning { remaining, given: BTreeMap::new() },
        plans: Vec::new(),
        places: Vec::new(),
    };
    {
        let shared: &Document = doc;
        let worked = Worked::new(shared);
        walk(shared, scope, &mut work, &mut |visit, work| visit_shape(&mut state, &worked, visit, work)).map_err(|Refused| too_big())?;
    }
    if let Some(problem) = state.refusal.take() {
        return Err(problem);
    }
    if let Some((spot, start, end)) = at
        && state.plans.is_empty()
    {
        return Err(match state.skipped.first() {
            Some(left) => Problem::failed(format!("that match is not replaced: {}", left.why.words())),
            None => Problem::failed(format!(
                "the text at {start} to {end} is no longer a match: it changed, or the place ({}) is not there",
                spot.kind.word()
            )),
        });
    }
    let steps = work.used();
    let result = Replaced {
        skipped: state.skipped,
        skipped_total: state.skipped_total,
        locked: state.locked,
        steps,
        unread: work.unread(),
        ..Replaced::default()
    };
    if state.plans.is_empty() {
        return Ok(Planned::Done(result));
    }
    Ok(Planned::Replace(Box::new(Run {
        plans: state.plans,
        result,
        renames: Some(state.renames),
        was: doc.clone(),
        guarded: Vec::new(),
        touched: Vec::new(),
        pages: Vec::new(),
        by_page: Vec::new(),
    })))
}

/// Plans the replacements of one shape of the walk.
fn visit_shape<'a>(state: &mut PlanState<'_>, worked: &Worked<'a>, visit: &Visit<'a, '_>, work: &mut Work) -> Result<Flow, Refused> {
    if let Some((spot, _, _)) = state.at
        && (visit.page != spot.page || visit.shape.id != spot.id)
    {
        return Ok(Flow::Next);
    }
    let shape_ref = ShapeRef { owner: Owner::Page(visit.page), path: visit.path.to_vec() };
    let sheet = || SheetRef::Shape(shape_ref.clone());
    let on_locked = match state.locks.of(worked, visit.page, visit.shape, sheet) {
        Ok(layer) => layer.is_some(),
        Err(problem) => {
            state.refusal = Some(problem);
            return Ok(Flow::Stop);
        }
    };
    let list = sources(worked, visit, state.within, work)?;
    state.places = Vec::new();
    for src in list {
        if plan_source(state, worked, visit, &shape_ref, &src, on_locked, work)? == Flow::Stop {
            return Ok(Flow::Stop);
        }
    }
    if !state.places.is_empty() {
        let mut places = std::mem::take(&mut state.places);
        places.shrink_to_fit();
        state.plans.push(ShapePlan { page: visit.page, path: visit.path.to_vec(), id: visit.shape.id, places });
    }
    Ok(if state.at.is_some() { Flow::Stop } else { Flow::Next })
}

/// The matches of one source of a shape, or `None` when there are too many and the walk stops.
fn find_matches(state: &mut PlanState<'_>, src: &Source<'_>, work: &mut Work) -> Result<Option<Vec<(usize, usize)>>, Refused> {
    let mut matches: Vec<(usize, usize)> = Vec::new();
    let mut too_many = false;
    let planned = state.planned;
    state.pattern.find_in(&src.text, 0, work, |s, e| {
        if planned.saturating_add(matches.len()) >= MAX_REPLACEMENTS {
            too_many = true;
            return false;
        }
        matches.push((s, e));
        true
    })?;
    if too_many {
        state.refusal = Some(Problem::failed(format!(
            "more than {MAX_REPLACEMENTS} matches: replace in the selection or one page, or look for something longer"
        )));
        return Ok(None);
    }
    if let Some((_, start, end)) = state.at {
        matches.retain(|&(s, e)| s == start && e == end);
    }
    Ok(Some(matches))
}

/// Plans the matches of one source of a shape, leaving or replacing them.
fn plan_source<'a>(
    state: &mut PlanState<'_>,
    worked: &Worked<'a>,
    visit: &Visit<'a, '_>,
    shape_ref: &ShapeRef,
    src: &Source<'a>,
    on_locked: bool,
    work: &mut Work,
) -> Result<Flow, Refused> {
    if let Some((spot, _, _)) = state.at
        && (src.kind != spot.kind || src.row != spot.row)
    {
        return Ok(Flow::Next);
    }
    let Some(matches) = find_matches(state, src, work)? else {
        return Ok(Flow::Stop);
    };
    if matches.is_empty() {
        return Ok(Flow::Next);
    }
    // A shape on a locked layer is not edited: every match of it is left, with nothing planned or charged for it.
    let planned_place = if on_locked {
        Ok((Vec::new(), matches.into_iter().map(|(s, e)| (s, e, Why::Locked)).collect(), None))
    } else {
        plan_place(state.doc, shape_ref, visit.shape.id, src, matches, state.with, &mut state.planning)
    };
    let (apply, left, new_text) = match planned_place {
        Ok(planned_place) => planned_place,
        Err(problem) => {
            state.refusal = Some(problem);
            return Ok(Flow::Stop);
        }
    };
    if on_locked {
        state.locked = state.locked.saturating_add(left.len());
    }
    // Every match counts towards the cap, those that are left as well as those that are replaced.
    state.planned = state.planned.saturating_add(apply.len()).saturating_add(left.len());
    let spot = Spot { page: visit.page, id: visit.shape.id, kind: src.kind, row: src.row.clone() };
    for (start, end, why) in left {
        state.skipped_total = state.skipped_total.saturating_add(1);
        if state.skipped.len() < MAX_SKIPPED_LISTED {
            state.skipped.push(Skipped { spot: spot.clone(), start, end, why });
        }
    }
    if !apply.is_empty() {
        let (how, block) = match &src.how {
            How::Text { .. } => (How::Text { fields: Vec::new() }, Some(rewritten(worked, visit, src, &apply, state.with, work)?)),
            other => (other.clone(), None),
        };
        let renaming = matches!(&how, How::Name).then(|| {
            let name = new_text.as_deref().ok_or_else(|| Problem::failed("a shape name is planned with no new name"));
            name.and_then(|name| state.renames.plan(state.doc, visit.page, shape_ref, name))
        });
        let renaming = match renaming.transpose() {
            Ok(renaming) => renaming.map(Box::new),
            Err(problem) => {
                state.refusal = Some(problem);
                return Ok(Flow::Stop);
            }
        };
        state.places.push(PlacePlan { kind: src.kind, row: src.row.clone(), how, apply, new_text, block, renaming });
    }
    Ok(Flow::Next)
}

/// The writes. Names and texts are written to the shapes; cells go through the document's batch of writes, which judges a guard.
pub(super) fn write(doc: &mut Document, run: &mut Run) -> Result<(), Problem> {
    let mut renames = run.renames.take().unwrap_or_default();
    let mut cell_writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    let mut touched: Vec<(SheetRef, CellAddr)> = Vec::new();
    let mut cell_places: Vec<(usize, usize)> = Vec::new();
    for (shape_ix, plan) in run.plans.iter_mut().enumerate() {
        let sheet_ref = ShapeRef { owner: Owner::Page(plan.page), path: plan.path.clone() };
        for (place_ix, place) in plan.places.iter_mut().enumerate() {
            let renaming = place.renaming.take();
            match (&place.how, &place.new_text) {
                (How::Name, Some(new)) => {
                    let shape = shape_mut(doc, plan.page, &plan.path).ok_or_else(|| Problem::failed("a shape went away"))?;
                    let old = shape.name.as_deref().filter(|n| !n.is_empty()).map(str::to_owned);
                    let new_name: Arc<str> = Arc::from(new.as_str());
                    match old {
                        Some(old) => {
                            if shape.name_u.as_deref() == Some(old.as_str()) {
                                shape.name_u = Some(Arc::clone(&new_name));
                            }
                            shape.name = Some(new_name);
                        }
                        None => shape.name_u = Some(new_name),
                    }
                    if let Some(renaming) = renaming {
                        renames.apply(doc, *renaming)?;
                    }
                }
                (How::Text { .. }, _) => {
                    let Some(Block { parts, ext, over_master }) = place.block.take() else { continue };
                    let shape = shape_mut(doc, plan.page, &plan.path).ok_or_else(|| Problem::failed("a shape went away"))?;
                    // A text replaced to nothing stays an empty `Text` of its own over a master's text.
                    shape.text = kept_over(parts, ext, || over_master);
                    touched.push((SheetRef::Shape(sheet_ref.clone()), CellAddr::direct("TheText")));
                }
                (How::Cell { key, how }, Some(new)) => {
                    let section = if place.kind == Kind::Data { "Property" } else { "User" };
                    let addr = CellAddr::in_row(section, None, key.clone(), "Value");
                    let edit = match how {
                        CellHow::Literal => {
                            CellEdit::Formula { formula: Arc::new(diacraft_formula::parse(&quoted(new))), value: Some(Value::from_text(new)) }
                        }
                        _ => CellEdit::Value(Value::from_text(new)),
                    };
                    cell_writes.push((SheetRef::Shape(sheet_ref.clone()), CellWrite { addr: addr.clone(), edit, origin: WriteOrigin::Drawing }));
                    touched.push((SheetRef::Shape(sheet_ref.clone()), addr));
                    cell_places.push((shape_ix, place_ix));
                }
                _ => {}
            }
        }
    }
    renames.finish(doc, &run.was)?;
    let outcomes = doc.write_batch(cell_writes).map_err(Problem::from)?;
    let mut guarded: Vec<(usize, usize)> = Vec::new();
    for (outcome, at_place) in outcomes.iter().zip(&cell_places) {
        if *outcome != WriteOutcome::Written {
            guarded.push(*at_place);
        }
    }
    run.touched = touched;
    run.guarded = guarded;
    Ok(())
}

/// The tally. A cell that a guard kept is a match left.
pub(super) fn tally(run: &mut Run) {
    let Run { plans, result, guarded, touched, pages, by_page, .. } = run;
    let mut shapes = 0_usize;
    for (shape_ix, plan) in plans.iter().enumerate() {
        let mut shape_changed = false;
        for (place_ix, place) in plan.places.iter().enumerate() {
            if guarded.contains(&(shape_ix, place_ix)) {
                for &(start, end) in &place.apply {
                    result.skipped_total = result.skipped_total.saturating_add(1);
                    if result.skipped.len() < MAX_SKIPPED_LISTED {
                        let spot = Spot { page: plan.page, id: plan.id, kind: place.kind, row: place.row.clone() };
                        result.skipped.push(Skipped { spot, start, end, why: Why::NotAllowed });
                    }
                }
                continue;
            }
            result.replaced = result.replaced.saturating_add(place.apply.len());
            shape_changed = true;
        }
        if shape_changed {
            shapes += 1;
            if !pages.contains(&plan.page) {
                pages.push(plan.page);
            }
        }
    }
    result.shapes = shapes;
    by_page.extend(pages.iter().map(|page| {
        let cells = touched.iter().filter(|(sheet, _)| matches!(sheet, SheetRef::Shape(at) if at.owner == Owner::Page(*page))).cloned().collect();
        (*page, cells)
    }));
}

/// The connectors glued to the shapes the recalculation moved are routed again within one budget for all the pages.
pub(super) fn settle(doc: &mut Document, run: &mut Run, at: Option<(&Spot, usize, usize)>, with: &str) -> Result<(), Problem> {
    let Run { result, was, plans, pages, by_page, .. } = run;
    let by_page = std::mem::take(by_page);
    settle_cells_on_pages(doc, was, by_page)?;
    result.pages = std::mem::take(pages);
    if let (Some((spot, start, _)), Some(plan)) = (at, plans.first())
        && result.replaced > 0
    {
        result.next = Some(Cursor { spot: Spot { page: plan.page, ..spot.clone() }, offset: start.saturating_add(with.chars().count()) });
    }
    Ok(())
}
