//! **The room a save of a VSDX file needs**, and what a save lets go of to have it: the undo and redo steps, and then every other document but the drawing, which is then written whole.

use std::path::Path;

use diacraft_doc::Document;
use diacraft_sheetxml::model::{ADDRESS_SPACE_BYTES, SaveFigures, grown, held_by_part, save_figures};
use serde_json::Value;

use super::ways::{PAGE_BYTES, PAGE_ITEMS};
use super::{SaveAsk, make, ways};
use crate::Session;
use crate::cmd::file::Made;
use crate::error::{NotMade, Result, failed};
use crate::file::{FileFormat, OpenFile};
use crate::session::let_go::LetGo;

/// What the process holds beside every model and file a save counts ([`check_save_peak`]).
const PROCESS_BYTES: u64 = 150 << 20;

/// What the tree of a page costs for each XML item while the page is read, with the [`TREE_ITEM_TEXT`] bytes of text that an item of a drawing has at the most: about 140 bytes for every tree a drawing
/// is. A page of long texts holds the rest of them besides.
const TREE_ITEM_BYTES: u64 = 150;
const TREE_ITEM_TEXT: u64 = 40;

/// What the answer says of a save that let go of the undo and redo steps.
const STEPS_GONE: &str = "to have the room to save, the undo and redo steps were let go of: what was done before this save cannot be undone";

/// What a refused preview of a save says of the save itself, which is made.
const SAVE_HAS_ROOM: &str = "there is no room to check this beside the undo and redo steps; a save has the room, because it lets go of them";

/// What a save holds beside what the session holds, in bytes by the engine's count.
#[derive(Clone, Copy, Debug)]
pub(super) struct Needs {
    /// Where the file reads as the drawing: the copy the writer is given, the parts of the file as text, and the drawing's largest page twice, as a tree and as a model.
    pub least: u64,
    /// Where no shape of the file is one of the drawing's: the whole drawing in the place of its largest page.
    pub most: u64,
}

/// The room a save has ([`save_peak`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Room {
    /// What it holds beside what the session holds.
    pub beside: u64,
    /// What is left of the most it may hold.
    pub spare: u64,
}

impl Needs {
    /// What a save of `doc`, whose figures are `figures`, needs in a session that holds `drawing`.
    pub(super) fn of(drawing: &Document, doc: &Document, figures: &SaveFigures) -> Needs {
        let copy = if std::ptr::eq(drawing, doc) { 0 } else { grown(drawing, doc, u64::MAX).bytes };
        // (A page past what a file of this type may have is the writer's to refuse, in words of its own, before it makes more of it than that.)
        let (page_items, page_bytes) = (figures.part_items.min(PAGE_ITEMS), figures.part_bytes.min(PAGE_BYTES));
        let parts = figures.package_bytes.saturating_sub(figures.part_bytes).saturating_add(page_bytes);
        let long_texts = page_bytes.saturating_sub(page_items.saturating_mul(TREE_ITEM_TEXT));
        let tree = page_items.saturating_mul(TREE_ITEM_BYTES).saturating_add(long_texts);
        let held = held_by_part(doc);
        let beside = copy.saturating_add(parts).saturating_add(tree);
        Needs { least: beside.saturating_add(held.but_shapes).saturating_add(held.largest), most: beside.saturating_add(held.whole) }
    }

    /// [`Needs::of`] the drawing `drawing` holds, for the save of `doc`.
    pub(super) fn to_write(drawing: &Document, doc: &Document) -> Needs {
        Needs::of(drawing, doc, &save_figures(doc))
    }
}

/// **A save made and written**: the file made in memory ([`make`]) and committed. When there is no room for it beside what the session holds, the session lets go of the undo and redo steps, or of
/// every document but the drawing, and the file is made again; the answer's first warnings say so. **A save that has no room for the drawing alone is refused, and nothing is let go of**: the
/// refusal names a type of file that takes the drawing ([`ways`]). One that is refused for another reason after it let go of the steps leaves the drawing as it was, without them.
pub(in crate::cmd::file) fn save(s: &mut Session, cmd: &str, path: &Path, ask: SaveAsk) -> Result<Value> {
    let not = match make(s, cmd, path, ask) {
        Ok(made) => return made.commit(s, cmd),
        Err(not) => not,
    };
    let Some(what) = lets_go(s, &not) else { return Err(ways::named_first(s, path, ask, not)) };
    let steps = s.history().is_some_and(|history| history.undo_len() > 0 || history.redo_len() > 0);
    s.let_go(what);
    let mut made = make(s, cmd, path, ask).map_err(|not| ways::named_first(s, path, ask, not))?;
    if steps {
        made.say_first(STEPS_GONE);
    }
    made.commit(s, cmd)
}

