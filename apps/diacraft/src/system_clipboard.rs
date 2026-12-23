//! The window's system clipboard on the desktop: `diacraft-clipboard`'s service as the window's host.
//!
//! The window hands over an item on its own thread, so it waits a short time at most ([`PUT_WAIT`]): when the system does not answer in time the write goes on,
//! and the window hears how it ended ([`Put::Running`](diacraft_ui_egui::system_clipboard::Put::Running)). A system with no clipboard client (a compositor without data-control, GNOME's) refuses at once, and the
//! window gives the labels to egui's clipboard instead. A read is never waited for: it runs on the service's thread after every write made before it
//! (`diacraft_ui_egui::system_clipboard::read_offer`). Paste Special's list of the formats held and its read of one format run there the same way
//! (`list_formats`, `read_format`). Text fields keep egui's own clipboard (eframe's `clipboard` feature), but for
//! Copy and Cut of selected characters in a shape's text box, whose rich form comes here as an item.

mod answering;
mod desktop;
mod known;
mod reading;
mod ready;
mod writing;

pub use desktop::{Desktop, PUT_WAIT, READ_BUDGET};

use diacraft_clipboard::{ClipboardError, Written};
use diacraft_ui_egui::system_clipboard::ShapesOffer;

use answering::Answering;
use known::Known;
use reading::Reading;
use ready::Ready;
use writing::Writing;

/// An answer as the window takes it, with what was left out logged.
fn said(answer: Result<Written, ClipboardError>) -> Result<Written, String> {
    answer.map_err(|why| why.to_string())
}

/// A read that could not be made, as an offer.
fn offer_of(why: ClipboardError) -> ShapesOffer {
    match why {
        ClipboardError::Closed | ClipboardError::Unavailable(_) => ShapesOffer::Unavailable,
        other => ShapesOffer::Unreadable(other.to_string()),
    }
}
