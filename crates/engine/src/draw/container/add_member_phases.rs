//! The phases of adding shapes to a container: a classifier list, the lists put in and left, the graph write and the fit.

use diacraft_doc::Document;

use super::fit::{Fitted, refit};
use super::membership::{Graph, underlying};
use super::page::{Page, Unique};
use super::{
    Joined, Problem, frozen_words, items, lists, lock_holds, lock_shuts_out, locked_words, membership, none_under, not_a_container, not_admitted,
    not_here, takes_by_call,
};

/// The graph, the items moved, the containers passed over and the lists left.
type PlacedMembers = (Graph, Vec<u32>, Vec<u32>, Vec<u32>);

/// A classifier list takes the shapes at its end and is laid out; `None` when the container is not one.
pub(super) fn classifier_member(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    container: Option<u32>,
) -> Result<Option<(Vec<Joined>, Fitted)>, Problem> {
    // A classifier list takes the shapes at its end and is laid out.
    if let Some(c) = container
        && {
            let p = Page::read(doc, page)?;
            p.has(c) && items::is_classifier(&p, c)?
        }
    {
        let fresh = items::insert_items(doc, page, c, ids, None)?;
        return Ok(Some((fresh.into_iter().map(|shape| Joined { shape, container: c }).collect(), Fitted::default())));
    }
    Ok(None)
}

/// Puts the shapes in the named lists or containers, and gives the graph, the items moved, the containers passed over and the lists left.
pub(super) fn place_members(
    doc: &Document,
    page: u32,
    ids: &[u32],
    container: Option<u32>,
    joined: &mut Vec<Joined>,
    listed: &mut Vec<u32>,
) -> Result<PlacedMembers, Problem> {
    // The lists a shape was taken out of, to be laid out again.
    let mut left: Vec<u32> = Vec::new();
    let (graph, passed, moved) = {
        let p = Page::read(doc, page)?;
        let mut graph = Graph::new();
        // Whether the shapes go into a list the call names, which takes them in order and is not fitted.
        let mut into_list = false;
        if let Some(c) = container {
            if !p.has(c) {
                return Err(not_here(c));
            }
            if !p.takes_members(c)? {
                if !takes_by_call(&p, c)? {
                    return Err(not_a_container(c));
                }
                into_list = true;
            }
        }
        for id in ids {
            if !p.has(*id) {
                return Err(not_here(*id));
            }
            let target = match container {
                Some(c) => c,
                None => match underlying(&p, &mut graph, *id, None)? {
                    Some(c) => c,
                    // The one under it may be on a locked layer, which takes no member: the refusal says so.
                    None => return Err(none_under(&p, *id)?),
                },
            };
            // What the shape holds as the command has the ties now, the shapes it took a moment ago included.
            if graph.would_loop(&p, target, *id)? {
                return Err(membership::holds_words(*id, target));
            }
            if !p.admits(target, *id)? {
                return Err(not_admitted(&p, target, *id)?);
            }
            // A list of no lanes or phases takes the shape at its end: nothing lays it out, and its members move with it.
            if into_list {
                if p.candidate(target)?.locked {
                    return Err(Problem::failed(format!("list {target} is locked, so it takes no new member: unlock it first")));
                }
                if graph.ties(&p, *id)?.contains(crate::draw::ties::IN_LIST, target) {
                    continue;
                }
                // A shape is in one list: the one it was in loses it, so it is not changed under its lock or on a locked layer.
                for old in graph.ties(&p, *id)?.ids(crate::draw::ties::IN_LIST) {
                    if old == target || !p.has(old) {
                        continue;
                    }
                    if p.candidate(old)?.locked {
                        return Err(locked_words(*id, old, "moved to another list"));
                    }
                    if let Some(layer) = p.locked_layer(old)? {
                        return Err(frozen_words(*id, old, &layer, "moved to another list"));
                    }
                    left.push(old);
                }
                graph.list_put(&p, target, *id, None)?;
                joined.push(Joined { shape: *id, container: target });
                listed.push(target);
                continue;
            }
            if lock_shuts_out(&p, target, *id)? {
                return Err(Problem::failed(format!("container {target} is locked, so it takes no new member: unlock it first")));
            }
            let now = graph.containers_of(&p, *id)?;
            if now == [target] {
                continue;
            }
            for c in &now {
                if lock_holds(&p, *c, *id)? {
                    return Err(locked_words(*id, *c, "moved to another container"));
                }
                if let Some(layer) = p.locked_layer(*c)? {
                    return Err(frozen_words(*id, *c, &layer, "moved to another container"));
                }
                graph.leave(&p, *c, *id)?;
            }
            graph.join(&p, target, *id, None)?;
            joined.push(Joined { shape: *id, container: target });
        }
        // The items of a classifier that went into a container, or out of one, go with it.
        let moved: Vec<u32> = joined.iter().filter(|j| !listed.contains(&j.container)).map(|j| j.shape).collect();
        // A container on a locked layer the shapes were over, passed over for the one under it, is noted.
        (graph, p.passed_over(), moved)
    };
    Ok((graph, moved, passed, left))
}

/// Closes the lists a shape left and fits the containers that took shapes.
pub(super) fn finish_member(
    doc: &mut Document,
    page: u32,
    joined: Vec<Joined>,
    listed: &[u32],
    left: Vec<u32>,
    passed: Vec<u32>,
) -> Result<(Vec<Joined>, Fitted), Problem> {
    // The lists a shape left close up.
    for old in &left {
        items::lay_out_classifier(doc, page, *old)?;
    }
    lists::after_delete(doc, page, &left)?;
    let mut to_fit = Unique::new();
    for j in joined.iter().filter(|j| !listed.contains(&j.container)) {
        to_fit.push(j.container);
    }
    let to_fit = to_fit.into_vec();
    let fitted = if to_fit.is_empty() { Fitted::default() } else { refit(doc, page, &to_fit, false)? };
    Ok((joined, fitted.passed(passed)))
}
