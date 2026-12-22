//! One `RuleSet`.

use super::Rule;
use crate::parts::package::Kept;
use std::sync::Arc;

/// One `RuleSet`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleSet {
    /// `ID`.
    pub id: u32,
    pub name: Arc<str>,
    pub name_u: Arc<str>,
    pub description: Arc<str>,
    /// `Enabled`: an active set; only active sets are checked.
    pub enabled: bool,
    /// `RuleSetFlags`' `Hidden` (a hidden set is not in Rules to Check); `None` is the element left out.
    pub hidden: Option<bool>,
    pub rules: Vec<Rule>,
    /// The other attributes and elements inside.
    pub kept: Kept,
}

impl RuleSet {
    /// Whether the set is hidden from Rules to Check.
    pub fn hidden(&self) -> bool {
        self.hidden.unwrap_or(false)
    }

    /// The rule with `id`.
    pub fn rule(&self, id: u32) -> Option<&Rule> {
        self.rules.iter().find(|r| r.id == id)
    }
}
