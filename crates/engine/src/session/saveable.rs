//! **A drawing an edit allows can be saved as a `.diacraft` file** (`docs/diacraft-format.md` 6.4, "A drawing that Save writes as a `.diacraft`
//! file").
//!
//! The count that guards an edit ([`held`](super::held)) allows 1.5 GiB of model, but a `.diacraft` save is held to what the open of its file is
//! charged: a smaller pool (960 MiB of model, 1,344 MiB with no pictures), the pictures and parts it keeps, the bytes and items of a part, a package
//! and a shape, and the model's caps. No cheap figure says what a save refuses, and a copy of the decoder's prices would drift from them: **the edit
//! is judged by the save's own check** ([`save_check_within`]). Cheap figures of the drawing ([`save_figures`], never under what the save makes:
//! [`save_growth`]) say when: past [`THRESHOLD_BYTES`] of charge or near another cap, with [`MARGIN_BYTES`] of the open's pool kept, and again after
//! [`STEP_BYTES`] more. The caps of the model are read off what the edit made, with no check. A drawing opened from another format keeps the edit's
//! own figure, and a Save As of it to `.diacraft` is refused in words when it does not fit.

mod judgements;

pub(crate) use judgements::Judgements;

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_sheetxml::model::{
    Broken, CodecError, OPEN_MODEL_BYTES, OPEN_POOL_BYTES, SaveCaps, SaveFigures, save_check_within, save_figures, save_growth,
};

use crate::file::{FileFormat, OpenFile};

/// **How many bytes an open is charged, at the most, for each byte of the figure's charge** ([`SaveFigures::charge`]), as measured and rounded up. The figure counts what the
/// count of memory counts, a shape, a text and a row in every place the file says them, a formula's parsed nodes and the strings a file says again. Measured
/// as the bytes a decode spends of its budget over the figure's charge: see `tests` of this module for the masters of every built-in stencil, the page duplicated, the
/// text copied and the formula of many terms. To measure again: find the least pool a [`save_check_within`] passes in, for two sizes of a drawing, and take the differences.
pub(crate) const CHARGE_PER_HELD: u64 = 4;

/// What the charge of the figures may grow after a check before the next is made: 16 MiB, so that the checks of a large drawing are far apart.
pub(crate) const STEP_BYTES: u64 = 16 << 20;

/// **The margin a step carries**: what a check leaves over of the open's pool, so that the edits of one step cannot take the drawing past it ([`STEP_BYTES`] at
/// [`CHARGE_PER_HELD`]: 64 MiB).
pub(crate) const MARGIN_BYTES: u64 = CHARGE_PER_HELD * STEP_BYTES;

/// **Below this nothing is checked** of the charge: 224 MiB. A drawing of this much, and one step more, is charged no more than the 960 MiB the open's pool has for the model
/// when pictures have taken the rest.
pub(crate) const THRESHOLD_BYTES: u64 = (OPEN_MODEL_BYTES - MARGIN_BYTES) / CHARGE_PER_HELD;

const _: () = assert!(CHARGE_PER_HELD * (THRESHOLD_BYTES + STEP_BYTES) <= OPEN_MODEL_BYTES, "a drawing that is not checked is one an open takes");
const _: () = assert!(MARGIN_BYTES < OPEN_POOL_BYTES, "the margin leaves a pool");

/// The figures and caps the guard works by: the constants, which a test makes small to see what is done at them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Room {
    /// What the charge of the figures may be before anything is checked.
    pub threshold: u64,
    /// What the charge may grow after a check before the next.
    pub step: u64,
    /// What a check leaves over of the open's pool.
    pub margin: u64,
    /// The other caps of the save.
    pub caps: SaveCaps,
}

/// What a document is judged to be, to keep for the edit after it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Verdict {
    figures: SaveFigures,
    /// The figures of the drawing the last check was made of, whose steps the edit's document is within.
    checked: Option<SaveFigures>,
}

/// An edit, as the guard judges it: the document it started from and the one it made.
pub(crate) struct Judged<'a> {
    pub before: &'a Arc<Document>,
    pub next: &'a Document,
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
}

impl Room {
    /// Whether a figure is near enough to its cap that the save is asked.
    fn near(&self, f: &SaveFigures) -> bool {
        let c = &self.caps;
        f.charge > self.threshold
            || near_cap(f.part_bytes, c.part_bytes)
            || near_cap(f.package_bytes.saturating_add(f.blob_bytes), c.package_bytes)
            || near_cap(f.items, c.items)
            || near_cap(f.part_items, c.part_items)
            || near_cap(f.child_items, c.child_items)
            || near_cap(f.document_items, c.document_items)
            || f.blob_bytes > c.blob_bytes
            || f.parts.saturating_add(f.blobs) > c.parts
    }

