//! **A drawing an edit allows can be saved as a `.diacraft` file** (`docs/diacraft-format.md` 6.4, "A drawing that Save writes as a `.diacraft`
//! file").
//!
//! The count that guards an edit ([`held`](super::held)) allows 1.5 GiB of model, but a `.diacraft` save is held to what the open of its file is
//! charged: a smaller pool (960 MiB of model, 1,344 MiB with no pictures), the pictures and parts it keeps, the bytes and items of a part, a package
//! and a shape, and the model's caps. No cheap figure says what a save refuses, and a copy of the decoder's prices would drift from them: **the edit
//! is judged by the save's own check** ([`save_room_within`]). Cheap figures of the drawing ([`save_figures`], never under what the save makes:
//! [`save_growth`]) say when: past [`THRESHOLD_BYTES`] of charge or near another cap, with [`MARGIN_BYTES`] of the open's pool kept, and again after
//! the growth the last check, save or open left room for. A drawing with no margin left is let be edited while the edits do not make it larger. **Every
//! proof leaves over what an open may be charged at once** beyond what an edit adds ([`CHUNKS_BYTES`]). The caps of the model are read off what the edit
//! made, with no check. A drawing opened from another format keeps the edit's own figure, and a Save As of it to `.diacraft` is refused in words when it
//! does not fit.
//!
//! **A drawing of a VSDX file with a page too large for such a file** has `.diacraft` left as the type that takes it, so from the edit that makes the page so large it is judged as
//! the drawing of one ([`Judged::vsdx`], [`vsdx_page`]).

mod judgements;
mod section_rows;
mod vsdx_page;

pub(crate) use judgements::Judgements;
use judgements::{Proof, Standing};
pub(crate) use section_rows::section_rows_refusal;
use vsdx_page::{LargestPage, largest_page};

use std::cell::LazyCell;
use std::sync::Arc;

use diacraft_container::limits::{MAX_PART_BYTES, MAX_XML_NODES};
use diacraft_doc::Document;
use diacraft_sheetxml::model::{
    Broken, CodecError, OPEN_CHUNK_BYTES, OPEN_MODEL_BYTES, OPEN_POOL_BYTES, SaveCaps, SaveFigures, save_figures, save_growth, save_room_within,
};

use crate::file::{FileFormat, OpenFile};

/// **How many bytes an open is charged, at the most, for each byte of the figure's charge** ([`SaveFigures::charge`]), as measured and rounded up. The figure counts what the
/// count of memory counts, a shape, a text and a row in every place the file says them, a formula's parsed nodes and the strings a file says again. Measured
/// as the bytes a decode spends of its budget over the figure's charge: see `tests` of this module for the masters of every built-in stencil, the page duplicated, the
/// text copied and the formula of many terms. To measure again: find the least pool a [`save_check_within`] passes in, for two sizes of a drawing, and take the differences.
pub(crate) const CHARGE_PER_HELD: u64 = 4;

/// The least the charge of the figures may grow after a check before the next is made: 16 MiB, so that the checks of a large drawing are far apart. A check that
/// finds more of the pool left lets the edits grow by what that is worth ([`CHARGE_PER_HELD`]).
pub(crate) const STEP_BYTES: u64 = 16 << 20;

/// **The margin a step carries**: what a check leaves over of the open's pool, so that the edits of one step cannot take the drawing past it ([`STEP_BYTES`] at
/// [`CHARGE_PER_HELD`]: 64 MiB).
pub(crate) const MARGIN_BYTES: u64 = CHARGE_PER_HELD * STEP_BYTES;

/// **Below this nothing is checked** of the charge: 224 MiB. A drawing of this much, and one step more, is charged no more than the 960 MiB the open's pool has for the model
/// when pictures have taken the rest.
pub(crate) const THRESHOLD_BYTES: u64 = (OPEN_MODEL_BYTES - MARGIN_BYTES) / CHARGE_PER_HELD;

/// **What an open may be charged at once beyond what an edit adds**: one chunk of the streams of the sheets it shares and one of the sections ([`OPEN_CHUNK_BYTES`]). An edit that changes
/// which of equal ones is read first, as a removal may, can start one.
pub(crate) const CHUNKS_BYTES: u64 = 2 * OPEN_CHUNK_BYTES;

