//! What `page.routing` said.

use serde_json::Value;

use super::{GROUP_KEYS, GROUPS};

/// What `page.routing` said.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Base {
    pub(super) style: String,
    pub(super) direction: Option<String>,
    pub(super) separate: String,
    pub(super) overlap: String,
    pub(super) appearance: String,
    pub(super) jump_code: u32,
    pub(super) jump_style: u32,
    pub(super) factor_x: f64,
    pub(super) factor_y: f64,
    pub(super) plow: bool,
    pub(super) split: bool,
    /// The four groups in paper inches.
    pub(super) spacing: [(f64, f64); GROUPS],
}

impl Base {
    pub(super) fn of(answer: &Value) -> Option<Base> {
        let text = |key: &str| answer.get(key).and_then(Value::as_str).map(str::to_owned);
        let number = |v: Option<&Value>| v.and_then(Value::as_f64).filter(|n| n.is_finite());
        let whole = |v: Option<&Value>| v.and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        let pair = |key: &str| -> Option<(f64, f64)> {
            let p = answer.get(key)?;
            Some((number(p.get("x"))?, number(p.get("y"))?))
        };
        let [first, second, third, fourth] = GROUP_KEYS;
        let jumps = answer.get("line_jumps")?;
        Some(Base {
            style: text("style")?,
            direction: text("direction"),
            separate: text("separate")?,
            overlap: text("overlap")?,
            appearance: text("appearance")?,
            jump_code: whole(jumps.get("code"))?,
            jump_style: whole(jumps.get("style"))?,
            factor_x: number(jumps.get("factor_x"))?,
            factor_y: number(jumps.get("factor_y"))?,
            plow: answer.get("plow")?.as_bool()?,
            split: answer.get("split")?.as_bool()?,
            spacing: [pair(first)?, pair(second)?, pair(third)?, pair(fourth)?],
        })
    }

    /// The jump list's choice a cell code is: 6 and over give no jump, as 0.
    pub(super) fn jump_to(&self) -> u32 {
        if self.jump_code <= 5 { self.jump_code } else { 0 }
    }

    /// The jump style list's choice a cell code is: 1 is an arc as 0 is, and a code the list has not is an arc.
    pub(super) fn jump_style(&self) -> u32 {
        if (2..=9).contains(&self.jump_style) { self.jump_style } else { 0 }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/routing/base/tests.rs"]
mod tests;
