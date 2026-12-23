//! The moves a layout, a turn of a diagram and the commands of the Position menu make: which shapes go and how far, what goes along with them, and the containers they join and leave
//! (`docs/commands/containers.md`; `docs/commands/shapes.md`).

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeRef};

use super::scope::Scope;
use crate::draw::move_lock::MoveLock;
use crate::draw::route::P;
use crate::draw::settle::settle_forced;
use crate::draw::{MAX_COORD, Problem, callouts, container, shapes};

/// The shapes to move, each with where it is and how far it goes: only those that go. A place past `MAX_COORD` is refused in words.
pub(super) fn moves_of(scope: &Scope, places: &[(f64, f64)]) -> Result<Vec<(u32, ShapeRef, P)>, Problem> {
    let mut paths = Vec::new();
    for (node, place) in scope.nodes.iter().zip(places) {
        if place.0.abs() > MAX_COORD || place.1.abs() > MAX_COORD {
            return Err(Problem::failed(format!(
                "the layout would place shape {} more than {MAX_COORD} units from the page's origin: use a smaller space between shapes, or lay out part of the diagram",
                node.id
            )));
        }
        let d = (place.0 - node.centre.0, place.1 - node.centre.1);
        if d.0.abs() > 1.0e-9 || d.1.abs() > 1.0e-9 {
            paths.push((node.id, node.at.clone(), d));
        }
    }
    Ok(paths)
}

/// Moves the shapes `paths` (each with where it is and how far it goes) with what follows them, and settles the page: what the edit changed is worked out again and the connectors
/// glued to the shapes that moved, and those `forced`, are routed again. `force_settle` settles when nothing moved (cells were written). → the containers on a locked layer passed over.
pub(super) fn carry_out(
    doc: &mut Document,
    page: u32,
    before: &Document,
    paths: &[(u32, ShapeRef, P)],
    forced: &[u32],
    force_settle: bool,
) -> Result<Vec<u32>, Problem> {
    let touched = move_all(doc, page, paths, true)?;
    let passed = arrive(doc, page, paths)?;
    if !touched.is_empty() || !forced.is_empty() || force_settle {
        settle_forced(doc, before, page, &touched, &[], forced)?;
    }
    Ok(passed)
}

/// The shapes moved by name (not those that went along) join or leave containers, which are fitted, before the routes are settled. A member a
/// locked container holds cannot leave it, in the words of `shape.move`. → the containers on a locked layer passed over.
pub(super) fn arrive(doc: &mut Document, page: u32, paths: &[(u32, ShapeRef, P)]) -> Result<Vec<u32>, Problem> {
    let named: Vec<u32> = paths.iter().map(|(id, _, _)| *id).collect();
    Ok(container::arrive(doc, page, &named)?.locked)
}

/// Moves the shapes with what follows them (callouts, a container's members), writing the cells and nothing else. A layout carries a member of a container whole; with `held`, for a command of the
/// Position menu, the member goes only along the axes its own move locks leave free. → the `ID`s of every shape that moved.
pub(super) fn move_all(doc: &mut Document, page: u32, paths: &[(u32, ShapeRef, P)], held: bool) -> Result<Vec<u32>, Problem> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let mut all: Vec<(u32, ShapeRef, P)> = paths.to_vec();
    let mut locks: Vec<MoveLock> = Vec::new();
    if held {
        let follow = callouts::followers_held(doc, page, paths, &HashSet::new())?;
        // The shapes the command places have its own word on their locks.
        locks = vec![MoveLock::NONE; paths.len()];
        locks.extend(follow.locks);
        all.extend(follow.shapes);
    } else {
        all.extend(callouts::followers(doc, page, paths)?);
    }
    shapes::write_moves(doc, page, &all, &locks)?;
    let ids: HashSet<u32> = all.iter().map(|(id, _, _)| *id).collect();
    let mut ids: Vec<u32> = ids.into_iter().collect();
    ids.sort_unstable();
    Ok(ids)
}
