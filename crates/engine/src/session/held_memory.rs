//! What is held that a read of a file leaves room for ([`Session::held_memory`](crate::Session::held_memory)).

/// What is held that a read of a file leaves room for ([`Session::held_memory`](crate::Session::held_memory)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldMemory {
    /// The session's open drawing: its file's bytes and its model.
    pub drawing: u64,
    /// The models of the session's open stencil files.
    pub stencils: u64,
    /// Everything the process holds ([`crate::memory::held`]), the session's own included.
    pub process: u64,
}

impl HeldMemory {
    /// The whole of it: what the process holds (never less than what this session says it holds).
    pub fn total(&self) -> u64 {
        self.process.max(self.drawing.saturating_add(self.stencils))
    }

    /// What the process holds beside this session's drawing and stencils: other sessions (the window's, a scratch session), a caller's model.
    pub fn elsewhere(&self) -> u64 {
        self.total().saturating_sub(self.drawing.saturating_add(self.stencils))
    }

    /// The limits of a read made now: the reader's own, with the memory it may use what is left of [`diacraft_vsdx::MAX_MEMORY`] beside what is held.
    pub fn read_limits(&self) -> diacraft_vsdx::Limits {
        crate::memory::limits_beside(self.total())
    }

    /// Words for a person, to add to a refusal for memory when something is held: what is held, and what to do. The budget they name is the VSDX reader's
    /// ([`diacraft_vsdx::MAX_MEMORY`]); a refusal of a `.diacraft` read names the one it was held to ([`HeldMemory::words_of`]).
    pub fn words(&self) -> String {
        self.words_of(diacraft_vsdx::MAX_MEMORY)
    }

    /// [`HeldMemory::words`] for a read whose budget is `budget` bytes in all: a `.diacraft` read's is the smaller of the process's budget and `diacraft_native::MAX_MEMORY` (the engine's
    /// `nativefile::open::READ_BUDGET`), a `.diacraft` save's is `diacraft_native::MAX_MEMORY`, and the number a person is told is the one that was held against.
    pub fn words_of(&self, budget: u64) -> String {
        format!(
            "the open drawing and its file hold {} bytes, the open stencils {} and the rest of the process {} of the {budget} bytes that reading a file may use at once: close a stencil, or the drawing, and open this file again",
            self.drawing,
            self.stencils,
            self.elsewhere(),
        )
    }
}
