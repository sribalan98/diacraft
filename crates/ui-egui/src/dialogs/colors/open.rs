//! The phases of opening the Colors dialog: whether its target can run and the text box it formats.

use diacraft_engine::formatting::Rgb;
use diacraft_engine::{EngineError, Result};

use super::TextTarget;
use crate::app::DiacraftApp;
use crate::features::format::Mix;

impl DiacraftApp {
    /// Checks that the command the target sends can run now, and reads the colour the selection has as the Current and the New swatch.
    pub(super) fn colours_target_start(&self, id: &str, command: &'static str, key: &str) -> Result<(Option<Rgb>, Rgb)> {
        // What the target sends must be able to run now: the dialog is no way round a quiet control.
        self.command_enabled(command).map_err(|reason| EngineError::Disabled { cmd: id.to_owned(), reason })?;
        let current = match crate::ribbon::pickers::colour_of(self, key) {
            Mix::One(rgb) => rgb,
            _ => None,
        };
        Ok((current, current.unwrap_or(Rgb(0x1E, 0x6F, 0xD9))))
    }

    /// Takes the text box that was open for the text colour and sends what was typed in it.
    pub(super) fn take_colour_text_target(&mut self, key: &str) -> Option<TextTarget> {
        // A text box that is open: what the colour is for is the characters selected in it (what `format.text` does with the box the same way).
        let text = if key == "color" { self.open_text_selection().map(|open| (open.page, open.id, open.range)) } else { None };
        if text.is_some() {
            self.commit_pending_text();
        }
        text
    }
}
