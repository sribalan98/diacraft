//! The phases of a Change Shape edit: the shapes named on the page, the shapes changed, and what reads the cells worked out again.

use std::collections::HashMap;

use diacraft_doc::{CellAddr, Document, ShapeRef, SheetRef};

use super::{
    Changed, Done, Ids, MAX_NEW_MEMBERS, NewMaster, Replacement, Skipped, Verdict, as_list_item, at_masters_size, bring, classify, drop_instance,
    gather, give_new_ids, lay_out_lists, master_facts, members_below, merged_shape, new_id, old_places, recentre, repair_glue, write_data, written,
};
use crate::draw::local::{below, charge_all, localise_geometry};
use crate::draw::names::instance_name;
use crate::draw::scan::Named;
use crate::draw::{Problem, layers, shape_mut};

/// What the changed shapes are still to do after the loop that changes them.
pub(super) enum Started {
    Finished(Changed),
    Running(Box<Run>),
}

/// A change that has changed shapes and still has to work out what reads them.
pub(super) struct Run {
    report: Changed,
    done: Vec<Done>,
    before: Document,
    lock_data: bool,
}

/// The state of the loop that changes each shape named.
struct Changing<'a, 'r> {
    doc: &'a mut Document,
    page: u32,
    to: &'a Replacement<'r>,
    above: u32,
    give: Ids,
    new: &'a NewMaster,
    report: Changed,
    done: Vec<Done>,
    made_members: usize,
}

/// Every shape named must be on the page, whatever becomes of it: found in one walk of the page, and the first one named that is missing refused.
pub(super) fn named_on_page(doc: &Document, page: u32, ids: &[u32]) -> Result<Named, Problem> {
    Named::of(doc, page, ids.iter().copied())
}

/// The shapes are changed, and take their new `ID`s, in the order `ids` names them (the order of the selection), a repeated `ID` at its first place.
pub(super) fn change_places(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    to: &Replacement<'_>,
    above: u32,
    give: Ids,
    named: &Named,
) -> Result<Started, Problem> {
    let mut places: Vec<(u32, ShapeRef)> = Vec::with_capacity(ids.len());
    for id in ids {
        places.push((*id, named.require(*id)?));
    }
    let before = doc.clone();
    let (mid, brought) = bring(doc, page, to)?;
    let new = master_facts(doc, mid)?;
    if new.replace_locked {
        return Err(Problem::failed(format!("master `{}` cannot replace shapes: its LockReplace is on", crate::text::shown(&new.name, 64))));
    }
    refuse_locked_members(doc, page, &places, &new)?;
    let mut changing = Changing {
        doc: &mut *doc,
        page,
        to,
        above,
        give,
        new: &new,
        report: Changed {
            master: mid,
            name: new.name.clone(),
            brought,
            changed: Vec::new(),
            unchanged: Vec::new(),
            skipped: Vec::new(),
            reglued: Vec::new(),
            highest_id: 0,
            renumbered: Vec::new(),
        },
        done: Vec::new(),
        made_members: 0,
    };
    for (id, at) in places {
        change_one(&mut changing, id, &at)?;
    }
    let Changing { mut report, mut done, .. } = changing;
    if done.is_empty() {
        if report.unchanged.is_empty()
            && let Some(first) = report.skipped.first()
        {
            let more = report.skipped.len().saturating_sub(1);
            let tail = if more == 0 { String::new() } else { format!(" ({more} more shapes were left as they are)") };
            return Err(Problem::failed(format!("nothing was changed: {}{tail}", first.why)));
        }
        return Ok(Started::Finished(report));
    }
    give_new_ids(doc, page, give, &mut report, &mut done)?;
    Ok(Started::Running(Box::new(Run { report, done, before, lock_data: new.locks.data })))
}

/// A shape whose members are made again is not one that holds a member on a locked layer: asked of the shapes that are changed, before the first is.
fn refuse_locked_members(doc: &Document, page: u32, places: &[(u32, ShapeRef)], new: &NewMaster) -> Result<(), Problem> {
    if !layers::has_locked_layer(doc, page) {
        return Ok(());
    }
    let changed: Vec<u32> = places.iter().filter(|(id, at)| matches!(classify(doc, at, *id, new), Verdict::Change)).map(|(id, _)| *id).collect();
    layers::refuse_locked_member(doc, page, &changed, "changed")
}

