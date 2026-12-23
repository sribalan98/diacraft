//! The phases of refitting one group: its checks, its boxes, the work on a copy and the cells to work out again.

use std::collections::HashSet;

use diacraft_doc::{CachedUnit, CellAddr, CellEdit, CellWrite, Document, Shape, ShapeRef, SheetRef, Value, WriteOrigin};

use super::{
    Allowance, Frame, MAX_OWN_POINT_ROWS, MAX_REFIT_MEMBERS, Outcome, can_be_carried, carry_own_points, formula_of, is_half_of, member_changes,
    members_box, note_work, own_point_rows, own_point_weight, reframed_in_place, write_length,
};
use crate::draw::arrange::{Rect, SAME_PLACE};
use crate::draw::group::parent_points;
use crate::draw::layers::Locks;
use crate::draw::lift::{Affine, Lift, lift};
use crate::draw::nested::{Tie, retie, ties_to};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::worked::Worked;
use crate::draw::{MAX_COORD, Problem};

/// The box the members have now, and the frame a refit may write.
pub(super) struct Fit {
    /// The members the group shows, each with its `ID`.
    pub(super) members: Vec<(u32, ShapeRef)>,
    pub(super) rect: Rect,
    pub(super) frame: Frame,
    pub(super) constant_pin: [bool; 2],
    pub(super) size: (f64, f64),
    pub(super) pin: P,
    pub(super) moved: bool,
}

/// What the group's own points and its frame's writes came to, or the group left as it was.
pub(super) enum OwnWrites {
    Done { local_pin: (f64, f64), writes: Vec<(&'static str, f64)> },
    Left(Outcome),
}

/// What the work on the copy needs: the document, the group, the members, the ties and the values to write.
pub(super) struct TrialInput<'a> {
    pub(super) doc: &'a Document,
    pub(super) at: &'a ShapeRef,
    pub(super) members: &'a [(u32, ShapeRef)],
    pub(super) group_id: u32,
    pub(super) moved: bool,
    pub(super) rect: Rect,
    pub(super) glued: &'a HashSet<(u32, bool)>,
    pub(super) writes: &'a [(&'static str, f64)],
}

/// The copy of the document with the work done on it, the ties to the group, and the cells each lifted member had written.
pub(super) struct Trial {
    pub(super) document: Document,
    pub(super) ties: Vec<Tie>,
    pub(super) written: Vec<Vec<&'static str>>,
}

/// Where the members of the group at `at` that it shows are, each with its `ID`, of the first `members` places of its list. A deleted-member marker is no member.
pub(super) fn shown_members(doc: &Document, at: &ShapeRef, members: usize) -> Vec<(u32, ShapeRef)> {
    let Some(group) = doc.shape(at) else { return Vec::new() };
    group
        .children
        .iter()
        .take(members)
        .enumerate()
        .filter(|(_, member)| !member.del)
        .filter_map(|(k, member)| Some((member.id, at.child(u32::try_from(k).ok()?))))
        .collect()
}

/// A group whose `LockCalcWH` is set keeps the frame it has: the reference application's own cell for "do not recalculate this group's size".
pub(super) fn locked_frame(doc: &Document, group: &SheetRef) -> bool {
    Reader::new(doc).number(group, "LockCalcWH") != 0.0
}

/// A group on a locked layer keeps the frame it has too: the edit of a member on no locked layer goes through, and the group itself is not edited. A group inside one goes by
/// its own list, and so does the group round one.
pub(super) fn on_locked_layer(doc: &Document, page: u32, group: &Shape, at: &SheetRef, locks: &mut Locks) -> Result<bool, Problem> {
    Ok(locks.of(&Worked::new(doc), page, group, || at.clone())?.is_some())
}

/// A group of more members than what is left of the edit's allowance is left as it was, and said.
pub(super) fn reserve_members(was_had: usize, members: usize, group_id: u32, allowance: &mut Allowance) -> Option<Outcome> {
    let reads = was_had.max(members);
    if reads > allowance.members {
        let why = format!("it has {reads} members and an edit may read {MAX_REFIT_MEMBERS} in all, of which {} are left", allowance.members);
        return Some(Outcome::Left { group: group_id, why });
    }
    allowance.members -= reads;
    None
}

/// The frame the group had was the box of the members it showed, or of those and the ones it leaves out: an instance that leaves out a member of its master may hold the frame its master
/// gave it. An edit that gives such an instance another size is not to have that size taken away.
pub(super) fn frame_was_box(before: &Document, was_at: &ShapeRef, was_members: usize, doc: &Document, at: &ShapeRef) -> bool {
    let reader = Reader::new(before);
    let Some(shown) = members_box(&reader, was_at, was_members) else { return false };
    let frame = Frame::of(&reader, &SheetRef::Shape(was_at.clone()));
    if frame.is_the_box(&shown) {
        return true;
    }
    let mut points = left_out_points(&reader, was_at, was_members, frame.size);
    if points.is_empty() || Frame::of(&Reader::new(doc), &SheetRef::Shape(at.clone())).size != frame.size {
        return false;
    }
    points.extend([(shown.x0, shown.y0), (shown.x1, shown.y1)]);
    Rect::of(points).is_ok_and(|rect| frame.is_the_box(&rect))
}

