use super::Gate;

impl<'w> Gate<'w> {
    /// A gate that holds nothing and compares nothing: what a test writes a tree with (a comparison is [`Gate::comparing`]).
    pub(in crate::ext::docfile) fn none() -> Gate<'static> {
        Gate::empty()
    }
}