    /// Whether a drawing of the figures `f` is within what the edits since a check of one of the figures `checked` may add.
    fn within(&self, f: &SaveFigures, checked: &SaveFigures) -> bool {
        let c = &self.caps;
        let grown = |f: u64, was: u64, by: u64| f <= was.saturating_add(by);
        grown(f.charge, checked.charge, self.step)
            && grown(f.part_bytes, checked.part_bytes, spare(c.part_bytes))
            && grown(f.package_bytes.saturating_add(f.blob_bytes), checked.package_bytes.saturating_add(checked.blob_bytes), spare(c.package_bytes))
            && grown(f.items, checked.items, spare(c.items))
            && grown(f.part_items, checked.part_items, spare(c.part_items))
            && grown(f.child_items, checked.child_items, spare(c.child_items))
            && grown(f.document_items, checked.document_items, spare(c.document_items))
            && f.blob_bytes <= checked.blob_bytes
            && f.parts.saturating_add(f.blobs) <= checked.parts.saturating_add(checked.blobs)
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
        Room { threshold: THRESHOLD_BYTES, step: STEP_BYTES, margin: MARGIN_BYTES, caps: SaveCaps::open() }
    }
}

/// What is left of a cap that is no pool: an eighth of it, which the figure may grow by after a check.
fn spare(cap: u64) -> u64 {
    cap / 8
}

fn near_cap(figure: u64, cap: u64) -> bool {
    figure > cap - spare(cap)
}

/// Whether a Save of a drawing that stands on `source` writes a `.diacraft` file: a new drawing, which has no file, or one made from a template, and a `.diacraft` file.
pub(crate) fn saves_as_diacraft(source: Option<&OpenFile>) -> bool {
    matches!(source.and_then(OpenFile::format), None | Some(FileFormat::Diacraft))
}

/// **Whether a save has the memory it needs beside what the process holds**: `now` is what the process holds before the edit, `after` what it holds
/// once the edit is made, both as a save asks [`diacraft_native::Limits::for_save`]. The figure is the process's own ledger ([`crate::memory::held`]), which says what every other
/// open drawing, a stencil and this drawing's file hold, so that nothing of another drawing is walked. **An edit that takes a drawing a save has the room for to one it has not is
/// refused**, in the save's words, as the check of the guard refuses the edit that takes a drawing a save writes to one it does not. A drawing that has no room already is let be edited
/// (the count of the drawing moves by what an edit copies, and the step of the history that keeps what the edit started from is that, so that a count that is more is not a larger
/// drawing; the figure of the count still holds it), and the save says what it needs.
pub(crate) fn room_to_save(now: u64, after: u64) -> Result<(), Refused> {
    if after <= now {
        return Ok(());
    }
    // What it refuses for another reason is not this guard's: the save says it.
    match (diacraft_native::Limits::for_save(now), diacraft_native::Limits::for_save(after)) {
        (Ok(_), Err(diacraft_native::NativeError::TooLarge(what))) => Err(Refused::TooLarge(what)),
        _ => Ok(()),
    }
}

/// What the guard says of an edit: what to keep of the document it made, or the refusal. `enlarges` says whether the edit makes the drawing larger, and is asked only when a check has
/// failed.
pub(crate) fn judge(
    room: Room,
    memory: &Judgements,
    edit: &Judged<'_>,
    enlarges: impl FnOnce() -> bool,
    work: &mut Work,
) -> Result<Verdict, Refused> {
    let base = memory.figures(edit.before);
    let chain = memory.checked(edit.before);
    let mut whole = |doc: &Document| {
        work.walks = work.walks.saturating_add(1);
        save_figures(doc)
    };
    let kept = |figures: SaveFigures| Ok(Verdict { figures, checked: chain });
    if let Some(base) = base {
        let growth = save_growth(edit.before, edit.next);
        // A cap of the model that what the edit made passes is the edit's, unless the drawing before was past one.
        if let (Some(broken), None) = (growth.broken, base.broken) {
            return Err(Refused::PastCap(broken));
        }
        let bound = base.after(&growth);
        if !room.near(&bound) || chain.is_some_and(|checked| room.within(&bound, &checked)) {
            return kept(bound);
        }
    }
    let figures = whole(edit.next);
    if let Some(broken) = figures.broken
        && base.map_or_else(|| whole(edit.before).broken, |b| b.broken).is_none()
    {
        return Err(Refused::PastCap(broken));
    }
    if !room.near(&figures) || chain.is_some_and(|checked| room.within(&figures, &checked)) {
        return kept(figures);
    }
    // Whether the check, within `caps`, refuses `doc` for its size, and what it says. What it refuses for another reason is not this guard's: the save says it.
    let mut refused = |doc: &Document, caps: &SaveCaps| {
        work.checks = work.checks.saturating_add(1);
        match save_check_within(doc, caps) {
            Err(CodecError::Limit { what, .. }) => Some(what),
            _ => None,
        }
    };
    let Some(within) = refused(edit.next, &room.checked_caps()) else {
        return Ok(Verdict { figures, checked: Some(figures) });
    };
    // Within what is left over, or past the save. An edit that does not make the drawing larger is made, unless it is the one that takes a drawing a save writes to one it does not.
    if enlarges() {
        return Err(Refused::TooLarge(within));
    }
    if let Some(what) = refused(edit.next, &room.caps)
        && refused(edit.before, &room.caps).is_none()
    {
        return Err(Refused::TooLarge(what));
    }
    Ok(Verdict { figures, checked: None })
}
