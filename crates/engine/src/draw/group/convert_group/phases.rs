//! The phases of Convert to Group: whether pictures are converted, the shapes collected, and the pictures read and made into groups.

use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, ShapeRef};

use super::metafile::Notes;
use super::object;
use super::{Converted, Kind, Outcome, Problem, Skip, Spent, Wanted, convert_plain, count_below, frame_changes, group_of, offset_members, read_one};
use crate::draw::change_ids::{self, Move};
use crate::draw::group::{MAX_GROUP_DEPTH, levels};
use crate::draw::protect;
use crate::draw::settle::{commit, settle};
use crate::draw::shape_mut;

/// The pictures named, with their places and what they read as.
type WantedList = Vec<(u32, ShapeRef, Wanted)>;

/// With a picture that converts named, the call converts pictures; with none, plain shapes.
pub(super) fn pictures_named(kinds: &[(u32, ShapeRef, Kind)]) -> bool {
    kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Picture(_)))
}

/// Sorts the named shapes into pictures and plain shapes, converts the plain ones, and refuses a call that converts nothing.
pub(super) fn collect_wanted(
    doc: &mut Document,
    page: u32,
    kinds: Vec<(u32, ShapeRef, Kind)>,
    pictures: bool,
    break_master: bool,
    outcome: &mut Outcome,
) -> Result<Option<WantedList>, Problem> {
    // Whether the first shape left as it is was left for a Protection lock.
    let mut first_by_protection: Option<bool> = None;
    let mut wanted: WantedList = Vec::new();
    let mut plain: Vec<(u32, ShapeRef)> = Vec::new();
    for (id, at, kind) in kinds {
        let skip = match kind {
            Kind::Picture(picture) => {
                wanted.push((id, at, picture));
                continue;
            }
            Kind::Plain(_) if !pictures => {
                plain.push((id, at));
                continue;
            }
            Kind::Instance(_) if !pictures && break_master => {
                plain.push((id, at));
                continue;
            }
            Kind::Instance(name) => Skip {
                refuses: Some(format!(
                    "{name} was made from a master, and Convert to Group breaks its link to the master: pass break_master true to do that"
                )),
                ..Skip::new(format!("{name} is not a picture"))
            },
            Kind::Plain(name) => Skip::new(format!("{name} is not a picture")),
            Kind::Skip(skip) => skip,
        };
        first_by_protection = first_by_protection.or(Some(skip.by_protection));
        let says = match skip.refuses {
            Some(case) if !pictures => case,
            _ => skip.says,
        };
        outcome.skipped.push((id, says));
    }
    if !plain.is_empty() {
        convert_plain(doc, page, &plain, outcome)?;
        return Ok(None);
    }
    if wanted.is_empty() {
        // Refused in the words of the first shape left as it is, as `hyperlink.add` refuses when it adds to none; for a Protection lock, as every refusal by one ends.
        let words = outcome.skipped.first().map_or_else(|| "nothing was converted".to_owned(), |(_, words)| words.clone());
        return Err(if first_by_protection == Some(true) { Problem::failed(format!("{words}{}", protect::CLEAR_LOCK)) } else { Problem::bad(words) });
    }
    Ok(Some(wanted))
}

/// Every picture is read before anything is written, then replaced by the group it makes.
pub(super) fn convert_pictures(
    doc: &mut Document,
    page: u32,
    wanted: Vec<(u32, ShapeRef, Wanted)>,
    above: u32,
    outcome: &mut Outcome,
) -> Result<(), Problem> {
    // Every picture is read before anything is written.
    let mut spent = Spent::default();
    let mut reads = Vec::with_capacity(wanted.len());
    for (id, at, picture) in wanted {
        reads.push(read_one(doc, page, id, at, &picture, &mut spent)?);
    }
    let objects: Vec<object::Named> = reads.iter().filter(|read| read.gone.is_some()).filter_map(|read| object::named(doc, &read.at)).collect();
    let before = doc.clone();
    let mut notes = Notes::default();
    let mut floor = above;
    let mut moves: Vec<Move> = Vec::with_capacity(reads.len());
    let mut groups: Vec<ShapeRef> = Vec::with_capacity(reads.len());
    for read in &reads {
        notes.absorb(&read.made.notes);
        let (highest, count) = crate::draw::page_stats(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
        let group_id = highest.max(floor).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        let copy = crate::draw::copy_shapes(&read.made.document, read.made.page, &read.made.ids)?;
        let fragment = copy.to_fragment()?;
        let reservation = crate::memory::reserve_read_brief();
        let limits = diacraft_native::Limits {
            max_memory: reservation.bytes().min(crate::nativefile::open::READ_BUDGET),
            ..diacraft_native::fragment::limits()
        };
        let clip = crate::draw::Clipboard::from_fragment(&fragment, &limits)?;
        let first = group_id.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        let mut brought = crate::draw::clipboard::bring_shapes(doc, page, &clip, first)?;
        floor = brought.highest.max(group_id);
        offset_members(&mut brought.shapes, read.offset)?;
        let shapes = count_below(&brought.shapes);
        if count.saturating_add(shapes) > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let name = doc.shape(&read.at).and_then(|s| s.name_u.clone().or_else(|| s.name.clone()));
        let stem = doc.shape(&read.at).and_then(|s| change_ids::stem_of(doc, s));
        let mut group = group_of(doc, &read.at, read.id, brought.shapes)?;
        if read.at.path.len().saturating_sub(1).saturating_add(levels(&group)) > MAX_GROUP_DEPTH {
            return Err(Problem::failed(format!("shapes are nested too deeply to convert here (at most {MAX_GROUP_DEPTH} levels)")));
        }
        // A formula that named the picture by its name names the group by `Sheet.<id>`, which a name of that form is read as: the name is held while the formulas are followed, and then taken off.
        if name.is_some() {
            group.name_u = Some(Arc::from(format!("Sheet.{group_id}")));
        }
        *shape_mut(doc, page, &read.at.path).ok_or_else(|| Problem::failed("the picture went away"))? = group;
        moves.push(Move { at: read.at.clone(), was: read.id, now: group_id, name, stem });
        groups.push(read.at.clone());
        outcome.converted.push(Converted { picture: read.id, group: group_id, shapes });
        outcome.highest = floor;
        outcome.notes.extend(brought.notes);
    }
    change_ids::renumber(doc, page, &moves)?;
    object::drop_parts(doc, &objects);
    for at in &groups {
        if let Some(group) = shape_mut(doc, page, &at.path) {
            group.name_u = None;
        }
    }
    let changed = frame_changes(doc, &groups);
    commit(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    let touched: Vec<u32> = outcome.converted.iter().map(|c| c.group).collect();
    settle(doc, &before, page, &touched, &[])?;
    outcome.notes.extend(notes.lines());
    outcome.notes.extend(reads.iter_mut().filter_map(|read| read.gone.take()));
    if reads.iter().any(|r| r.cropped) {
        outcome.notes.push("the picture was cropped: what the crop hid shows again".to_owned());
    }
    Ok(())
}