/// Changes one shape named to the new master, or says why it was left.
fn change_one(changing: &mut Changing<'_, '_>, id: u32, at: &ShapeRef) -> Result<(), Problem> {
    match classify(changing.doc, at, id, changing.new) {
        Verdict::Skip(why) => changing.report.skipped.push(Skipped { id, why }),
        Verdict::Unchanged => changing.report.unchanged.push(id),
        Verdict::Change => {
            let page = changing.page;
            let mut old = gather(changing.doc, at, id)?;
            let lists = crate::draw::container::classifier_lists_of(changing.doc, page, at)?;
            if !lists.is_empty() {
                as_list_item(&mut old);
            } else if changing.give == Ids::New && !old.one_d && !old.nested {
                // A free shape that takes a new `ID` is sized by its masters and keeps its pin (R31 (c)). A list's item has its list's size rule;
                // the Org Chart family switch and a member of a group keep the frame as before.
                old.by_master = Some(at_masters_size(changing.doc, at));
            }
            let carry = if changing.new.copy.is_empty() {
                Vec::new()
            } else {
                super::change_copy::carried(changing.doc, at, changing.new.sheet.as_ref(), &changing.new.copy)
            };
            // Each new shape takes an `ID` above the ones this change gave before it: an instance taken off the page holds none.
            let floor = if changing.give == Ids::New { changing.above.max(changing.report.highest_id) } else { changing.above };
            let made = if old.one_d { None } else { Some(drop_instance(changing.doc, page, changing.to, floor, id)?) };
            let (dropped, numbers, highest, keeps, trial) = match made {
                Some(d) => (Some(d.shape), d.numbers, d.highest, d.keeps, Some(d.id)),
                None => (None, HashMap::new(), 0, (false, false), None),
            };
            changing.report.highest_id = changing.report.highest_id.max(highest);
            // A file holds no shapes nested deeper than a group may make them (`MAX_GROUP_DEPTH`): the new members go below the shape, which is `at.path.len()` levels down.
            if let Some(shape) = dropped.as_deref() {
                let deepest = at.path.len().saturating_sub(1).saturating_add(crate::draw::group::levels(shape));
                if deepest > crate::draw::MAX_GROUP_DEPTH {
                    changing.report.skipped.push(Skipped {
                        id,
                        why: format!(
                            "shape {id} would be nested too deeply by master `{}`: {deepest} levels, and at most {} are allowed",
                            crate::text::shown(&changing.new.name, 64),
                            crate::draw::MAX_GROUP_DEPTH
                        ),
                    });
                    return Ok(());
                }
            }
            if let Some(shape) = dropped.as_deref() {
                changing.made_members = changing.made_members.saturating_add(members_below(shape, MAX_NEW_MEMBERS));
                if changing.made_members > MAX_NEW_MEMBERS {
                    return Err(Problem::failed(format!(
                        "the new shapes would list more than {MAX_NEW_MEMBERS} members of their own, the most one change gives out: change fewer shapes at once"
                    )));
                }
            }
            let now = new_id(changing.doc, page, changing.give, id, trial, floor)?;
            changing.report.highest_id = changing.report.highest_id.max(now);
            let places = if old.one_d { Vec::new() } else { old_places(changing.doc, at) };
            // The new master's name, as the page is now: the shapes changed before hold theirs, and the shape itself does not count. The number after
            // the point is the `ID` the shape has once it is changed.
            let name = old.auto_name.then(|| instance_name(changing.doc, page, &changing.new.name, now, Some(id)));
            let merged = merged_shape(&old, changing.new, dropped.as_deref(), (&numbers, keeps), name)?;
            *shape_mut(changing.doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))? = merged;
            changing.report.changed.push(id);
            changing.report.renumbered.push((id, now));
            changing.done.push(Done { id, at: at.clone(), old, carry, places, lists });
        }
    }
    Ok(())
}

/// What reads a cell the change wrote is worked out again, then the outline of a member is made local as a group's members have it.
pub(super) fn finish(doc: &mut Document, page: u32, run: Box<Run>) -> Result<Changed, Problem> {
    let Run { mut report, done, before, lock_data } = *run;
    let changed: Vec<(SheetRef, CellAddr)> = done.iter().flat_map(|d| written(&d.at, d.old.one_d)).collect();
    crate::draw::drop_scale::recalculate(doc, page, changed)?;
    let mut moved: Vec<(SheetRef, CellAddr)> = Vec::new();
    for d in &done {
        if recentre(doc, d)? {
            moved.extend(["PinX", "PinY"].iter().map(|n| (SheetRef::Shape(d.at.clone()), CellAddr::direct(n))));
        }
    }
    crate::draw::drop_scale::recalculate(doc, page, moved)?;
    for d in &done {
        write_data(doc, page, &d.at, &d.old.data, lock_data)?;
        // The cells the new master lists have the last word: they beat the locks and the shape data above.
        super::change_copy::put(doc, page, &d.at, &d.carry)?;
        if d.old.nested && !d.old.one_d {
            let mut listed = vec![d.at.clone()];
            listed.extend(below(doc, &d.at));
            charge_all(doc, &listed)?;
            localise_geometry(doc, page, &listed)?;
        }
    }
    report.reglued = repair_glue(doc, page, &done)?;
    lay_out_lists(doc, page, &done)?;
    let touched: Vec<u32> = done.iter().map(|d| d.id).collect();
    let moved_ends: Vec<u32> = report.reglued.iter().map(|r| r.connector).collect();
    crate::draw::settle::settle(doc, &before, page, &touched, &moved_ends)?;
    Ok(report)
}