const _: () = assert!(CHARGE_PER_HELD * (THRESHOLD_BYTES + STEP_BYTES) <= OPEN_MODEL_BYTES, "a drawing that is not checked is one an open takes");
const _: () = assert!(MARGIN_BYTES < OPEN_POOL_BYTES, "the margin leaves a pool");

/// The figures and caps the guard works by: the constants, which a test makes small to see what is done at them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Room {
    /// What the charge of the figures may be before anything is checked.
    pub threshold: u64,
    /// The least the charge may grow after a check before the next.
    pub step: u64,
    /// What a check leaves over of the open's pool.
    pub margin: u64,
    /// What every proof leaves over for what an open may be charged at once ([`CHUNKS_BYTES`]).
    pub chunks: u64,
    /// The other caps of the save.
    pub caps: SaveCaps,
    /// The XML items and the bytes that a page of a VSDX file may have.
    pub vsdx_page: (u64, u64),
}

/// What a document is judged to be, to keep for the edit after it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Verdict {
    figures: SaveFigures,
    /// The proofs the document is within.
    standing: Standing,
    /// What is known of the largest page of the drawing of a VSDX file; `None` for the drawing of a `.diacraft` file.
    page: Option<LargestPage>,
}

/// An edit, as the guard judges it: the document it started from and the one it made.
pub(crate) struct Judged<'a> {
    pub before: &'a Arc<Document>,
    pub next: &'a Document,
    /// Whether the drawing stands on a VSDX file.
    pub vsdx: bool,
}

/// The edit is refused: the drawing it makes is one no `.diacraft` save would write.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The save's check refuses it for its size: what, in the save's words.
    TooLarge(&'static str),
    /// It passes a cap of the model.
    PastCap(Broken),
}

/// The work a judgement made, which the tests count.
#[derive(Debug, Default)]
pub(crate) struct Work {
    /// Checks of the save made.
    pub checks: u64,
    /// Drawings measured whole.
    pub walks: u64,
    /// Drawings whose pages were made as a VSDX file has them.
    pub made: u64,
}

impl Room {
    /// Whether a figure is near enough to its cap that the save is asked.
    fn near(&self, f: &SaveFigures) -> bool {
        f.charge > self.threshold || self.near_beside_charge(f)
    }

    /// Whether a figure that is not the charge is near enough to its cap that the save is asked.
    fn near_beside_charge(&self, f: &SaveFigures) -> bool {
        let c = &self.caps;
        near_cap(f.part_bytes, c.part_bytes)
            || near_cap(f.package_bytes.saturating_add(f.blob_bytes), c.package_bytes)
            || near_cap(f.items, c.items)
            || near_cap(f.part_items, c.part_items)
            || near_cap(f.child_items, c.child_items)
            || near_cap(f.document_items, c.document_items)
            || f.blob_bytes > c.blob_bytes
            || f.parts.saturating_add(f.blobs) > c.parts
    }

    /// Whether every figure that is not the charge leaves over what an edit's step may add, as a check asks of a drawing ([`Room::checked_caps`]).
    fn has_room_beside_charge(&self, f: &SaveFigures) -> bool {
        let c = &self.caps;
        let parts = f.parts.saturating_add(f.blobs);
        !(near_cap(f.part_bytes, c.part_bytes)
            || near_cap(f.package_bytes.saturating_add(f.blob_bytes), c.package_bytes)
            || near_cap(f.items, c.items)
            || near_cap(f.part_items, c.part_items)
            || near_cap(f.child_items, c.child_items)
            || near_cap(f.document_items, c.document_items)
            || near_cap(f.blob_bytes, c.blob_bytes)
            || near_cap(parts, c.parts))
    }

