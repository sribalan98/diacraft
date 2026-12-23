//! The phases of the page walk: the glue, the pointer compare, the reads and the end of the pass.

use std::collections::HashSet;

use diacraft_doc::{Document, Owner, Page, ShapeRef};
use diacraft_route::{Step, Work};
use diacraft_sort::SharedSort as _;

use super::super::{Changed, ChangedObstacle, Inputs, Mark, Scene};
use super::{Pass, Stop, read_glue};

/// Reads the glue of the page's connectors from its `Connect` rows, and says what glue changed.
pub(super) fn read_glue_rows(scene: &mut Scene, page: &Page, pass: &mut Pass<'_>, work: &mut Work) -> Result<Option<HashSet<u32>>, Stop> {
    let connects_same = scene.connects.same(page.connects.shared_list());
    let mut old_to = None;
    if pass.fresh || !connects_same {
        let cap = scene.caps.connect_rows;
        let (glue, cut) = read_glue(page, cap, work, &mut scene.reads)?;
        old_to = Some(std::mem::replace(&mut scene.glue, glue).to);
        scene.connects_cut = cut;
    }
    Ok(old_to)
}

/// Compares each top-level pointer with the allocation the scene read: what differs, and how many were seen.
pub(super) fn find_differing(scene: &mut Scene, page: &Page, pass: &mut Pass<'_>, work: &mut Work) -> Result<(usize, Vec<usize>, usize), Stop> {
    let limit = scene.caps.shapes.saturating_add(scene.caps.lines);
    let mut differs: Vec<usize> = Vec::new();
    let (mut seen, mut collision) = (0usize, false);
    let epoch = scene.epoch;
    for (i, shape) in page.shapes.iter().take(limit).enumerate() {
        scene.reads.walked += 1;
        if !work.charge_for(Step::Visit, 1) {
            return Err(Stop::Work);
        }
        match scene.tops.get_mut(&shape.id) {
            Some(top) if top.epoch == epoch => collision = true,
            Some(top) => {
                top.epoch = epoch;
                seen += 1;
                if !top.mark.same(Some(shape)) {
                    differs.push(i);
                }
            }
            None => differs.push(i),
        }
    }
    if collision && !pass.fresh {
        return Err(Stop::Collision);
    }
    Ok((limit, differs, seen))
}

/// Takes what is gone, and what differs, out of the scene.
pub(super) fn remove_gone_and_differing(scene: &mut Scene, page: &Page, pass: &mut Pass<'_>, seen: usize, differs: &[usize]) {
    let epoch = scene.epoch;
    if seen < scene.tops.len() {
        let gone: Vec<u32> = scene.tops.iter().filter(|(_, top)| top.epoch != epoch).map(|(id, _)| *id).collect();
        for id in gone {
            scene.drop_top(id, pass);
        }
    }
    for i in differs {
        if let Some(shape) = page.shapes.get(*i) {
            scene.drop_top(shape.id, pass);
        }
    }
}

/// Visits the top-level shapes in page order: each kept as it is, if it is valid, or read.
pub(super) fn read_in_page_order(
    scene: &mut Scene,
    page: &Page,
    pass: &mut Pass<'_>,
    work: &mut Work,
    limit: usize,
    differs: &[usize],
) -> Result<(), Stop> {
    let mut next_diff = 0usize;
    for (i, shape) in page.shapes.iter().take(limit).enumerate() {
        let differs_here = differs.get(next_diff) == Some(&i);
        if differs_here {
            next_diff += 1;
        }
        if !differs_here && scene.keep_top(shape, pass) {
            continue;
        }
        // The place of the shape is made for a shape that is read: the others cost no allocation.
        let at = ShapeRef { owner: Owner::Page(scene.page), path: vec![u32::try_from(i).map_err(|_| Stop::Work)?] };
        scene.read_top(shape, &at, pass, work)?;
    }
    Ok(())
}

/// Puts right what a glue changed: whether a candidate is an obstacle, and its box.
pub(super) fn reevaluate_changed_glue(scene: &mut Scene, pass: &mut Pass<'_>, old_to: Option<HashSet<u32>>) {
    if let Some(old) = old_to {
        let flips: Vec<u32> = old.symmetric_difference(&scene.glue.to).copied().collect();
        for id in flips {
            scene.reevaluate(id, pass);
        }
    }
}

/// Reports what was taken out and not found again, sorts the reports and settles the scene's marks for the pass.
pub(super) fn finish_walk(scene: &mut Scene, doc: &Document, page: &Page, pass: &mut Pass<'_>, limit: usize) -> Changed {
    for (id, old) in &pass.removed {
        if let (false, Some(base)) = (scene.cands.contains_key(id), old.base) {
            pass.reports.push(ChangedObstacle { id: *id, old: Some(base), new: None });
        }
    }
    if pass.fresh {
        scene.obstacles = diacraft_route::Obstacles::new(std::mem::take(&mut pass.bulk.obstacles));
        scene.wires = diacraft_route::Wires::new(std::mem::take(&mut pass.bulk.wires));
    }
    pass.reports.shared_sort_by_key(|c| c.id);
    pass.cut.shapes |= page.shapes.len() > limit;
    pass.cut.connects = scene.connects_cut;
    scene.cut = pass.cut;
    scene.inputs = Some(Inputs::of(doc, page));
    scene.shapes = Mark::of(page.shapes.top_arc());
    scene.connects = Mark::of(page.connects.shared_list());
    scene.broken = false;
    scene.collided = pass.collided;
    Changed { obstacles: std::mem::take(&mut pass.reports), incomplete: false }
}
