//! Reads of the work ahead that only a test asks for.

impl super::Ahead {
    /// The bytes of the trees held that are not the read's (for a test).
    pub(crate) fn live(&self) -> u64 {
        self.lock().live
    }
}
