//! The phases of comparing one page of the model with its page of the file.

use std::collections::{HashMap, HashSet};

use diacraft_doc::cells_of;

use super::args::ComparePage;
use super::connects_from::ConnectsFrom;
use super::{
    Changes, FrameChange, GlueTo, Home, Joined, Node, Nodes, PageDiff, Pair, ShapeDiff, classify, classify_shape, deleted, face_edit,
    glued_to_groups, levels, new_one_d_targets, news_of, pose_cells_same, same_page_pose, turned_glue, unkept_in_file,
};
use crate::index::PageShapes;
use crate::write::elements::own::{self, PageTurn};
use crate::write::{WriteError, WriteWork, elements, splice, styling};

/// The mutable state of the per-shape pass over a page.
pub(super) struct PageLoop<'d> {
    glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]>,
    copies: HashSet<u32>,
    new_one_d: HashSet<u32>,
    changed_own: Vec<bool>,
    changed_above: Vec<bool>,
    glued_rows: Option<HashMap<u32, Vec<u32>>>,
    layers_made: bool,
    places: styling::shadow::Places,
    resolver: diacraft_doc::Resolver<'d>,
    connects_from: ConnectsFrom<'d>,
    moved: Vec<bool>,
    regrouped: bool,
}

/// What the comparison of one shape adds to for its page: the glued rows, whether the layers are made, and the ends that lost their glue.
type PageGlue<'a> = (&'a mut Option<HashMap<u32, Vec<u32>>>, &'a mut bool, &'a HashMap<u32, [bool; 2]>);

/// What the page lost and gained besides its shapes' own cells.
pub(super) fn lost_and_gained(
    ctx: &ComparePage<'_, '_>,
    page: &mut PageDiff,
    (nodes, replaced): (&Nodes<'_>, &HashSet<u32>),
) -> Result<(), WriteError> {
    // What the page lost and gained besides its shapes' own cells, before the shapes are compared: the shapes the model deleted, the levels it reordered, the new
    // shapes, and the glue that went (a connector's end formulas change with it).
    page.deleted = deleted(nodes);
    page.levels = levels(nodes);
    page.new = news_of(ctx.doc, ctx.indexes.0, replaced)?;
    Ok(())
}

/// The layers a new shape is written on, when the page gains a shape.
pub(super) fn layers_for_new_shapes(ctx: &ComparePage<'_, '_>, page: &mut PageDiff, work: &mut WriteWork) -> Result<(), WriteError> {
    // The layers a new shape is written on are looked at only for a page that gains a shape.
    if !page.new.is_empty() {
        page.layers = elements::layers::PageLayers::of(ctx.markup.as_deref(), &ctx.doc.sheet, ctx.added, work)?;
    }
    Ok(())
}

/// The moved members and groups of the page, and the shapes of the file that something names.
pub(super) fn named_ids(
    ctx: &ComparePage<'_, '_>,
    page: &mut PageDiff,
    (nodes, replaced): (&Nodes<'_>, &HashSet<u32>),
    work: &mut WriteWork,
) -> Result<(Vec<bool>, bool), WriteError> {
    // **The shapes of the file that something names get their `ID`s**: those a formula of a new shape or a new connection names, and those the writing before
    // this one found the file numbers otherwise than the model does. A save that puts, takes away or moves a shape moves places, and the reader numbers by place.
    // The lists of the nodes the model holds as the file has them: a node whose list is another is one that Group, Ungroup, Add to Group or Remove from Group moved.
    let mut moved = vec![false; nodes.doc.len()];
    for (i, d) in nodes.doc.iter().enumerate() {
        let b = nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b));
        moved[i] = b.is_none_or(|b| b.home != d.home) || d.parent.is_some_and(|p| moved.get(p).copied().unwrap_or(false));
    }
    let regrouped = nodes.doc.iter().any(|d| nodes.by_ord.get(&d.ord).and_then(|b| nodes.base.get(*b)).is_some_and(|b| b.home != d.home))
        || page.new.iter().any(|n| n.in_group.is_some());
    if !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || regrouped {
        work.moved_pages.insert(ctx.at);
    }
    if regrouped {
        page.regroup = Some(splice::shapes::regroup::Tree::of(ctx.doc, ctx.indexes.0, replaced, &page.new, work)?);
    }
    page.stamped = splice::shapes::named::wanted_of_new(page, work, ctx.limits)?;
    // And those a connection names that DiaCraft's data keeps: a new one, for the ones the file holds had it. (A flat drawing keeps none.)
    if !work.flat {
        let held: HashSet<u32> = work.base_kept_glue.iter().flat_map(|glue| glue.named(ctx.doc.id)).collect();
        page.stamped.extend(work.kept_glue.named(ctx.doc.id).filter(|id| !held.contains(id)));
    }
    page.stamped.extend(work.stamps.range((ctx.at, 0)..=(ctx.at, u32::MAX)).map(|(_, id)| *id));
    Ok((moved, regrouped))
}

