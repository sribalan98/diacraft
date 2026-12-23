//! The switches of a ShapeSheet write call.

/// The switches of a ShapeSheet write call: `batch` makes a refusal name the write, and `entry` reads the texts as a person enters them.
#[derive(Clone, Copy)]
pub(super) struct Call {
    pub(super) batch: bool,
    pub(super) entry: bool,
}

impl Call {
    /// A command's writes, with a refusal as it is given.
    pub(super) const fn plain() -> Call {
        Call { batch: false, entry: false }
    }

    /// A command's writes in a batch, each refusal naming the write.
    pub(super) const fn batch() -> Call {
        Call { batch: true, entry: false }
    }

    /// A person's entry, read as the window's formula bar reads it.
    pub(super) const fn entered() -> Call {
        Call { batch: false, entry: true }
    }

    /// A batch of a person's entries, each refusal naming the write.
    pub(super) const fn entered_batch() -> Call {
        Call { batch: true, entry: true }
    }
}
