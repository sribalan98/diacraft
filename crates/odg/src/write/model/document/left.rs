//! What this step left out of what the model holds, by the kind of the note's count: a piece whose prefix nothing binds where it would go, and, among the containers' pieces, one that the part made has no place for.

/// What this step left out of what the model holds, by the kind of the note's count: a piece whose prefix nothing binds where it would go, and, among the containers'
/// pieces, one that the part made has no place for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Left {
    pub definitions: usize,
    pub layers: usize,
    pub styles: usize,
    /// Pieces of the containers' markup: a page's or a master page's attributes and children, a font face, and what the part made has no place for.
    pub containers: usize,
}

impl Left {
    /// The two counts together.
    pub(crate) fn plus(self, other: Left) -> Left {
        Left {
            definitions: self.definitions.saturating_add(other.definitions),
            layers: self.layers.saturating_add(other.layers),
            styles: self.styles.saturating_add(other.styles),
            containers: self.containers.saturating_add(other.containers),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/model/document/left/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/write/model/document/left/kani_proofs.rs"]
mod kani_proofs;
