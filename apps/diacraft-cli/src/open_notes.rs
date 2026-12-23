//! What the open of the drawing a command reads drew plainly or left out: the line's `imported` field, and the sentences `convert` says on standard error.

use diacraft_engine::import::{Imported, Note, what_changed};
use diacraft_engine::shown;
use serde_json::Value;

/// The class of the note for an SVG that the drawing holds as it is and shows as a placeholder.
const SVG_PLACEHOLDER: &str = "svg_picture_placeholder";

/// The longest the file's name is, in characters, as the line holds it.
const NAME_CHARS: usize = 64;

/// The longest a sentence of the engine's is, in characters: every one it says of a placeholder is shorter.
const WHY_CHARS: usize = 400;

/// The notes of one open: empty for a file that is no import and draws whole.
#[derive(Debug, Default)]
pub(crate) struct OpenNotes {
    imported: Option<Imported>,
    sentences: Vec<String>,
}

impl OpenNotes {
    /// Of a reader's report: its classes and counts, and their sentences, with no text of the file.
    pub(crate) fn of_report(imported: Imported) -> OpenNotes {
        let imported = imported.without_cases();
        OpenNotes { sentences: what_changed(&imported), imported: Some(imported) }
    }

    /// Of the SVG called `name` that shows as a placeholder, `why` being the engine's words for it; empty for one that draws.
    pub(crate) fn of_svg(name: &str, why: Option<&str>) -> OpenNotes {
        let Some(why) = why else { return OpenNotes::default() };
        let note = Note { class: SVG_PLACEHOLDER.to_owned(), count: 1, cases: Vec::new(), libraries: Vec::new() };
        let imported = Imported { name: shown(name, NAME_CHARS), notes: vec![note], routed: 0, left_unrouted: 0 };
        OpenNotes { sentences: vec![format!("{}.", shown(why, WHY_CHARS))], imported: Some(imported) }
    }

    /// Of `file.open`'s answer for the file called `name`: its `imported`, or an SVG's warning.
    pub(crate) fn of_answer(name: &str, opened: &Value) -> OpenNotes {
        if let Some(imported) = opened.get("imported").and_then(Imported::from_json) {
            return OpenNotes::of_report(imported);
        }
        if opened["file"]["variant"] != "svg" {
            return OpenNotes::default();
        }
        OpenNotes::of_svg(name, opened["file"]["warnings"].get(0).and_then(Value::as_str))
    }

    /// The classes and counts, for a line that has its own way to say them.
    pub(crate) fn imported(&self) -> Option<&Imported> {
        self.imported.as_ref()
    }

    /// One sentence for each class, in order.
    pub(crate) fn sentences(&self) -> &[String] {
        &self.sentences
    }

    /// Puts the notes in `line`'s `imported`, when there are any.
    pub(crate) fn put_into(&self, line: &mut Value) {
        if let Some(imported) = &self.imported {
            line["imported"] = imported.to_json();
        }
    }
}