/// The shapes of the file only, among those something names.
pub(super) fn file_shapes_only(held: &PageShapes, page: &mut PageDiff, new_ids: &HashSet<u32>) {
    // The shapes of the file only: a new shape is given its number when it is written, and a shape the model deleted is no shape.
    let deleted = &page.deleted;
    page.stamped.retain(|id| !new_ids.contains(id) && held.ordinal(*id).is_some() && !deleted.contains(&held.ordinal(*id).unwrap_or(0)));
}

/// The flips of the shapes connectors are glued to anew.
pub(super) fn glued_target_flips(page: &mut PageDiff, nodes: &Nodes<'_>, work: &mut WriteWork) {
    // The flips of the shapes connectors are glued to anew: one look at each shape of the page, when any is.
    if !page.new_connects.is_empty() || page.glue.iter().any(|g| g.to.is_some()) {
        let glued_to = page.glue.iter().filter_map(|g| g.to.map(|to| to.target));
        let targets: HashSet<u32> = page.new_connects.iter().map(|c| c.to_sheet).chain(glued_to).collect();
        // The flips as the page shows them (R38 under R60: a target's glue ids are numbered by its page flips).
        let flips = |sheet: &diacraft_doc::Sheet, outer: PageTurn| own::page_flips(sheet, outer).map(|(x, y)| (x == -1.0, y == -1.0));
        work.order_steps = work.order_steps.saturating_add((nodes.doc.len() + page.new.len()) as u64);
        let of_file = nodes.doc.iter().map(|n| (n.id, &*n.shape.sheet, n.outer_turn));
        let of_new = page.new.iter().map(|n| (n.shape.id, &*n.shape.sheet, n.outer_turn));
        page.target_flips = of_file
            .chain(of_new)
            .filter(|(id, _, _)| targets.contains(id))
            .filter_map(|(id, sheet, outer)| flips(sheet, outer).filter(|f| *f != (false, false)).map(|f| (id, f)))
            .collect();
    }
}

/// What the model did to each end of the connectors whose glue it changed, by the connector's ordinal.
pub(super) fn connector_ends(page: &PageDiff) -> HashMap<u32, [Option<Option<GlueTo>>; 2]> {
    // What the model did to each end of the connectors whose glue it changed, by the connector's ordinal.
    let mut glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]> = HashMap::new();
    for edit in &page.glue {
        glue_of.entry(edit.ord).or_default()[usize::from(!edit.start)] = Some(edit.to);
    }
    glue_of
}

/// The shapes read as copies, by `ID`, indexed once.
fn copy_index(tier2_in_file: &PageShapes, work: &mut WriteWork) -> HashSet<u32> {
    // The shapes read as copies, by `ID`, indexed once (each is one look, charged as the page's other lookups are).
    work.order_steps = work.order_steps.saturating_add(tier2_in_file.copies().len() as u64);
    tier2_in_file.copies().iter().copied().collect()
}

/// The state of the per-shape loop, with its shared lookups made.
pub(super) fn prepare_loop<'d>(
    ctx: &ComparePage<'_, 'd>,
    page: &PageDiff,
    nodes: &Nodes<'_>,
    moved: Vec<bool>,
    regrouped: bool,
    glue_of: HashMap<u32, [Option<Option<GlueTo>>; 2]>,
    work: &mut WriteWork,
) -> Result<PageLoop<'d>, WriteError> {
    let new_one_d = new_one_d_targets(page, work)?;
    let copies = copy_index(ctx.tier2_in_file, work);
    let n = nodes.doc.len();
    let state = PageLoop {
        glue_of,
        copies,
        new_one_d,
        changed_own: vec![false; n],
        changed_above: vec![false; n],
        // The rows each shape has connectors glued to, by `ID`: made from the page's connections the first time a turned shape asks.
        glued_rows: None,
        // The page's layers, made for a page that gains a shape, and else when a shape of the file is put on a layer the save declares.
        layers_made: !page.new.is_empty(),
        // Where the shapes of the page are, found when a changed shadow first asks.
        places: styling::shadow::Places::default(),
        resolver: diacraft_doc::Resolver::new(ctx.fills.document),
        connects_from: ConnectsFrom::default(),
        moved,
        regrouped,
    };
    Ok(state)
}

