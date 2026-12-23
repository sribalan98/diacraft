//! The kinds of language in play, which decide the controls shown: East Asian, complex script and right to left.
//!
//! A kind is in play when the person's editing languages hold one of it, or the open drawing holds text or cells of it (`language.kinds`), so that a received file
//! can still be edited. It is read again only when the drawing or the editing languages change.

mod kinds_cache;

pub(crate) use kinds_cache::KindsCache;

use diacraft_engine::doc::lang::{self, ScriptKind, Tag};
use serde_json::{Value, json};

use crate::app::DiacraftApp;

/// Which kinds are in play.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Kinds {
    pub asian: bool,
    pub complex: bool,
    pub rtl: bool,
}

impl Kinds {
    /// The kinds the languages `tags` are of. A right-to-left language is a complex one.
    fn of_languages(tags: &[Tag]) -> Kinds {
        let mut kinds = Kinds::default();
        for tag in tags {
            let script = lang::script_of_language(tag);
            kinds.asian |= script == Some(ScriptKind::Asian);
            kinds.rtl |= lang::is_right_to_left(tag);
            kinds.complex |= script == Some(ScriptKind::Complex) || kinds.rtl;
        }
        kinds
    }

    /// The kinds of `self` and of a `language.kinds` answer together.
    fn with_drawing(self, held: &Value) -> Kinds {
        let is = |key: &str| held.get(key).and_then(Value::as_bool) == Some(true);
        Kinds { asian: self.asian || is("asian"), complex: self.complex || is("complex"), rtl: self.rtl || is("rtl") }
    }

    /// Whether the control `id` of the ribbon is shown: the paragraph direction buttons need a right-to-left language and Vertical Text an East Asian one.
    pub(crate) fn shows(self, id: &str) -> bool {
        match id {
            "TextDirectionLeftToRight" | "TextDirectionRightToLeft" => self.rtl,
            "TextDirectionVertical" => self.asian,
            _ => true,
        }
    }
}

impl DiacraftApp {
    /// The kinds in play now.
    pub(crate) fn language_kinds(&mut self) -> Kinds {
        let editing = self.session.editing_languages();
        let (generation, revision) = (self.ui.generation, self.session.revision());
        let same = self.ui.proof.kinds.key.as_ref().is_some_and(|(g, r, e)| *g == generation && *r == revision && e.as_slice() == editing);
        if !same {
            let editing = editing.to_vec();
            let mut kinds = Kinds::of_languages(&editing);
            if self.session.document().is_some()
                && let Ok(held) = self.session.execute("language.kinds", &json!({}))
            {
                kinds = kinds.with_drawing(&held);
            }
            self.ui.proof.kinds = KindsCache { key: Some((generation, revision, editing)), kinds };
        }
        self.ui.proof.kinds.kinds
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/kinds/tests.rs"]
mod tests;
