//! The finish of an import: what the engine does to a drawing the reader made before it becomes the session's, so that it is a drawing the engine
//! edits like one made in DiaCraft and every cell holds what the evaluator gives (`docs/commands/file.md`
//!
//! **Every page is worked out once**, within one budget of the evaluator's steps, an edit's ([`Budget::DEFAULT_STEPS`]), and a page past it keeps the
//! reader's values ([`Finished::values_left`]). **The right-angle connectors the reader lists** (`Report::to_route`) are routed as `connector.reset`
//! routes one, at most [`MAX_ROUTED_PER_EDIT`] in the order of the file, and the routing's own finish (`draw::settle`) works out the
//! cells that read the routes. **The turned labels** (`Report::label_turns`) are laid along the lines, and **a connector on a connector**
//! (`Report::on_connectors`) is taken after the one it is on, a link of a chain at a time up to `MOST_LINKS`, a page with such connectors
//! twice (for one not listed). A page whose routing the engine refuses is left as the reader made it.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_calc::{Budget, Scope, commit_in};
use diacraft_doc::Document;
use diacraft_mxfile::{Report, ToRoute};

use crate::calc_index::{InUse, KeptIndex};
use crate::draw::{self, LabelAnchor, MAX_ROUTED_PER_EDIT};

/// The most links of a chain of connectors on connectors that are taken one at a time: a connector further from one that ends on none is taken with those at this link.
const MOST_LINKS: u32 = 16;

/// What the finish did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Finished {
    /// The connectors that were routed.
    pub routed: u64,
    /// The connectors the reader listed that were not: past the most one open routes, on a page the engine would not route, or for which the router made no route. They keep the reader's.
    pub left_unrouted: u64,
    /// The pages whose values were not all worked out, because the budget of the evaluator's steps was spent: they hold the values the reader gave.
    pub values_left: u32,
    /// The steps of the evaluator the finish took, the recalculation of every page and the routing's.
    pub steps: u64,
}

/// The connectors of one page the finish takes, each with its link: how far it is from a connector that ends on none (0 for such a one).
#[derive(Default)]
struct PageWork<'r> {
    /// To be routed, as the reader listed them.
    routes: Vec<(u32, &'r ToRoute)>,
    /// On a connector and not listed: their legs are followed to their ends.
    follows: Vec<(u32, u32)>,
}

/// [`finish_within`] with an edit's budget of steps.
pub fn finish(doc: &mut Document, report: &Report) -> Finished {
    finish_within(doc, report, Budget::DEFAULT_STEPS)
}

/// Finishes the drawing `doc` the reader made, which `report` describes, within `steps` of the evaluator (see the module documentation). Never refuses: a page it cannot finish is left as
/// the reader made it, and the answer says so.
pub fn finish_within(doc: &mut Document, report: &Report, steps: u64) -> Finished {
    let mut left = steps;
    // A connector on a connector is followed from where the reader put it, so that drawing is kept while the finish changes this one.
    let read = (!report.on_connectors.is_empty()).then(|| doc.clone());
    let _read = read.as_ref().and_then(super::room::snapshot);
    let pages: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
    let mut values_left: u32 = 0;
    let mut spent = false;
    for id in &pages {
        if spent {
            values_left = values_left.saturating_add(1);
            continue;
        }
        let budget = Budget { steps: left, bytes: Budget::DEFAULT_BYTES };
        let done = commit_in(doc, &budget, crate::measure::eval_options(), Scope::Page(*id));
        left = left.saturating_sub(done.stats.steps);
        if super::room::observe(doc).is_err() {
            spent = true;
            break;
        }
        if done.budget_exhausted || done.memory_exhausted {
            spent = true;
            values_left = values_left.saturating_add(1);
        }
    }
    let routed = if spent { 0 } else { route(doc, read.as_ref(), report, &pages, &mut left) };
    if !spent {
        lay_labels(doc, report, &pages, &mut left);
    }
    let listed = u64::try_from(report.to_route.len()).unwrap_or(u64::MAX);
    Finished { routed, left_unrouted: listed.saturating_sub(routed), values_left, steps: steps.saturating_sub(left) }
}

