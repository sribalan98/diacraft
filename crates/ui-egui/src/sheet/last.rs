//! What the last commit of the window came to: the command's answer, or its refusal in words.

use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub enum Last {
    Done(Value),
    Refused(String),
}

impl Last {
    pub(super) fn json(&self) -> Value {
        match self {
            Last::Done(answer) => json!({"ok": true, "answer": answer, "error": Value::Null}),
            Last::Refused(words) => json!({"ok": false, "answer": Value::Null, "error": words}),
        }
    }
}
