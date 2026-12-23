//! Whether the shapes a tick is about have an item of a field.

/// Whether the shapes a tick is about have an item of a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// None of them has one.
    Off,
    /// Some have one and some do not.
    Mixed,
    /// Each of them has one.
    On,
}

impl Tick {
    /// What `with` shapes that have an item, of `of` shapes, come to.
    pub fn of(with: usize, of: usize) -> Tick {
        match with {
            0 => Tick::Off,
            n if n >= of => Tick::On,
            _ => Tick::Mixed,
        }
    }

    /// The word the commands say it by.
    pub fn word(self) -> &'static str {
        match self {
            Tick::Off => "none",
            Tick::Mixed => "some",
            Tick::On => "all",
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/data_graphic/data_fields/tick/kani_proofs.rs"]
mod kani_proofs;
