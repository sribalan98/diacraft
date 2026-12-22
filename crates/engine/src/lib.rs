//! The DiaCraft engine façade.
//!
//! Every user-visible action is a command with a stable id and JSON params. The window, the control channel, the CLI and the MCP server all go
//! through [`Session::execute`], so they cannot disagree. A [`Session`] holds the open document, its undo [`History`] and a journal of what ran; a
//! command that fails or panics leaves all of it as it was ([`guard`]).
//!
//! The document is the ShapeSheet model (`diacraft_doc`), and every edit is a cell write that can be undone. The commands make, format, arrange, set
//! up, snap, theme, combine, print, export, open and save drawings, stencils and templates ([`cmd`], [`draw`], [`snap`], [`theme`], [`mod@print`],
//! [`stencil`], [`template`]). A file is read and saved in three formats, by what its bytes say: the VSDX types ([`mod@file`]), the OpenDocument
//! drawing ([`odgfile`]) and DiaCraft's own `.diacraft` ([`nativefile`]), and the process holds every read to one budget of memory ([`memory`]).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "test numbers are small"))]

pub mod build_info;
pub mod cmd;
pub mod diff;
pub mod draw;
pub mod error;
pub mod formatting;
pub mod measure;
pub mod sheetview;
pub mod snap;
pub mod stencil;
pub mod template;
pub mod theme;
pub mod threads;
pub mod validate;
pub mod view;

mod execute_args;
#[cfg(not(test))]
#[path = "fault/fault.rs"]
mod fault;
mod io;
mod json_object;
mod language;
mod master_window;
mod session;
mod solutions;
#[cfg(not(test))]
#[path = "tally/tally.rs"]
mod tally;
#[cfg(not(any(test, feature = "test-support")))]
#[path = "test_support/test_support.rs"]
mod test_support;
mod text;
mod units;
#[cfg(not(any(test, kani)))]
#[path = "visits/visits.rs"]
mod visits;

pub use diacraft_data as data;
pub use formatting::line_styles;
pub use io::across;
pub use io::check;
pub use io::disk::file;
pub use io::disk::file_access;
pub use io::disk::memfs;
pub use io::disk::memory;
#[cfg(not(target_arch = "wasm32"))]
pub use io::disk::recovery;
pub use io::export::presentation;
pub use io::export::print;
pub use io::export::webpage;
pub use io::external;
pub use io::formats::bpmnfile;
pub use io::formats::dotfile;
pub use io::formats::drawiofile;
pub use io::formats::graphmlfile;
pub use io::formats::legacyxmlfile;
pub use io::formats::mermaidfile;
pub use io::formats::nativefile;
pub use io::formats::odgfile;
pub use io::formats::svgfile;
pub use io::import;
pub use io::import::org_import;
pub use language::proof;
pub use session::guard;
pub use session::history;
pub use session::journal;
pub use session::undo_label;
pub use solutions::report;
pub use solutions::schedule;
pub use stencil::families::drawn::iconset;
pub use template::sample;
pub use template::startup_wizard;
pub use units::data_units;
pub use units::lengths;

pub use cmd::{Arrived, CommandInfo, CommandSpec, Enabled, MAX_BATCH_STEPS, Run, command_specs, find_command, param_keys};
pub use diacraft_doc as doc;
/// The shapes format of the clipboard and its names on each system, for a window's host to offer it by.
pub use diacraft_native::fragment as native_fragment;
/// The person's settings: `config.toml`, the dictionaries and the AutoCorrect lists, one [`Profile`](diacraft_prefs::Profile) for the window, the command line and
/// the MCP server (the crate `diacraft-prefs`, below the engine, so that its hostile-input parts are fuzzed on their own).
pub use diacraft_prefs as prefs;
pub use draw::data_linking::{data_cell_number, data_cell_shown, graphic_after_link};
pub use drop_kind::{DropKind, drop_kind};
pub use error::{EngineError, OpenProblem, Result};
pub use execute_args::{ParamWords, execute_args, only_keys};
pub use history::History;
pub use journal::{JOURNAL_LIMIT, JOURNAL_MAX_BYTES, JOURNAL_SLACK, Journal};
pub use json_object::json_object;
pub use picture_standin::draw_stand_ins;
pub use session::{
    ClipboardOffer, CommandPreview, CopiedShapes, HeldMemory, PREVIEWABLE_COMMANDS, PreviewAsk, PreviewWork, Received, Session,
    side::EditableStencil, side::MasterWindow,
};
pub use setf_note::dropped_words as setf_dropped_words;
pub use text::shown;

pub use io::formats::scenejsonfile;

// The draw.io reader (`diacraft-mxfile`, layer 3) is declared ahead of the module that opens those files with it. Naming it here keeps cargo from reporting it as an unused dependency until
// then (and keeps the workspace's entry for it used); the module that reads a draw.io file takes this line's place.
use diacraft_mxfile as _;
use io::export::picture_standin;
use io::formats::drop_kind;
use io::formats::graphpage;
use io::import::data_import;
use io::import::data_refresh;
use session::calc_index;
use session::setf_note;
pub(crate) use threads::open_threads;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/engine/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/engine/src/lib/kani_proofs.rs"]
mod kani_proofs;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/lib/fault.rs"]
mod fault;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/lib/tally.rs"]
mod tally;

#[cfg(any(test, kani))]
#[path = "../../../unit-tests/crates/engine/src/lib/visits.rs"]
mod visits;
