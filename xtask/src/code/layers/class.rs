//! Where a workspace crate sits.

/// Where a workspace crate sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// Regular layered crate.
    Layer(u8),
    /// Layer 0, and additionally may depend on no workspace crate at all, but another standalone crate that an intra-layer chain
    /// orders before it (`INTRA_LAYER_ORDER`) and, as a dev-dependency, the base of the test helpers.
    Standalone,
    /// Test tooling: may depend on anything up to L5 (it sits at L6 for rule
    /// purposes); other crates may use it only as a dev-dependency.
    Testkit,
    /// The base of the test helpers: layer 0, depends on no workspace crate; any crate may take it as a dev-dependency (the testkit as a
    /// normal one), and as no other kind.
    TestBase,
    /// Binaries and build tooling: exempt from the rules.
    Exempt,
}

impl Class {
    pub(super) fn layer(self) -> Option<u8> {
        match self {
            Class::Layer(l) => Some(l),
            Class::Standalone | Class::TestBase => Some(0),
            Class::Testkit => Some(6),
            Class::Exempt => None,
        }
    }
}
