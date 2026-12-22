//! What a pattern master patterns: a fill or a line.

use serde_json::Value;

/// What a pattern master patterns: a fill or a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternUse {
    Fill,
    Line,
}

impl PatternUse {
    /// The word of `stencil.list`'s `pattern`: `fill` or `line`.
    pub(super) fn read(v: &Value) -> Option<PatternUse> {
        match v.as_str()? {
            "fill" => Some(PatternUse::Fill),
            "line" => Some(PatternUse::Line),
            _ => None,
        }
    }
}
