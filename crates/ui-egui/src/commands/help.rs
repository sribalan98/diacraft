//! The window commands of help, search and proofing: the help pages, the language of a drawing and the spelling check.

use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value};

use super::{bad, flag};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the help or proofing command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn help_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // The language of a drawing, and of what is selected in it.
            "window.language"
            // The check walks the drawing.
            | "window.spelling" => self.drawing_verdict(),
            // The buttons of the Spelling window act on the word it shows.
            "window.spellingAct" => {
                if self.spelling_dialog_open() { Ok(()) } else { Err("the Spelling window is not open".to_owned()) }
            }
            // Help works with no drawing open and with nothing selected.
            "window.help" | "window.contextHelp" | "window.masterHelp" => Ok(()),
            "window.search" => self.search_verdict(),
            _ => return None,
        })
    }

    /// Runs the help or proofing command `id`; `None` for an id of another area.
    pub(super) fn help_area_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.help" => return self.help_command(p).map(Some),
            "window.contextHelp" => return self.context_help_command(p).map(Some),
            "window.masterHelp" => return self.master_help_command(p).map(Some),
            "window.search" => return self.search_command(p).map(Some),
            "window.language" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_language_dialog();
                } else {
                    self.open_language_dialog().map_err(|words| bad(id, words))?;
                }
            }
            "window.languagePreferences" => self.open_options_dialog(crate::backstage::options_dialog::OptionsTab::Language),
            "window.spelling" => self.spelling_command()?,
            "window.spellingAct" => self.spelling_act_command(p)?,
            "window.proofingOptions" => self.open_options_dialog(crate::backstage::options_dialog::OptionsTab::Proofing),
            "window.customDictionaries" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_custom_dictionaries();
                } else {
                    self.custom_dictionaries_command().map_err(|msg| EngineError::Failed { cmd: id.to_owned(), msg })?;
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
