//! What a button was asked to do.

/// What a button was asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Next,
    Replace,
    ReplaceAll,
}

impl Action {
    pub fn from_name(name: &str) -> Option<Action> {
        match name {
            "next" => Some(Action::Next),
            "replace" => Some(Action::Replace),
            "replace_all" => Some(Action::ReplaceAll),
            _ => None,
        }
    }
}