    /// Whether a drawing of the figures `f` is within what the edits since the proof `proof` may add.
    fn within(&self, f: &SaveFigures, proof: &Proof) -> bool {
        let (c, at) = (&self.caps, &proof.at);
        let grown = |f: u64, was: u64, by: u64| f <= was.saturating_add(by);
        // The blobs and the parts are counted exactly, so what they may add stops at the cap, and a drawing that adds none stays within.
        let added = |f: u64, was: u64, by: u64, cap: u64| f <= was.max(was.saturating_add(by).min(cap));
        grown(f.charge, at.charge, proof.step)
            && grown(f.part_bytes, at.part_bytes, spare(c.part_bytes))
            && grown(f.package_bytes.saturating_add(f.blob_bytes), at.package_bytes.saturating_add(at.blob_bytes), spare(c.package_bytes))
            && grown(f.items, at.items, spare(c.items))
            && grown(f.part_items, at.part_items, spare(c.part_items))
            && grown(f.child_items, at.child_items, spare(c.child_items))
            && grown(f.document_items, at.document_items, spare(c.document_items))
            && added(f.blob_bytes, at.blob_bytes, proof.blobs, c.blob_bytes)
            && added(f.parts.saturating_add(f.blobs), at.parts.saturating_add(at.blobs), spare(c.parts), c.parts)
    }

    /// Whether an edit that does not make the drawing larger, to one of the figures `f`, is within the proof `fits` that the drawing fits with no margin: **the growth since
    /// is what the edits copied**, which an open may charge as new where it shared it before, and no blob is added.
    fn within_fit(&self, f: &SaveFigures, fits: &Proof) -> bool {
        f.charge <= fits.at.charge.saturating_add(fits.step) && f.blob_bytes <= fits.at.blob_bytes && !self.near_beside_charge(f)
    }

    /// The proof of a check that passed with `left` of the pool beyond the margin: the edits may add as much as the margin and what is left of it hold. None when what is left does not
    /// hold what an open may be charged at once.
    fn checked(&self, at: SaveFigures, left: u64) -> Option<Proof> {
        let left = left.checked_sub(self.chunks)?;
        let blobs = left.min(spare(self.caps.blob_bytes));
        Some(Proof { at, step: self.step.max((left - blobs) / CHARGE_PER_HELD), blobs })
    }

    /// The proof that a drawing fits with `left` of the pool and no margin, for edits that do not make it larger. None when what is left does not hold what an open may be charged at
    /// once: even an edit that takes away may then be one too many, and is checked.
    fn fitting(&self, at: SaveFigures, left: u64) -> Option<Proof> {
        left.checked_sub(self.chunks).map(|left| Proof { at, step: left / CHARGE_PER_HELD, blobs: 0 })
    }

    /// What a save or an open that left `room` of the pool proves of a drawing of the figures `at`.
    fn proven(&self, at: SaveFigures, room: u64) -> Standing {
        // The margin is all that a check leaves over, what the caps hold back with it.
        let free = room.checked_sub(self.margin).filter(|_| self.has_room_beside_charge(&at)).and_then(|beyond| self.checked(at, beyond));
        Standing { free, fits: self.fitting(at, room.saturating_sub(self.caps.held_back)) }
    }

    /// The caps a check is made within: what the edits of a step may add is left over.
    fn checked_caps(&self) -> SaveCaps {
        let c = self.caps;
        let less = |cap: u64| cap - spare(cap);
        SaveCaps {
            held_back: self.margin,
            part_bytes: less(c.part_bytes),
            package_bytes: less(c.package_bytes),
            items: less(c.items),
            part_items: less(c.part_items),
            child_items: less(c.child_items),
            document_items: less(c.document_items),
            ..c
        }
    }
}

impl Default for Room {
    fn default() -> Room {
        Room {
            threshold: THRESHOLD_BYTES,
            step: STEP_BYTES,
            margin: MARGIN_BYTES,
            chunks: CHUNKS_BYTES,
            caps: SaveCaps::open(),
            vsdx_page: (MAX_XML_NODES as u64, MAX_PART_BYTES),
        }
    }
}

/// What is left of a cap that is no pool: an eighth of it, which the figure may grow by after a check.
fn spare(cap: u64) -> u64 {
    cap / 8
}

fn near_cap(figure: u64, cap: u64) -> bool {
    figure > cap - spare(cap)
}

/// Whether a drawing of the figures `f` is one an open takes, as far as they say: none of them is near its cap. A drawing that is not may still be one, which the save's own check says.
pub(crate) fn fits_an_open(f: &SaveFigures) -> bool {
    f.broken.is_none() && !Room::default().near(f)
}