/// The per-shape loop of a page's comparison.
pub(super) fn compare_shapes<'d>(
    ctx: &ComparePage<'_, 'd>,
    page: &mut PageDiff,
    nodes: &Nodes<'_>,
    run: &mut PageLoop<'d>,
    work: &mut WriteWork,
) -> Result<bool, WriteError> {
    let PageLoop {
        glue_of,
        copies,
        new_one_d,
        changed_own,
        changed_above,
        glued_rows,
        layers_made,
        places,
        resolver,
        connects_from,
        moved,
        regrouped,
    } = run;
    // The ends that lost their glue, by the ordinal of their connector: found once for the page, however many of its shapes change.
    let mut unglued: HashMap<u32, [bool; 2]> = HashMap::new();
    for lost in page.glue.iter().filter(|end| end.to.is_none()) {
        unglued.entry(lost.ord).or_default()[usize::from(!lost.start)] = true;
    }
    for (i, d) in nodes.doc.iter().enumerate() {
        page.survivors.push((d.id, d.ord));
        let Some(&bi) = nodes.by_ord.get(&d.ord) else { return Err(WriteError::Mismatch("a shape of the drawing is not in the file")) };
        let b = nodes.base.get(bi).ok_or(WriteError::Mismatch("a shape of the drawing is not in the file"))?;
        changed_own[i] = !pose_cells_same(&b.shape.sheet, &d.shape.sheet);
        changed_above[i] = d.parent.is_some_and(|p| changed_above.get(p).copied().unwrap_or(false) || changed_own.get(p).copied().unwrap_or(false));
        let dh = page.grew_by();
        let in_file = ctx.tier2_in_file.has_tier2(b.id);
        let copy = copies.contains(&b.id);
        let glued_anew = glue_of.get(&d.ord).is_some_and(|ends| ends.iter().flatten().flatten().any(|to| matches!(to.at, Joined::New(_))));
        let glue_now =
            if own::is_segment(d.shape) && (in_file || glued_anew) { Some(connects_from.glue_of(ctx.doc, d.shape, &d.outer, work)?) } else { None };
        let glued = if classify_shape::end_cells_differ(b.shape, d.shape) { connects_from.ends_of(ctx.doc, d.id, work)? } else { [true; 2] };
        let pair = Pair {
            base: b,
            doc: d,
            fills: ctx.fills,
            // The cells of a shape moved into or out of a group are another frame's, whatever they say: its page pose is worked out through each side's map of the groups around it.
            pose_may_differ: changed_own[i] || changed_above[i] || dh != 0.0 || moved[i],
            dh,
            in_file,
            copy,
            glue: glue_of.get(&d.ord).copied().unwrap_or_default(),
            glued,
            new_one_d: &*new_one_d,
            glue_now,
            stale: ctx.tier2_in_file.stale(b.id),
            natives: ctx.tier2_in_file.natives(b.id),
            held: ctx.indexes.0,
            stamp: d.shape.children.is_empty() && page.stamped.contains(&d.id),
            moved: moved[i],
            remeasured: moved[i] || (*regrouped && changed_above[i]),
            page: ctx.doc,
            places: &*places,
            resolver: &*resolver,
        };
        if !d.shape.children.is_empty() && page.stamped.contains(&d.id) {
            page.stamped_groups.push(d.id);
            work.stamped_groups.insert((ctx.doc.id, d.id));
        }
        if let Some(change) = classify(&pair, work).map_err(|e| e.on_shape(ctx.at, d.id, &d.shape.sheet))? {
            record_shape_change(ctx, page, (d, b), &pair, change, (glued_rows, layers_made, &unglued), work)?;
        }
        // The figure a group of the file draws itself.
        if !d.shape.children.is_empty() {
            let stands = pair.remeasured && dh == 0.0 && same_page_pose(b, d);
            let figured = Pair { pose_may_differ: pair.pose_may_differ && !stands, ..pair };
            let face = (ctx.indexes.1.face_of_group(d.ord), work.figures.get(&(ctx.doc.id, d.id)).cloned());
            if let Some(edit) = face_edit(&figured, face, work).map_err(|e| e.on_shape(ctx.at, d.id, &d.shape.sheet))? {
                page.faces.push(edit);
            }
        }
    }
    Ok(*layers_made)
}

