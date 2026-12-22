//! What a copy writes: the event's text and HTML, and the item of the asynchronous API.

use diacraft_clipboard::{ClipboardError, Format, Written};
use diacraft_ui_egui::system_clipboard::shapes_format;

use super::Part;

/// What a copy writes: the event's text and HTML, and the item of the asynchronous API.
#[derive(Clone, Debug, Default)]
pub struct WritePlan {
    /// The event's plain text: the copy's text, only when the copy is text (never with shapes).
    pub text: Option<String>,
    /// The event's HTML, marked.
    pub html: Option<String>,
    /// The parts of the item, in the order of the window's item.
    pub parts: Vec<Part>,
    /// The formats the event's data stands for: the text, the HTML, and the shapes by the HTML's mark.
    pub(super) event_formats: Vec<Format>,
    /// The formats that could not be made, with why.
    pub left_out: Vec<(Format, ClipboardError)>,
    /// The formats of the window's item, in its order.
    pub(super) order: Vec<Format>,
}

impl WritePlan {
    /// What is on the clipboard: `event`, the event's data was set; `written`, how the asynchronous write ended, `None` when none was made. The shapes are
    /// offered when the custom format was written, or when the HTML that was written carries their mark (they then paste in this page only). A part the
    /// asynchronous write did not put there is left out with why; one the browser does not take was never offered and is not said.
    pub fn outcome(&self, event: bool, written: Option<&Result<(), String>>) -> Result<Written, String> {
        let mut there: Vec<&Format> = Vec::new();
        if event {
            there.extend(&self.event_formats);
        }
        let mut left_out = self.left_out.clone();
        match written {
            Some(Ok(())) => {
                there.extend(self.parts.iter().map(|part| &part.format));
                // The item takes the event's place: the shapes' mark is in its HTML too.
                if self.parts.iter().any(|part| part.key == "text/html") {
                    there.extend(self.event_formats.iter().filter(|f| shapes_format().as_ref() == Some(*f)));
                }
            }
            Some(Err(why)) => {
                for part in &self.parts {
                    if !there.contains(&&part.format) {
                        left_out.push((part.format.clone(), ClipboardError::Failed(why.clone())));
                    }
                }
            }
            None => {}
        }
        let offered: Vec<Format> = self.order.iter().filter(|format| there.contains(format)).cloned().collect();
        if offered.is_empty() {
            return Err(match written {
                Some(Err(why)) => why.clone(),
                _ => "the browser gave the page no clipboard to write to".to_owned(),
            });
        }
        Ok(Written { offered, left_out })
    }
}