/// The edit that made `next` from `before`, for the guard to judge, by what a Save of a drawing that stands on `source` writes: a `.diacraft` file for a new drawing, which has no file, for one
/// made from a template and for a `.diacraft` file; a VSDX file for one of those. `None` for the other formats, whose drawings the guard does not judge.
pub(crate) fn to_judge<'a>(source: Option<&OpenFile>, before: &'a Arc<Document>, next: &'a Document) -> Option<Judged<'a>> {
    match source.and_then(OpenFile::format) {
        None | Some(FileFormat::Diacraft) => Some(Judged { before, next, vsdx: false }),
        Some(FileFormat::Vsdx) => Some(Judged { before, next, vsdx: true }),
        Some(_) => None,
    }
}

/// The words of a refused edit of the drawing of a VSDX file (`vsdx`) or of a `.diacraft` file.
pub(crate) fn refusal_words(refused: Refused, vsdx: bool) -> String {
    match (refused, vsdx) {
        (Refused::TooLarge(what), false) => format!(
            "the edit was not made, because the drawing would be too large to save as a DiaCraft file ({what}). Save the drawing as a .vsdx file, or split it into smaller \
             drawings. Nothing was changed"
        ),
        (Refused::TooLarge(what), true) => format!(
            "the edit was not made, because the page would be too large for a .vsdx file, and the drawing too large to save as a DiaCraft file ({what}). Put some of the shapes on \
             another page. Nothing was changed"
        ),
        (Refused::PastCap((what, most)), false) => {
            format!("the edit was not made, because a DiaCraft file holds at most {most} {what}. Nothing was changed")
        }
        (Refused::PastCap((what, most)), true) => format!(
            "the edit was not made, because the page would be too large for a .vsdx file, and a DiaCraft file holds at most {most} {what}. Nothing was changed"
        ),
    }
}

/// **Whether a save has the memory it needs beside what the process holds**: `now` is what the process holds before the edit, `after` what it holds
/// once the edit is made, both as a save asks [`diacraft_native::Limits::for_save`]. The figure is the process's own ledger ([`crate::memory::held`]), which says what every other
/// open drawing, a stencil and this drawing's file hold, so that nothing of another drawing is walked. **An edit that takes a drawing a save has the room for to one it has not is
/// refused**, in the save's words, as the check of the guard refuses the edit that takes a drawing a save writes to one it does not. A drawing that has no room already is let be edited
/// (the count of the drawing moves by what an edit copies, and the step of the history that keeps what the edit started from is that, so that a count that is more is not a larger
/// drawing; the figure of the count still holds it), and the save says what it needs. **A drawing whose save writes a VSDX file is not asked** (`verdict`): that save has another need.
pub(crate) fn room_to_save(verdict: &Verdict, now: u64, after: u64) -> Result<(), Refused> {
    if after <= now || matches!(verdict.page, Some(LargestPage::Within(..))) {
        return Ok(());
    }
    // What it refuses for another reason is not this guard's: the save says it.
    match (diacraft_native::Limits::for_save(now), diacraft_native::Limits::for_save(after)) {
        (Ok(_), Err(diacraft_native::NativeError::TooLarge(what))) => Err(Refused::TooLarge(what)),
        _ => Ok(()),
    }
}

/// What the guard says of an edit: what to keep of the document it made, or the refusal. `enlarges` says whether the edit makes the drawing larger, and is asked only when the drawing
/// is past what a proof lets it grow by.
pub(crate) fn judge(
    room: Room,
    memory: &Judgements,
    edit: &Judged<'_>,
    enlarges: impl FnOnce() -> bool,
    work: &mut Work,
) -> Result<Verdict, Refused> {
    if !edit.vsdx {
        return judge_own(room, memory, edit, enlarges, work);
    }
    match largest_page(room, memory, edit, work) {
        (figures, page @ LargestPage::Within(..)) => Ok(Verdict { figures, standing: Standing::default(), page: Some(page) }),
        // The proofs count what the edits copied from the figures they were kept with, so these are the judgement's own.
        (_, page @ LargestPage::TooLarge(..)) => judge_own(room, memory, edit, enlarges, work).map(|verdict| Verdict { page: Some(page), ..verdict }),
    }
}

