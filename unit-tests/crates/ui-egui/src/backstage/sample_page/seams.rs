//! What the Sample Diagrams page tells the tests, behind the `test-support` feature: how many tile pictures it keeps.

use super::SamplePageState;

impl SamplePageState {
    /// How many samples have had their picture drawn (or found that it cannot be).
    pub fn pictures_kept(&self) -> usize {
        self.pictures.len()
    }
}
