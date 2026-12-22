//! The steps for the cells with no saved value that **one command** may spend in all, lent to the readers it makes in turn (the security scan's finding): a gallery of 46 tiles makes a reader for each, and a budget for each reader would be 93 of them.

/// The steps for the cells with no saved value that **one command** may spend in all, lent to the readers it makes in turn (the security scan's
/// finding): a gallery of 46 tiles makes a reader for each, and a budget for each reader would be 93 of them. Each reader takes what is left when it is made and gives back
/// what it did not spend when it ends, so the first exhaustion is the end for the readers after it, which read their cells as they were before, as the picture does.
#[derive(Debug)]
pub(crate) struct UnsavedBudget(pub(super) std::cell::Cell<u64>);

impl UnsavedBudget {
    pub(crate) fn new(steps: u64) -> UnsavedBudget {
        UnsavedBudget(std::cell::Cell::new(steps))
    }

    /// The steps left.
    pub(crate) fn left(&self) -> u64 {
        self.0.get()
    }
}
