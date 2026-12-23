//! What a top-level item is.

/// What a top-level item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    /// The inner docs and inner attributes at the head of the file.
    #[default]
    Preamble,
    /// A `mod` declaration without a body.
    Mod,
    /// A `mod` declaration without a body under `cfg(test)` or `cfg(kani)`.
    TestMod,
    /// A `mod` with its body.
    InlineMod,
    /// An `extern` block.
    Foreign,
    /// `use`, `pub use` or `extern crate`.
    Use,
    MacroRules,
    /// Any other macro call at item level.
    MacroCall,
    /// `const`, `static` or `thread_local!`.
    Const,
    /// `struct`, `enum`, `union` or `trait`.
    Type,
    /// A `type` alias.
    Alias,
    Impl,
    Fn,
}

impl Kind {
    /// The word that names the kind in a report line.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Preamble => "preamble",
            Kind::Mod => "mod",
            Kind::TestMod => "test mod",
            Kind::InlineMod => "inline mod",
            Kind::Foreign => "extern block",
            Kind::Use => "use",
            Kind::MacroRules => "macro_rules",
            Kind::MacroCall => "macro call",
            Kind::Const => "const",
            Kind::Type => "type",
            Kind::Alias => "type alias",
            Kind::Impl => "impl",
            Kind::Fn => "fn",
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/layout/items/kind/tests.rs"]
mod tests;
