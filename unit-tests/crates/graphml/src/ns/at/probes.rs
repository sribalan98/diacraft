use super::At;

impl At<'_> {
    /// The steps taken so far to find the namespaces of the names of this element's file.
    pub(crate) fn steps(&self) -> u64 {
        self.scope.lookup_steps()
    }
}
