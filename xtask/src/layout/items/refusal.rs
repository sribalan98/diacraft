//! Why a file is not split.

/// Why a file is not split.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The line (from 1) the reason is about.
    pub line: usize,
    pub why: String,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.why)
    }
}
