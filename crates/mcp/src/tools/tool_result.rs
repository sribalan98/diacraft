//! What a `tools/call` answers: a block of text, and whether it is an error.

use serde_json::{Value, json};

/// What a `tools/call` answers: a block of text, and whether it is an error. An error in the tool's own work (a
/// command that fails, an argument of the wrong type, a bug) is this, with `isError`, so the model can read it
/// and correct itself; it is not a protocol error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolResult {
    pub text: String,
    pub is_error: bool,
}

impl ToolResult {
    /// The result as a `tools/call` reply carries it.
    pub fn to_value(&self) -> Value {
        json!({"content": [{"type": "text", "text": self.text}], "isError": self.is_error})
    }
}
