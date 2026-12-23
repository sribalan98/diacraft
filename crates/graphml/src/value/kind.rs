//! The type a key gives its values.

/// The type a key gives its values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Text,
    Boolean,
    Int,
    Long,
    Real,
}

impl Kind {
    pub(crate) fn of(name: &str) -> Option<Kind> {
        Some(match name {
            "string" => Kind::Text,
            "boolean" => Kind::Boolean,
            "int" => Kind::Int,
            "long" => Kind::Long,
            "float" | "double" => Kind::Real,
            _ => return None,
        })
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/graphml/src/value/kind/tests.rs"]
mod tests;
