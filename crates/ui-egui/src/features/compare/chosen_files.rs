//! What the two file dialogs of Compare Drawings chose: Browse's drawing to compare with, and Save Results' file.

use egui::Context;

use crate::app::DiacraftApp;
use crate::features::data::file::chooser_closed;
use crate::files::chooser::{self, Answer};

impl DiacraftApp {
    /// Takes the dialogs' answers when they come. A chosen name that is not text is refused in words: the nearest text would name another file.
    pub(super) fn take_compare_choices(&mut self, ctx: &Context) {
        if let Some(answer) = chooser::answered(&mut self.ui.compare.browse, ctx) {
            if let Some(dialog) = self.ui.compare.dialog.as_mut() {
                match answer {
                    Answer::Chosen(path) => match path.into_os_string().into_string() {
                        Ok(text) => {
                            dialog.other = text;
                            dialog.message = None;
                        }
                        Err(_) => {
                            dialog.message =
                                Some("The name of the chosen drawing is not text DiaCraft can use, so it cannot be compared.".to_owned());
                        }
                    },
                    Answer::Failed => dialog.message = Some(chooser_closed().to_owned()),
                    Answer::Nothing => {}
                }
            }
            ctx.request_repaint();
        }
        if let Some(answer) = chooser::answered(&mut self.ui.compare.save, ctx) {
            match answer {
                Answer::Chosen(path) => match path.into_os_string().into_string() {
                    Ok(text) => self.save_chosen_results(text),
                    Err(_) => self.set_notice("The name of the chosen file is not text DiaCraft can use, so the results were not saved."),
                },
                Answer::Failed => self.set_notice(chooser_closed()),
                Answer::Nothing => {}
            }
            ctx.request_repaint();
        }
    }
}