/// What the finish takes of each page, by the page's position.
fn work(report: &Report) -> BTreeMap<u32, PageWork<'_>> {
    // The reader lists a connector after those it is on, so one pass finds each one's link.
    let mut links: HashMap<(u32, u32), u32> = HashMap::new();
    for on in &report.on_connectors {
        let furthest = on.targets.iter().flatten().map(|target| links.get(&(on.page, *target)).copied().unwrap_or(0)).max().unwrap_or(0);
        links.insert((on.page, on.id), furthest.saturating_add(1).min(MOST_LINKS));
    }
    let mut pages: BTreeMap<u32, PageWork<'_>> = BTreeMap::new();
    let listed: HashSet<(u32, u32)> = report.to_route.iter().map(|next| (next.page, next.id)).collect();
    for next in &report.to_route {
        pages.entry(next.page).or_default().routes.push((links.get(&(next.page, next.id)).copied().unwrap_or(0), next));
    }
    for on in report.on_connectors.iter().filter(|on| !listed.contains(&(on.page, on.id))) {
        pages.entry(on.page).or_default().follows.push((links.get(&(on.page, on.id)).copied().unwrap_or(0), on.id));
    }
    pages
}

/// Lays the turned labels of `report.label_turns` along their lines, a page at a time, taking the steps off `steps`. A page that cannot be laid keeps the turns
/// the reader gave its labels.
fn lay_labels(doc: &mut Document, report: &Report, pages: &[u32], steps: &mut u64) {
    let mut turns: BTreeMap<u32, Vec<draw::TurnedLabel>> = BTreeMap::new();
    for turn in &report.label_turns {
        let anchor = LabelAnchor { t: turn.anchor.t, d: turn.anchor.d, offset: turn.anchor.offset };
        let turned = draw::TurnedLabel { connector: turn.connector, label: turn.label, rotation: turn.rotation, anchor, tied: turn.tied };
        turns.entry(turn.page).or_default().push(turned);
    }
    // As the routing, so that the commits of many pages do not each walk the whole drawing for the cells that read across pages.
    let kept = KeptIndex::default();
    let _index = InUse::enter(&kept);
    for (position, turns) in turns {
        let Some(page) = usize::try_from(position).ok().and_then(|at| pages.get(at)) else { continue };
        draw::lay_along(doc, *page, &turns, steps).ok();
        if super::room::observe(doc).is_err() {
            return;
        }
    }
}

/// Routes the connectors of `report.to_route`, a page at a time and a link of a chain at a time, and follows the connectors on connectors that are not listed from where `read`, the drawing
/// the reader made, has them; at most [`MAX_ROUTED_PER_EDIT`] connectors in all, taking the steps of the routing off `steps`. → how many were routed.
pub(super) fn route(doc: &mut Document, read: Option<&Document>, report: &Report, pages: &[u32], steps: &mut u64) -> u64 {
    // Share the cross-page reader index across routing commits. Rebuilding it for each page would repeatedly scan the whole drawing.
    let kept = KeptIndex::default();
    let _index = InUse::enter(&kept);
    let mut tries = MAX_ROUTED_PER_EDIT;
    let mut routed: u64 = 0;
    for (position, work) in work(report) {
        let Some(page) = usize::try_from(position).ok().and_then(|at| pages.get(at)) else { continue };
        let anchors: HashMap<u32, LabelAnchor> = work
            .routes
            .iter()
            .filter_map(|(_, next)| next.label.as_ref().map(|a| (next.id, LabelAnchor { t: a.t, d: a.d, offset: a.offset })))
            .collect();
        let twice = !work.follows.is_empty() || work.routes.iter().any(|(link, _)| *link > 0);
        for again in [false, true] {
            if again && !twice {
                break;
            }
            for link in 0..=MOST_LINKS {
                // The connectors of a link, in the order of the file.
                let forced: Vec<u32> = work.routes.iter().filter(|(at, _)| *at == link).map(|(_, next)| next.id).take(tries).collect();
                tries = tries.saturating_sub(forced.len());
                // A page the engine will not route is as it was (`route_imported`): its connectors are counted as not routed.
                if !forced.is_empty()
                    && let Ok(done) = draw::route_imported(doc, *page, &forced, &anchors, steps)
                    && !again
                {
                    routed = routed.saturating_add(u64::try_from(done.routed).unwrap_or(u64::MAX));
                }
                let follow: Vec<u32> = work.follows.iter().filter(|(at, _)| *at == link).map(|(_, id)| *id).take(tries).collect();
                tries = tries.saturating_sub(follow.len());
                if !follow.is_empty()
                    && let Some(read) = read
                {
                    // A connector the engine will not follow keeps the legs the reader gave it.
                    draw::follow_imported(doc, read, *page, &follow, &anchors, steps).ok();
                }
                if super::room::observe(doc).is_err() {
                    return routed;
                }
            }
        }
    }
    routed
}
