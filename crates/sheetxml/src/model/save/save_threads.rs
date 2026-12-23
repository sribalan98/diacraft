//! How [`save_parts_owned`](crate::model::save::save_parts_owned) may use threads and memory.

/// How [`save_parts_owned`](crate::model::save::save_parts_owned) may use threads and memory. **The parts it hands over are the same bytes, in the same order, at any thread count.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveThreads {
    /// The most threads that make the parts: 1 makes none, and every part is made twice and held once (the module documentation).
    pub threads: usize,
    /// The bytes of parts that the save may hold **beyond** what one part takes: half of it for the parts being made together, and half for the parts made in the first pass that are held
    /// until the second needs them, which then does not make them again. 0 holds none, which is the single-threaded save.
    pub keep: u64,
}

impl SaveThreads {
    /// One thread and nothing held.
    pub const ONE: SaveThreads = SaveThreads { threads: 1, keep: 0 };
}
