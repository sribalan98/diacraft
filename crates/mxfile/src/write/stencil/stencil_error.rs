//! Why a stencil cannot be written.

/// Why a stencil cannot be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StencilError {
    /// Past S-R16: 4 MiB of XML or 100,000 elements, or past what the reader builds of a stencil: its figures or its rows.
    TooLarge,
    /// No part draws anything.
    Empty,
}

impl std::fmt::Display for StencilError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StencilError::TooLarge => f.write_str("the outline is larger than a stencil holds"),
            StencilError::Empty => f.write_str("the outline draws nothing"),
        }
    }
}

impl std::error::Error for StencilError {}