/// The points of the members that the instance at `at` leaves out, where its master has them, for an instance of the size `size`. The marker of a member that is left out takes nothing of the
/// member, so its place is read in the master. None when the group leaves no member out, and when its master holds more members than the `members` the edit's allowance counted.
fn left_out_points(reader: &Reader<'_>, at: &ShapeRef, members: usize, size: P) -> Vec<P> {
    let doc = reader.doc();
    let Some(group) = doc.shape(at) else { return Vec::new() };
    let left_out: HashSet<u32> = group.children.iter().take(members).filter(|member| member.del).filter_map(|member| member.master_shape).collect();
    if left_out.is_empty() {
        return Vec::new();
    }
    let Ok(Some(step)) = reader.resolver().master_step(at) else { return Vec::new() };
    let Some(design) = doc.shape(&step.shape).filter(|design| design.children.len() <= members) else { return Vec::new() };
    let of_master = Frame::of(reader, &SheetRef::Shape(step.shape.clone())).size;
    let scale = (size.0 / of_master.0, size.1 / of_master.1);
    let mut points = Vec::new();
    for (_, member) in shown_members(doc, &step.shape, design.children.len()).iter().filter(|(id, _)| left_out.contains(id)) {
        note_work(1);
        points.extend(parent_points(reader, member).into_iter().map(|p| (p.0 * scale.0, p.1 * scale.1)));
    }
    points
}

/// An edit that gave the group its frame and left every member where it was on the page made that frame on purpose.
pub(super) fn reframed_on_purpose(before: &Document, was_at: &ShapeRef, doc: &Document, at: &ShapeRef, members: usize, had: usize) -> bool {
    reframed_in_place(&Reader::new(before), was_at, &Reader::new(doc), at, members, had)
}

/// The box the members have now, and whether the group's cells and the members' are ones a refit may write.
pub(super) fn fit_to_members(doc: &Document, at: &ShapeRef, now: &Shape, group_id: u32, glued: &HashSet<(u32, bool)>) -> Option<Fit> {
    let members = shown_members(doc, at, now.children.len());
    let group = SheetRef::Shape(at.clone());
    let (rect, frame, constant_pin) = {
        let reader = Reader::new(doc);
        let plain = ["Width", "Height", "PinX", "PinY"].iter().all(|name| formula_of(&reader, &group, name).is_none())
            && [("LocPinX", "Width"), ("LocPinY", "Height")]
                .iter()
                .all(|(name, of)| formula_of(&reader, &group, name).is_none_or(|f| is_half_of(&f, of)));
        let carried = members.iter().all(|(id, member)| can_be_carried(&reader, member, group_id, glued, *id));
        if !plain || !carried {
            return None;
        }
        let rect = members_box(&reader, at, now.children.len())?;
        let constant_pin = ["LocPinX", "LocPinY"].map(|name| formula_of(&reader, &group, name).is_none());
        (rect, Frame::of(&reader, &group), constant_pin)
    };
    let size = (rect.x1 - rect.x0, rect.y1 - rect.y0);
    let middle = rect.middle();
    let pin = frame.pose.up(middle);
    if ![rect.x0, rect.y0, size.0, size.1, pin.0, pin.1].iter().all(|v| v.is_finite() && v.abs() <= MAX_COORD) {
        return None;
    }
    let moved = rect.x0.abs() > SAME_PLACE || rect.y0.abs() > SAME_PLACE;
    Some(Fit { members, rect, frame, constant_pin, size, pin, moved })
}

