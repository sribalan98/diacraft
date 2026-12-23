use super::{Slot, Structure};

impl Structure {
    /// The structure of a drawing of `n` pages that the model left as they were (for the tests of what is made from it).
    pub(crate) fn identity(n: usize) -> Structure {
        Structure {
            matched: (0..n).map(Some).collect(),
            order: (0..n).map(Slot::Old).collect(),
            elements: n,
            template: Some(0),
            ..Structure::default()
        }
    }
}
