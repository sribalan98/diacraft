//! The spelling check of a drawing, as the engine runs it (design `2026-11-26-language-proofing-design.md` 7 and 8).
//!
//! The text of a shape is read into paragraphs and spans of language (`shape_text`), checked by `diacraft-proof` with the person's options and words and kept (`cache`);
//! the walk visits the shapes in reading order (`scope`, `walk`); the edits write the text as typing does (`edits`). [`Proofing`] is what a session holds for it, and the
//! person's lists change through `dictionaries`; the dictionaries a person adds are copied by `install`, or given as bytes where there is no folder (`visit`).

mod cache;
mod dictionaries;
mod editor;
mod edits;
mod ignore;
mod install;
mod passed;
mod scope;
mod shape_text;
mod state;
mod visit;
mod walk;

/// When an editor's check reads a dictionary that is not ready: on a thread of its own (a window) or in the call itself (a test).
pub use diacraft_proof::Load as DictionaryLoad;
pub use diacraft_proof::{English, installed_packs_dir};
pub use dictionaries::Changed;
pub use editor::{EditorCheck, EditorFinding, LIVE_CHECK_BYTES};
pub use edits::{Aim, Replaced};
pub use state::{Counts, ProfileSink, Proofing, ProofingSetup};
pub use walk::{Ask, Found, MAX_SHAPES_PER_CALL, MAX_WALK_BYTES, MIN_WALK_BYTES, Position, Walked};

pub(crate) use edits::{Watch, change, change_all, delete, delete_all};
pub(crate) use install::{install, remove_pair};
pub(crate) use passed::Place;
pub(crate) use scope::Reading;
pub(crate) use shape_text::{from_spans, read as read_shape_text};
pub(crate) use walk::DEFAULT_WALK_BYTES;
pub(crate) use walk::MAX_FINDINGS;
pub(crate) use walk::{Within, collect, next};