/// What a changed shape carries into the page's result.
fn record_shape_change(
    ctx: &ComparePage<'_, '_>,
    page: &mut PageDiff,
    (d, b): (&Node<'_>, &Node<'_>),
    pair: &Pair<'_>,
    mut change: ShapeDiff,
    (glued_rows, layers_made, unglued): PageGlue<'_>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    // A turn or a flip that DiaCraft's data carries for a member of a turned or flipped group is written as the page shows it (the reader takes it
    // back into the group's frame with the markup's).
    // (A line or a connector is left as it is: the reader takes no turn of the group off its flips, which its markup does not say.)
    if let Some(edit) = change.tier2.as_mut().filter(|_| !change.one_d) {
        if d.outer_turn != own::PageTurn::NONE {
            own::carry_long_turn(&mut edit.delta, &d.shape.sheet);
            edit.delta.read_as = cells_of(
                ["Angle", "FlipX", "FlipY"].into_iter().filter_map(|name| edit.delta.cells.get_key_value(name)).map(|(n, c)| (n.clone(), c.clone())),
            );
        }
        crate::ext::native::turn_cells_on_page(&mut edit.delta.cells, d.outer_turn);
    }
    // A member of a group of the file, and a shape of the file put into a new group (its group is no node, but its `home` is not the page's).
    if (d.parent.is_some() || d.home == Home::New) && change.tier2.as_ref().is_some_and(|t| crate::ext::member_positions::any_formula(&t.delta.cells))
    {
        work.member_positions = true;
    }
    // The ends of this shape that lost their glue: a segment the file holds as a polyline carries its glue in DiaCraft's data, which the edit of its tier 2 takes them out of.
    if let Some(edit) = change.tier2.as_mut()
        && let Some(&[begin, end]) = unglued.get(&d.ord)
    {
        edit.unglued = [edit.unglued[0] || begin, edit.unglued[1] || end];
    }
    if matches!(change.frame, FrameChange::Reshape { .. }) && !change.group {
        change.turned_glue = turned_glue(ctx.doc, pair, glued_rows, work);
    }
    // A shape of the file that the model put on a layer the save itself declares gets its `draw:layer` written, so that another
    // program shows it on that layer; every other shape of the file keeps the layer it named. A group (`draw:g`) has no `draw:layer`.
    if !ctx.added.is_empty() && !change.group && !own::one_cell_same(&b.shape.sheet, &d.shape.sheet, "LayerMember") {
        if !*layers_made {
            page.layers = elements::layers::PageLayers::of(ctx.markup.as_deref(), &ctx.doc.sheet, ctx.added, work)?;
            *layers_made = true;
        }
        let layer = page.layers.of_shape(&d.shape.sheet);
        work.order_steps = work.order_steps.saturating_add(ctx.added.len() as u64);
        if ctx.added.iter().any(|l| l.name == layer.name) {
            change.layer = Some(layer.name);
        }
    }
    page.shapes.push(change);
    Ok(())
}

/// The page's layers when a figure is written.
pub(super) fn figures_on_layer(ctx: &ComparePage<'_, '_>, page: &mut PageDiff, layers_made: bool, work: &mut WriteWork) -> Result<(), WriteError> {
    // A figure written is on the group's layer, which the page's layers name.
    if !page.faces.is_empty() && !layers_made {
        page.layers = elements::layers::PageLayers::of(ctx.markup.as_deref(), &ctx.doc.sheet, ctx.added, work)?;
    }
    Ok(())
}

/// The groups of the file the edit changed something under, and what is glued to the groups a note is made of.
pub(super) fn unkept_groups(ctx: &ComparePage<'_, '_>, page: &mut PageDiff, nodes: &Nodes<'_>, run: &PageLoop<'_>, work: &mut WriteWork) {
    // The groups of the file the edit changed something under, whose frame is not the box of their members; and what is glued to the groups a note is made of.
    let figures = std::sync::Arc::clone(&work.figures);
    let changes = Changes { own: &run.changed_own, deleted: &page.deleted, new: &page.new, moved: run.regrouped };
    page.unkept = unkept_in_file(nodes, &changes, (page.page_at, ctx.tier2_in_file), (&figures, ctx.doc.id), work);
    if !page.unkept.is_empty() || page.new.iter().any(|n| !n.shape.children.is_empty()) {
        page.glued_to_groups = glued_to_groups(ctx.doc, nodes, &page.new);
        page.kept_frames = elements::groups::kept_frames(ctx.doc, &mut work.order_steps);
    }
}
