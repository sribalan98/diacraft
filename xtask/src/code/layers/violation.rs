//! A break of the dependency layering rules: a crate not registered, a row with no crate, a dependency upward, or a chain that is not allowed.

use super::DepKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Violation {
    Unregistered { krate: String },
    NoCrate { name: String },
    Upward { krate: String, dep: String, from: u8, to: u8, kind: DepKind },
    StandaloneHasWorkspaceDep { krate: String, dep: String },
    TestkitAsNormalDep { krate: String },
    TestBaseAsNormalDep { krate: String },
    TestBaseHasWorkspaceDep { krate: String, dep: String },
    UiBelowL6 { krate: String, dep: String, layer: u8 },
    BadChain { chain: String, reason: String },
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Violation::Unregistered { krate } => {
                write!(f, "{krate}: unknown workspace crate; register it in xtask/src/code/layers.rs TABLE (design section 6)")
            }
            Violation::NoCrate { name } => {
                write!(f, "`{name}`: a row of TABLE that no crate of the workspace has; delete it from xtask/src/code/layers.rs")
            }
            Violation::Upward { krate, dep, from, to, kind } => {
                write!(f, "{krate} (L{from}) -> {dep} (L{to}) [{kind:?}]: may only depend on strictly lower layers")
            }
            Violation::StandaloneHasWorkspaceDep { krate, dep } => {
                write!(f, "{krate}: standalone crate must not depend on workspace crate {dep}")
            }
            Violation::TestkitAsNormalDep { krate } => {
                write!(f, "{krate}: diacraft-testkit may only be a dev-dependency")
            }
            Violation::TestBaseAsNormalDep { krate } => {
                write!(f, "{krate}: diacraft-testkit-base may only be a dev-dependency (the testkit alone takes it as a normal one)")
            }
            Violation::TestBaseHasWorkspaceDep { krate, dep } => {
                write!(f, "{krate}: the base of the test helpers must not depend on workspace crate {dep}")
            }
            Violation::UiBelowL6 { krate, dep, layer } => {
                write!(f, "{krate} (L{layer}) depends on UI crate `{dep}`; UI toolkits are only allowed in L6+")
            }
            Violation::BadChain { chain, reason } => {
                write!(f, "intra-layer chain [{chain}]: {reason} (INTRA_LAYER_ORDER, xtask/src/code/layers.rs)")
            }
        }
    }
}
