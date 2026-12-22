use super::Defs;

impl Defs {
    /// How many names are given.
    pub(in crate::model::share) fn len(&self) -> usize {
        self.map.len()
    }
}
