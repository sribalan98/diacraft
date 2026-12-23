//! What the section shows for one selection at one revision.

use serde_json::{Value, json};

use super::{Side, Which};

/// What the section shows for one selection at one revision.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct AltView {
    /// The drawing's generation and revision, the page and the shapes it was read for.
    pub(super) key: Option<(u64, u64, u32)>,
    pub(super) ids: Vec<u32>,
    pub shapes: usize,
    pub title: Side,
    pub description: Side,
    /// Words that stop both boxes: nothing is selected, too many shapes, a locked layer.
    pub blocked: Option<String>,
}

impl AltView {
    pub(crate) fn side(&self, which: Which) -> &Side {
        match which {
            Which::Title => &self.title,
            Which::Description => &self.description,
        }
    }

    /// Whether Clear Alt Text works: something to clear, and nothing in the way.
    pub(crate) fn can_clear(&self) -> bool {
        self.blocked.is_none() && (self.title.has_text || self.description.has_text) && !self.title.protected && !self.description.protected
    }

    /// What the window state says of the section.
    pub(crate) fn json(&self) -> Value {
        let side = |s: &Side| json!({"shown": s.shown, "hint": s.hint, "mixed": s.mixed, "readOnly": s.read_only, "note": s.note, "canInherit": !s.inheritable.is_empty()});
        json!({"shapes": self.shapes, "blocked": self.blocked, "title": side(&self.title), "description": side(&self.description), "canClear": self.can_clear()})
    }
}
