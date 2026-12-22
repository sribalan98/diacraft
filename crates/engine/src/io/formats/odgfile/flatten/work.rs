//! What a flattening counts, and refuses past: the steps, and the memory the copies may take.

use super::super::hold::Sizer;
use diacraft_doc::Shape;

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
}

impl Work {
    /// A work with the step cap and as much memory as it asks.
    pub(crate) fn new(cap: u64, room: u64) -> Work {
        Work { steps: 0, cap, formulas_lost: 0, charged: 0, room, replaced: 0, sizer: Sizer::default() }
    }

    /// What a shape holds, by the measure of `hold.rs`, with the formulas already priced here left out.
    pub(super) fn price(&mut self, shape: &Shape) -> u64 {
        self.sizer.shape(shape)
    }

    /// `n` steps, charged before the work: refused in words past the cap.
    pub(super) fn tick(&mut self, n: u64) -> Result<(), String> {
        self.steps = self.steps.saturating_add(n);
        if self.steps > self.cap {
            return Err(format!(
                "the new shapes are too many to write to an .odg in one save (more than {} cells and rows to copy): undo some of them to save, then add the rest and save again",
                self.cap
            ));
        }
        Ok(())
    }

    /// The memory of a shape of the model that a copy replaces (`replaced`, which it keeps) and of the copy (`copy`), before the copy is made.
    pub(crate) fn charge(&mut self, replaced: u64, copy: u64) -> Result<(), String> {
        self.replaced = self.replaced.saturating_add(replaced);
        self.charged = self.charged.saturating_add(replaced).saturating_add(copy);
        if self.charged > self.room {
            return Err(
                "the copy of the drawing a save makes would hold more memory than a save may (the shapes the save changes are too many for what the drawing, the earlier versions undo keeps and the file take): undo some of the changes to save"
                    .to_owned(),
            );
        }
        Ok(())
    }
}