/// **The first half of a save alone** ([`make`]), for `file.check_compatibility`, which changes nothing in the session. It fails as the save would, and where a save would let go of something to have
/// its room, the words say that the save has it.
pub(in crate::cmd::file) fn make_save(s: &Session, cmd: &str, path: &Path, ask: SaveAsk) -> Result<Made> {
    make(s, cmd, path, ask).map_err(|not| match lets_go(s, &not) {
        Some(_) => failed(cmd, SAVE_HAS_ROOM),
        None => ways::named_first(s, path, ask, not),
    })
}

/// The least that the session lets go of for the save `not` to have its room; `None` for one refused for another reason, and for one that would have no room for the drawing alone.
fn lets_go(s: &Session, not: &NotMade) -> Option<LetGo> {
    match not {
        NotMade::NoRoom { beside, .. } => makes_room(s, *beside),
        NotMade::TooLarge(_) | NotMade::Refused(_) => None,
    }
}

/// The least that `s` lets go of for a save that holds `beside` bytes beside it to have its room, or `None` when it would have none for the drawing alone. **A stencil keeps the document its file holds**,
/// which ending its editing goes back to, and so does a drawing that stands on an `.odg`, whose package data is judged by it.
pub(super) fn makes_room(s: &Session, beside: u64) -> Option<LetGo> {
    let only_steps = s.is_stencil() || s.source().and_then(OpenFile::format) == Some(FileFormat::Odg);
    [LetGo::Steps, LetGo::AllButTheDrawing]
        .into_iter()
        .filter(|what| *what == LetGo::Steps || !only_steps)
        .find(|what| save_peak(s.held_without(*what), beside).is_ok())
}

/// The most a save may hold: the address space less its sixty-fourth.
fn most() -> u64 {
    let space = crate::tally::io::space_override().unwrap_or(ADDRESS_SPACE_BYTES);
    space - space / 64
}

/// The arithmetic of [`check_save_peak`] for a session that holds `held` bytes and a save that holds `beside` more: the room there is, or, for a peak past what a save may hold, that peak.
pub(crate) fn save_peak(held: u64, beside: u64) -> std::result::Result<Room, u64> {
    let beside = beside.saturating_add(PROCESS_BYTES);
    let peak = held.saturating_add(beside);
    most().checked_sub(peak).map(|spare| Room { beside, spare }).ok_or(peak)
}

/// **The peak of a save of a `.vsdx`**: the writer makes the file and **reads it back to check it**, a page at a time, and puts the drawing's own shapes in the place of the equal ones as soon as a page is
/// read ([`diacraft_vsdx::WriteOptions::check_room`]). So the save holds what the session holds and, beside it, what [`Needs`] says. A drawing whose peak would pass the address space (less its
/// sixty-fourth, 2,883 MiB) is refused **before anything is made**, in words, and not left to abort the process; so is a file whose pages say otherwise than the drawing by more than the room
/// there is, once it is made. **Gives what the save holds beside what the session holds**, beside which the threads of the save are held to the address space where the process has a limit
/// ([`crate::threads::save_threads_within`]: a drawing near the edge of what a save may hold is saved on one thread), and what is left.
pub(super) fn check_save_peak(cmd: &str, s: &Session, needs: Needs) -> std::result::Result<Room, NotMade> {
    let held = s.model_held().unwrap_or(0);
    save_peak(held, needs.least).map_err(|peak| NotMade::NoRoom {
        beside: needs.least,
        refusal: failed(
            cmd,
            format!(
                "the drawing could not be saved: the save reads the file it makes back to check it, which holds a second copy of the largest page beside the drawing (the drawing and its undo steps are {} MiB of \
                 model, and the save would hold about {} MiB, more than the {} MiB a save may hold); remove shapes or pages, or save the drawing in parts",
                held >> 20,
                peak >> 20,
                most() >> 20
            ),
        ),
    })
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/cmd/file/save_plan/room/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/file/save_plan/room/tests.rs"]
mod tests;
