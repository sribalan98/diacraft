//! Copy and Cut of selected label text.
//!
//! The text box is egui's, and egui does all a person sees of a copy or a cut: it takes the characters selected, takes them out of the box
//! for a cut and keeps the change in the box's own undo, but what it would put on the system clipboard is plain text. So the window lets egui
//! do that, reads back which characters egui took ([`Watch`]), and puts the engine's offers for those characters there in place of egui's
//! copy: Rich Text Format on a desktop and HTML in a browser, with the plain text beside either (`system_clipboard/label_text.rs`). Nothing
//! is sent to the drawing: a cut is sent with the rest of the edit, as one step of Undo. **Home > Copy and Cut do the same while characters
//! are selected in the box** (`docs/commands/clipboard.md`, "Copy and Cut while a text box is open"): the command asks the
//! box ([`Asked`]), which is handed the event its key sends when it is next drawn.

mod asked;
mod watch;

pub(in crate::edit) use asked::Asked;
pub(in crate::edit) use watch::Watch;

use std::ops::Range;

use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{TextOffers, copy_offers, copy_offers_in};
use diacraft_engine::measure::SharedFonts;
use egui::{Context, Event, OutputCommand};

use super::text::{changed_range, is_storable, storable};
use crate::app::DiacraftApp;

/// What egui took from the box in a frame.
pub(in crate::edit) struct Taken {
    /// The box's characters before it.
    text: String,
    /// The characters of `text` taken.
    from: usize,
    to: usize,
    /// Where egui's output holds the copy it made of them.
    commands: Range<usize>,
}

impl DiacraftApp {
    /// Whether characters are selected in the text box that is open: Copy and Cut act on them.
    pub(crate) fn text_selected_in_the_box(&self) -> bool {
        self.edited_text_selection().is_some_and(|(from, to)| from < to)
    }

    /// Asks the open box to copy the characters selected in it, or with `cut` to cut them, when it is next drawn: in the same frame for a press on the ribbon,
    /// which is drawn first. `false`, and nothing asked, when no characters are selected in a box.
    pub(crate) fn ask_the_box_to_copy(&mut self, cut: bool) -> bool {
        if !self.text_selected_in_the_box() {
            return false;
        }
        let Some(editing) = self.ui.edit.text.as_mut() else { return false };
        editing.asked = Some(if cut { Asked::Cut } else { Asked::Copy });
        true
    }

    /// Puts on the system clipboard the engine's offers for what egui took from the box of a shape, and takes back the plain copy egui made. When the engine
    /// cannot read the shape's text, egui's copy stands.
    pub(in crate::edit) fn copy_label_text(&mut self, ctx: &Context, taken: &Taken) {
        let Some(offers) = self.label_offers(taken) else { return };
        let mut at = 0_usize;
        ctx.output_mut(|o| {
            o.commands.retain(|command| {
                let of_the_box = taken.commands.contains(&at);
                at = at.saturating_add(1);
                !(of_the_box && matches!(command, OutputCommand::CopyText(_)))
            });
        });
        if !offers.notes.is_empty() {
            self.set_notice(&offers.notes.join("; "));
        }
        self.queue_label_copy(offers);
    }

    /// The engine's offers for what egui took, read for the text as it will be once what was typed is sent. `None` for a new box, and when the engine cannot
    /// read it.
    fn label_offers(&self, taken: &Taken) -> Option<TextOffers> {
        let editing = self.ui.edit.text.as_ref().filter(|editing| editing.new.is_none())?;
        let doc = self.session.document()?;
        let (page, id) = (editing.page, editing.id);
        let view = shown_text_view(doc, page, id)?;
        let sent = changed_range(&view.chars, &storable(&taken.text));
        let edit = sent.as_ref().map(|(start, end, text)| (*start, *end, text.as_str()));
        let (start, end) = (stored_place(&taken.text, taken.from), stored_place(&taken.text, taken.to));
        let offers = match self.ui.format.shared.as_ref().and_then(SharedFonts::try_get) {
            Some(fonts) => copy_offers_in(doc, page, id, edit, start, end, &fonts),
            None => copy_offers(doc, page, id, edit, start, end),
        };
        offers.map_err(|problem| log::warn!("the rich text of a label was not copied: {}", problem.message)).ok()
    }
}

/// Takes the event the box was handed ([`Asked::hand_over`]) out of the frame, once the box has read it: it is the box's alone.
pub(in crate::edit) fn take_back(ctx: &Context, handed: Option<Event>) {
    let Some(handed) = handed else { return };
    ctx.input_mut(|i| {
        if let Some(at) = i.events.iter().rposition(|event| *event == handed) {
            i.events.remove(at);
        }
    });
}

/// Where character `at` of the box's `text` is among the characters the drawing stores, which a character the drawing drops is not among.
fn stored_place(text: &str, at: usize) -> usize {
    text.chars().take(at).filter(|c| is_storable(*c)).count()
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/typing/text_copy/kani_proofs.rs"]
mod kani_proofs;
