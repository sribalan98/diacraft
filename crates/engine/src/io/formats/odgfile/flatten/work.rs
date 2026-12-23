//! What a flattening counts, and refuses past: the steps, and the memory the copies may take.

use super::super::hold::Sizer;
use super::style_names::StyleNames;
use diacraft_doc::{Family, Resolver, Shape, SheetRef};
use std::collections::HashMap;
use std::sync::Arc;

/// Why a save of an `.odg` is refused for a limit of size, in the one sentence its words give: the steps and the memory of the copy here, and the limits of the writer.
pub(crate) const TOO_MUCH: &str =
    "as an .odg this drawing needs more work or memory than a save may take, because each shape is written with all that it takes from its master";

/// What a flattening counts, and refuses past: the steps, and the memory the copies may take.
pub(crate) struct Work {
    pub steps: u64,
    pub cap: u64,
    /// The formulas of the shapes' own cells the copy holds as their values, which a file read again does not give back: said in the save's words.
    pub formulas_lost: u64,
    /// The bytes of the shapes the copy replaces and of the copies, and what they may come to together (the memory a save may hold, less what the engine
    /// holds beside the drawing and what a save of this file costs on its own).
    pub charged: u64,
    pub room: u64,
    /// The bytes of the shapes of the model that the copy replaced.
    pub replaced: u64,
    /// What prices the shapes: a formula that many copies share (they share the master's) is priced once.
    pub(super) sizer: Sizer,
    /// What each style sheet says otherwise than the root, by the family of the link that names it: found once.
    style_names: HashMap<(Family, u32), Arc<StyleNames>>,
}

impl Work {
    /// A work with the step cap and as much memory as it asks.
    pub(crate) fn new(cap: u64, room: u64) -> Work {
        Work { steps: 0, cap, formulas_lost: 0, charged: 0, room, replaced: 0, sizer: Sizer::default(), style_names: HashMap::new() }
    }

    /// What a shape holds, by the measure of `hold.rs`, with the formulas already priced here left out.
    pub(super) fn price(&mut self, shape: &Shape) -> u64 {
        self.sizer.shape(shape)
    }

    /// `n` steps, charged before the work: refused in words past the cap.
    pub(super) fn tick(&mut self, n: u64) -> Result<(), String> {
        self.steps = self.steps.saturating_add(n);
        if self.steps > self.cap {
            return Err(TOO_MUCH.to_owned());
        }
        Ok(())
    }

    /// What the style sheet that `style` names, by the link of its family, says otherwise than the root; `on` is a shape that stands on it. A step for each cell the first time.
    pub(super) fn names_of_styles(&mut self, res: &Resolver<'_>, on: &SheetRef, style: (Family, u32)) -> Result<Arc<StyleNames>, String> {
        if let Some(known) = self.style_names.get(&style) {
            return Ok(Arc::clone(known));
        }
        let (names, looked) = StyleNames::of(res, on, style.0);
        self.tick(looked)?;
        let names = Arc::new(names);
        self.style_names.insert(style, Arc::clone(&names));
        Ok(names)
    }

    /// The memory of a shape of the model that a copy replaces (`replaced`, which it keeps) and of the copy (`copy`), before the copy is made.
    pub(crate) fn charge(&mut self, replaced: u64, copy: u64) -> Result<(), String> {
        self.replaced = self.replaced.saturating_add(replaced);
        self.charged = self.charged.saturating_add(replaced).saturating_add(copy);
        if self.charged > self.room {
            return Err(TOO_MUCH.to_owned());
        }
        Ok(())
    }
}
