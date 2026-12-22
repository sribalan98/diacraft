//! The most sections, rows, bytes of constructor text, path elements and spline work one command reads from all its operands together.

/// The most sections, rows, bytes of constructor text, path elements and spline work one command reads from all its operands together. Each is charged before
/// the thing is merged or built (the sheet's own counts: `Resolver::rows_held`), so none is a cost that has already been paid when it is found to be too big.
/// The path library has its own limits on top (`craft_pathops::Limits`, its defaults, never raised here); these keep the reading in step with them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Budget {
    pub sections: usize,
    pub rows: usize,
    pub bytes: usize,
    pub elements: usize,
    pub work: u64,
}

impl Budget {
    /// The whole budget of one command.
    pub(crate) const fn new() -> Budget {
        Budget {
            sections: 8_192,
            rows: 200_000,
            bytes: 1 << 20,
            // The library's own limit on the elements of one operation, in all its inputs (`craft_pathops::MAX_ELEMENTS`).
            elements: craft_pathops::MAX_ELEMENTS,
            work: 50_000_000,
        }
    }
}