/// The group's own points are carried with the members, a write for each cell: a group of more rows than what is left of the edit's allowance is left as it was,
/// before a row is read, and one whose rows weigh more than what is left (a row of three points counts for three) is left as it was before a cell is written.
pub(super) fn own_points_and_writes(now: &Shape, group_id: u32, allowance: &mut Allowance, fit: &Fit) -> OwnWrites {
    if fit.moved {
        let (rows, free) = (own_point_rows(now), allowance.own_points);
        if rows > free {
            return OwnWrites::Left(Outcome::Left {
                group: group_id,
                why: format!(
                    "it has {rows} rows of its own geometry, connection points and controls, and an edit may carry {MAX_OWN_POINT_ROWS} of them in all, of which {free} remain"
                ),
            });
        }
        let weight = own_point_weight(now);
        if weight > free {
            return OwnWrites::Left(Outcome::Left {
                group: group_id,
                why: format!(
                    "its {rows} rows of its own geometry, connection points and controls weigh {weight} (a row of two points counts for two), and an edit may carry {MAX_OWN_POINT_ROWS} in all, of which {free} remain"
                ),
            });
        }
        allowance.own_points = free - weight;
    }
    let local_pin = (fit.size.0 / 2.0, fit.size.1 / 2.0);
    let wants: [(&'static str, f64, f64, bool); 6] = [
        ("Width", fit.frame.size.0, fit.size.0, true),
        ("Height", fit.frame.size.1, fit.size.1, true),
        ("PinX", fit.frame.pose.pin.0, fit.pin.0, true),
        ("PinY", fit.frame.pose.pin.1, fit.pin.1, true),
        ("LocPinX", fit.frame.pose.loc.0, local_pin.0, fit.constant_pin[0]),
        ("LocPinY", fit.frame.pose.loc.1, local_pin.1, fit.constant_pin[1]),
    ];
    let writes: Vec<(&'static str, f64)> =
        wants.iter().filter(|(_, was, now, written)| *written && (now - was).abs() > SAME_PLACE).map(|(name, _, now, _)| (*name, *now)).collect();
    OwnWrites::Done { local_pin, writes }
}

/// A pin given by `Width*0.5` keeps its formula and gets its number, as a glued end does in a carry: a group round this one reads it before the commit.
pub(super) fn stale_pins(local_pin: (f64, f64), constant_pin: [bool; 2], frame: &Frame, moved: bool, has_writes: bool) -> Option<[bool; 2]> {
    let stale: [bool; 2] = [
        !constant_pin[0] && (local_pin.0 - frame.pose.loc.0).abs() > SAME_PLACE,
        !constant_pin[1] && (local_pin.1 - frame.pose.loc.1).abs() > SAME_PLACE,
    ];
    if !moved && !has_writes && !stale.iter().any(|s| *s) {
        return None;
    }
    Some(stale)
}

/// The work, on a copy.
pub(super) fn work_on_copy(input: TrialInput<'_>) -> Result<Trial, Problem> {
    let TrialInput { doc, at, members, group_id, moved, rect, glued, writes } = input;
    let mut trial = Document::clone(doc);
    let member_refs: Vec<ShapeRef> = members.iter().map(|(_, at)| at.clone()).collect();
    let ties = ties_to(&trial, group_id, &member_refs);
    let mut written: Vec<Vec<&'static str>> = Vec::new();
    if moved {
        let by = Affine::translation(-rect.x0, -rect.y0);
        let items: Vec<Lift> = members.iter().map(|(id, at)| Lift { id: *id, at: at.clone(), by }).collect();
        written = lift(&mut trial, &items, glued)?;
    }
    let group = SheetRef::Shape(at.clone());
    for (name, value) in writes {
        write_length(&mut trial, &group, name, *value)?;
    }
    Ok(Trial { document: trial, ties, written })
}

/// The size as the cells hold it (a cell holds nine places): half of it is what `Width*0.5` gives, and the factor of a tie is over it.
pub(super) fn held_size(trial: &Document, group: &SheetRef) -> (f64, f64) {
    let reader = Reader::new(trial);
    (reader.number(group, "Width"), reader.number(group, "Height"))
}

/// Written as the evaluator writes a result: the shortest text that reads back as the number, so that the commit finds nothing to change in it.
pub(super) fn write_given_pins(
    trial: &mut Document,
    group: &SheetRef,
    held: (f64, f64),
    stale: [bool; 2],
    group_id: u32,
    ties: &[Tie],
) -> Result<(), Problem> {
    let given: Vec<(SheetRef, CellWrite)> = [("LocPinX", held.0 / 2.0, stale[0]), ("LocPinY", held.1 / 2.0, stale[1])]
        .into_iter()
        .filter(|(_, _, stale)| *stale)
        .filter_map(|(name, half, _)| {
            let edit = CellEdit::Cached { value: Value::from_number(half)?, error: None, unit: CachedUnit::Keep };
            Some((group.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation }))
        })
        .collect();
    if !given.is_empty() {
        trial.write_batch(given)?;
    }
    retie(trial, group_id, ties, held)?;
    Ok(())
}

/// The group's own constant points stay where they were on the page.
pub(super) fn carry_group_points(trial: &mut Document, group: &SheetRef, moved: bool, rect: &Rect) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    if moved { carry_own_points(trial, group, (-rect.x0, -rect.y0)) } else { Ok(Vec::new()) }
}

/// The members' cells are worked out only when they were carried; a tie is written with the number it holds, and a group's size is a cell of the group.
pub(super) fn member_cells(
    trial: &Document,
    fit: &Fit,
    written: &[Vec<&'static str>],
    own: Vec<(SheetRef, CellAddr)>,
    group: &SheetRef,
) -> Vec<(SheetRef, CellAddr)> {
    let carried: &[(u32, ShapeRef)] = if fit.moved { &fit.members } else { &[] };
    let mut changed = member_changes(trial, carried, written);
    changed.extend(["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|name| (group.clone(), CellAddr::direct(name))));
    changed.extend(own);
    changed
}
