//! What the engine's tests use to put side documents in a session before a command makes them: a stencil open for editing and a master window.
//!
//! Each function takes and gives documents by their ids as `document.list` says them (`stencil:file-1`, `master:1`).

#[path = "test_support/actions.rs"]
pub mod actions;
#[path = "test_support/catalogue_shipped.rs"]
pub mod catalogue_shipped;
#[path = "test_support/catalogue_work.rs"]
pub mod catalogue_work;
#[path = "test_support/follow.rs"]
pub mod follow;
#[path = "test_support/scale.rs"]
pub mod scale;
#[path = "test_support/synthetic.rs"]
pub mod synthetic;

use crate::Session;
use crate::error::{Result, bad, failed};
use crate::session::{DocId, SideKind, SideSpec, State};
use diacraft_doc::Document;
use diacraft_sheetxml::model::{CodecError, SaveCaps, save_check_within};

const CMD: &str = "test_support";

/// The id a text names, refused in words when it names none.
fn parsed(id: &str) -> Result<DocId> {
    DocId::parse(id).map_err(|why| bad(CMD, why))
}

/// Whether the save's check takes `doc` with `held_back` bytes of the model's pool left over.
pub fn save_check(doc: &Document, held_back: u64) -> std::result::Result<(), CodecError> {
    save_check_within(doc, &SaveCaps { held_back, ..SaveCaps::open() })
}

/// Opens `doc` as the stencil `id` for editing, parked: the drawing stays active. → the document's id.
pub fn add_side_stencil(session: &mut Session, id: &str, title: &str, doc: Document) -> Result<String> {
    let spec = SideSpec { kind: SideKind::Stencil { id: id.to_owned() }, title: title.to_owned(), state: State::fresh(doc.into()) };
    session.add_side(CMD, spec).map(|id| id.to_string())
}

/// Opens `doc` as a master window of the master `master` of the document `owner`, parked. → the window's id.
pub fn add_side_master(session: &mut Session, owner: &str, master: u32, title: &str, doc: Document) -> Result<String> {
    let owner = parsed(owner)?;
    let spec = SideSpec { kind: SideKind::Master { owner, master }, title: title.to_owned(), state: State::fresh(doc.into()) };
    session.add_side(CMD, spec).map(|id| id.to_string())
}

/// Closes the side document `id`, as the commands that close one do, and lets go of what it held.
pub fn close_side(session: &mut Session, id: &str) -> Result<()> {
    let id = parsed(id)?;
    session.side_take(CMD, &id).map(drop)
}

/// The document `id` holds now, parked or active.
pub fn side_document(session: &Session, id: &str) -> Option<Document> {
    session.document_of(&DocId::parse(id).ok()?).map(|doc| Document::clone(&doc))
}

/// How many undo steps the document `id` has.
pub fn side_undo_steps(session: &Session, id: &str) -> Option<usize> {
    session.history_of(&DocId::parse(id).ok()?).map(|history| history.undo_len())
}

/// What the document `id` counts of the model, as the session adds it to its hold.
pub fn side_held(session: &Session, id: &str) -> Option<u64> {
    session.held_of(&DocId::parse(id).ok()?)
}

/// The id of the active document.
pub fn active_id(session: &Session) -> String {
    session.active_document().to_string()
}

/// Whether `id` is open, as a parked document or the active one.
pub fn is_open(session: &Session, id: &str) -> Result<bool> {
    let id = DocId::parse(id).map_err(|why| failed(CMD, why))?;
    Ok(session.side_is_open(&id))
}

/// Lowers what one Update of a master window may change: the most instances it reaches and the most members it adds and takes away. The design's caps (100,000 and 1,000,000) are out of
/// reach of a test, and what a refusal at them says is held to a lower figure.
pub fn set_master_update_caps(session: &mut Session, instances: usize, member_changes: usize) {
    session.set_master_update_caps(crate::master_window::UpdateCaps { instances, member_changes });
}

/// Whether a drop of the built-in master `id` builds more than the master draws: a calendar's cells, a Gantt chart's parts. A test that holds a master's tile to what a drop
/// draws on the page passes them over, as it passes over the Swimlane's structure.
pub fn builds_on_drop(id: &str) -> bool {
    matches!(crate::solutions::schedule::calendar::Kind::of(id), Some(kind) if !matches!(kind, crate::solutions::schedule::calendar::Kind::Appointment | crate::solutions::schedule::calendar::Kind::Event))
        || id == "gantt.gantt-chart-frame"
        // A wireframe bar or list fills itself with its items, a task list with its tasks, and UML Class, Interface and Enumeration
        // and Crow's Foot's entities make their items.
        || crate::stencil::hooks::fills_on_drop(id)
}
