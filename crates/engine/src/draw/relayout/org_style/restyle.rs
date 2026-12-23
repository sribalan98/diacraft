//! The two phases of applying an org chart style family: what each position and connector plans, and the fitting of the words once the cards are written.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Owner, Resolver, ShapeRef};

use super::super::org::{Chart, Position};
use super::super::org_group::{self, Form, Parts};
use super::super::org_locks;
use super::half::Half;
use super::held::Held;
use super::{Change, Fitted, Plan, apply_plan, capped_words, fit_words, member_budget, plan_card, plan_connector, plan_members, style_of};
use crate::draw::settle::settle;
use crate::draw::{Problem, units_per_inch, write_cells};
use crate::stencil::orgchart::families::Family;

/// What the planning phase of a change made, for its second phase.
pub(super) struct Planned {
    before: Document,
    k: f64,
    out: Change,
    cards: Vec<Fitted>,
    touched: Vec<u32>,
}

/// The groups of the positions and the member of each, when a locked member refuses the change.
struct Groups {
    members: Vec<(u32, Parts)>,
    of_member: HashMap<u32, u32>,
}

/// The members of the group positions and their groups, with a locked member refusing the change.
fn members_by_group(doc: &Document, page: u32, positions: &[Position], connectors: &[u32]) -> Result<Groups, Problem> {
    let mut groups: Vec<(u32, Parts)> = Vec::new();
    for position in positions {
        if org_group::form(doc, &position.at) == Form::Group {
            groups.push((position.id, org_group::parts(doc, &position.at)));
        }
    }
    let of_member: HashMap<u32, u32> = groups.iter().flat_map(|(group, parts)| parts.members.iter().map(move |m| (m.id, *group))).collect();
    let named: Vec<u32> = positions.iter().map(|p| p.id).chain(connectors.iter().copied()).chain(of_member.keys().copied()).collect();
    org_locks::refuse_locked(doc, page, &named, &of_member)?;
    Ok(Groups { members: groups, of_member })
}

/// The members of the group positions: a member on a locked layer refuses the change as its position does.
pub(super) fn plan(
    doc: &mut Document,
    page: u32,
    positions: &[Position],
    connectors: &[u32],
    family: Option<&Family>,
    into_odg: bool,
    chart: &Chart,
) -> Result<Planned, Problem> {
    let Groups { members: groups, of_member } = members_by_group(doc, page, positions, connectors)?;
    let before = doc.clone();
    let k = units_per_inch(&before, page);
    let res = Resolver::new(&before);
    let places: HashMap<u32, u32> = before
        .page(page)
        .map(|p| p.shapes.iter().enumerate().map(|(i, s)| (s.id, u32::try_from(i).unwrap_or(u32::MAX))).collect())
        .unwrap_or_default();
    let at_of = |id: u32| places.get(&id).map(|i| ShapeRef { owner: Owner::Page(page), path: vec![*i] });
    let mut out =
        Change { positions: positions.len(), connectors: chart.links.iter().map(|l| l.connector).collect::<HashSet<_>>().len(), ..Change::default() };
    let mut plans: Vec<(ShapeRef, u32, Plan)> = Vec::new();
    let mut cards: Vec<Fitted> = Vec::new();
    let mut member_cells = 0_usize;
    for position in positions {
        let Some(shape) = before.shape(&position.at) else { continue };
        let parts = groups.iter().find(|(id, _)| *id == position.id).map(|(_, parts)| parts);
        if let Some(parts) = parts.filter(|p| p.is_capped())
            && (family.is_some() || style_of(&before, &position.at).is_some())
        {
            return Err(Problem::bad(capped_words(position.id, parts)));
        }
        let homes = org_group::text_homes(&before, &position.at);
        let (words, half) = (homes.on(&position.at), Half::of_homes(&homes, &position.at));
        let held = Held::of(&before, &position.at);
        let (mut plan, sizes) = plan_card(&before, &res, &position.at, shape, family, k, (true, into_odg), (held, half, words))?;
        out.made_tall += usize::from(plan.tall);
        out.pictures_not_shown += usize::from(plan.picture_not_shown);
        // The position's own words, and its members' (Compact's, Belt's name), are fitted as one card to one size ((4)), each measured whether or not it has a run to size.
        let mut card = (family.is_some() && words).then(|| Fitted {
            id: position.id,
            parts: vec![(position.at.clone(), std::mem::take(&mut plan.words))],
            own_sizes: plan.own_sizes,
            chars: plan.chars,
        });
        plans.push((position.at.clone(), position.id, plan));
        if let Some(parts) = parts {
            let members = plan_members(&before, &res, (position.id, &position.at), parts, family.zip(sizes), true)?;
            let position_cells = members.cells_written();
            member_cells = member_cells.saturating_add(position_cells);
            member_budget(position.id, position_cells, member_cells)?;
            card = match (card, members.fitted) {
                (Some(mut own), Some(theirs)) => {
                    own.parts.extend(theirs.parts);
                    own.own_sizes = own.own_sizes || theirs.own_sizes;
                    own.chars = own.chars.saturating_add(theirs.chars);
                    Some(own)
                }
                (own, theirs) => own.or(theirs),
            };
            plans.extend(members.plans);
        }
        // A card with no run to size is not measured.
        cards.extend(card.filter(|card| card.parts.iter().any(|(_, rows)| !rows.is_empty())));
    }
    for &id in connectors {
        let Some(at) = at_of(id) else { continue };
        let Some(shape) = before.shape(&at) else { continue };
        let plan = plan_connector(&res, &at, shape, family)?;
        plans.push((at, id, plan));
    }
    let mut touched = Vec::new();
    let mut writes = Vec::new();
    for (at, id, plan) in plans {
        if plan.is_empty() {
            continue;
        }
        // A member's change is its position's: the connectors glued to the position are the ones that follow it.
        let id = of_member.get(&id).copied().unwrap_or(id);
        if !touched.contains(&id) {
            touched.push(id);
        }
        apply_plan(doc, page, &at, plan, &mut writes)?;
    }
    if !touched.is_empty() {
        write_cells(doc, writes)?;
    }
    Ok(Planned { before, k, out, cards, touched })
}

/// The words are fitted to the cards as the family has left them.
pub(super) fn finish(doc: &mut Document, page: u32, planned: Planned) -> Result<Change, Problem> {
    let Planned { before, k, mut out, cards, mut touched } = planned;
    for id in fit_words(doc, &cards, k)? {
        if !touched.contains(&id) {
            touched.push(id);
        }
    }
    if !touched.is_empty() {
        out.changed = *doc != before;
        if out.changed {
            settle(doc, &before, page, &touched, &[])?;
        }
    }
    Ok(out)
}
