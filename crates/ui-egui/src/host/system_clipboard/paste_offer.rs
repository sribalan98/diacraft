//! A drawing among the files a paste read ("a drawing offered to open"). A paste opens nothing by itself: when the list held no
//! picture to insert, a card asks whether to open the first drawing, and **Open** goes the way a dropped file goes, after the question about unsaved
//! changes. The card goes when the drawing in the window changes meanwhile.

use std::path::PathBuf;

use diacraft_engine::external::{Content, External};
use egui::Context;

use crate::app::DiacraftApp;
use crate::dialogs::ask::Card;
use crate::files::save::Then;
use crate::window::theme::Tokens;

/// The drawing offered.
pub(crate) struct Offered {
    path: PathBuf,
    /// The window's generation of the drawing when it was offered.
    generation: u64,
}

impl DiacraftApp {
    /// Offers to open the first drawing of a pasted list of files that held no picture.
    pub(crate) fn offer_the_drawing(&mut self, content: &External) {
        let Content::Files(files) = &content.content else { return };
        if !files.pictures.is_empty() {
            return;
        }
        let Some(path) = files.drawings.first() else { return };
        self.board.offered = Some(Offered { path: path.clone(), generation: self.ui.generation });
    }

    /// Whether the card that offers a pasted drawing is on the screen.
    pub(crate) fn paste_offer_open(&self) -> bool {
        self.board.offered.is_some()
    }

    /// Draws the card, if there is one, and answers it.
    pub(crate) fn paste_offer_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(offered) = &self.board.offered else { return };
        if offered.generation != self.ui.generation {
            self.board.offered = None;
            return;
        }
        let path = offered.path.clone();
        let name = path.file_name().map_or_else(|| "this drawing".to_owned(), |n| diacraft_engine::shown(&n.to_string_lossy(), 64));
        let heading = format!("Open {name}?");
        let card = Card {
            id: "card_paste_drawing",
            heading: &heading,
            detail: "It is a drawing among the files on the clipboard. A paste does not open a drawing by itself.",
            buttons: &[("Open", "paste_drawing.open", true), ("Cancel", "paste_drawing.cancel", true)],
            cancel: 1,
        };
        match self.show_card(ctx, t, &card) {
            Some(0) => {
                self.board.offered = None;
                self.ask_then(ctx, Then::Open(path));
            }
            Some(_) => self.board.offered = None,
            None => {}
        }
    }
}