/// [`judge`] for a drawing whose save writes a `.diacraft` file.
fn judge_own(room: Room, memory: &Judgements, edit: &Judged<'_>, enlarges: impl FnOnce() -> bool, work: &mut Work) -> Result<Verdict, Refused> {
    let enlarged = LazyCell::new(enlarges);
    let base = before_it(room, memory, edit.before, work);
    if let Some(base) = base {
        let growth = save_growth(edit.before, edit.next);
        // A cap of the model that what the edit made passes is the edit's, unless the drawing before was past one.
        if let (Some(broken), None) = (growth.broken, base.figures.broken) {
            return Err(Refused::PastCap(broken));
        }
        let bound = base.figures.after(&growth);
        if stands(room, &base.standing, &bound, || *enlarged) {
            return Ok(Verdict { figures: bound, standing: base.standing, page: None });
        }
    }
    let figures = walk(edit.next, work);
    if let Some(broken) = figures.broken
        && base.map_or_else(|| walk(edit.before, work).broken, |b| b.figures.broken).is_none()
    {
        return Err(Refused::PastCap(broken));
    }
    if !room.near(&figures) {
        // What the edits copied since a proof is lost with the figures that counted it, and so is the proof: a drawing that comes near again is checked.
        return Ok(Verdict { figures, standing: Standing::default(), page: None });
    }
    check(room, figures, edit, &enlarged, work)
}

/// Whether an edit that takes the drawing to the figures `bound` is within a proof it stands on. `enlarges` is asked only of a drawing that stands on a proof with no margin.
fn stands(room: Room, standing: &Standing, bound: &SaveFigures, enlarges: impl FnOnce() -> bool) -> bool {
    !room.near(bound)
        || standing.free.is_some_and(|proof| room.within(bound, &proof))
        || standing.fits.is_some_and(|proof| room.within_fit(bound, &proof)) && !enlarges()
}

/// What is known of the document `before` that an edit starts from: what was kept when it was judged, and, for one that a save wrote or an open read, what that proves.
fn before_it(room: Room, memory: &Judgements, before: &Arc<Document>, work: &mut Work) -> Option<Verdict> {
    let known = memory.known(before);
    let Some(left) = memory.proved_room(before) else { return known };
    let figures = memory.figures(before).unwrap_or_else(|| walk(before, work));
    let mut standing = room.proven(figures, left);
    standing.free = standing.free.or_else(|| known.and_then(|verdict| verdict.standing.free));
    Some(Verdict { figures, standing, page: None })
}

/// The figures of `doc`, walked whole.
fn walk(doc: &Document, work: &mut Work) -> SaveFigures {
    work.walks = work.walks.saturating_add(1);
    save_figures(doc)
}

/// What the save's check says of the edit, whose drawing of the figures `figures` is near a cap: a new proof, or the refusal.
fn check(
    room: Room,
    figures: SaveFigures,
    edit: &Judged<'_>,
    enlarged: &LazyCell<bool, impl FnOnce() -> bool>,
    work: &mut Work,
) -> Result<Verdict, Refused> {
    // What is left of the pool when the check, within `caps`, takes `doc`, and what it says when it refuses `doc` for its size. What it refuses for another reason is not this guard's:
    // the save says it, and it proves nothing left.
    let mut asked = |doc: &Document, caps: &SaveCaps| {
        work.checks = work.checks.saturating_add(1);
        match save_room_within(doc, caps) {
            Ok(left) => Ok(left),
            Err(CodecError::Limit { what, .. }) => Err(what),
            Err(_) => Ok(0),
        }
    };
    let within = match asked(edit.next, &room.checked_caps()) {
        Ok(left) => {
            // Past the margin that the check held back, the drawing fits with all the rest of the pool.
            let fits = room.fitting(figures, left.saturating_add(room.margin).saturating_sub(room.caps.held_back));
            return Ok(Verdict { figures, standing: Standing { free: room.checked(figures, left), fits }, page: None });
        }
        Err(within) => within,
    };
    // Within what is left over, or past the save. An edit that does not make the drawing larger is made, unless it is the one that takes a drawing a save writes to one it does not.
    if **enlarged {
        return Err(Refused::TooLarge(within));
    }
    match asked(edit.next, &room.caps) {
        Ok(left) => Ok(Verdict { figures, standing: Standing { free: None, fits: room.fitting(figures, left) }, page: None }),
        Err(what) if asked(edit.before, &room.caps).is_ok() => Err(Refused::TooLarge(what)),
        Err(_) => Ok(Verdict { figures, standing: Standing::default(), page: None }),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/saveable/tests.rs"]
mod tests;
