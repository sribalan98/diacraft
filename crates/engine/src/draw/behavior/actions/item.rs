//! One item of a shape's menu.

use super::{AccessKey, Effect, Reason};

/// One item of a shape's menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The row's name.
    pub row: String,
    /// The row's `Menu` text as the cell holds it, and the label the menu shows: without its marks (`label`).
    pub menu: String,
    pub label: String,
    /// The character of the label that chooses the item while the menu is open.
    pub access: Option<AccessKey>,
    pub at_bottom: bool,
    pub checked: bool,
    /// A separator goes above the item.
    pub begins_group: bool,
    /// What the item would do, whether or not it can be chosen now.
    pub effect: Option<Effect>,
    /// The word of the behaviour the shape's built-in master declares for the row, where it is the row's: `effect` is then `None`.
    pub own: Option<&'static str>,
    /// Why it cannot be chosen; `None` for one that can.
    pub why: Option<Reason>,
    /// The items of its submenu, in the order it shows them. An item that has some opens them and runs nothing itself.
    pub submenu: Vec<Item>,
}

impl Item {
    /// Whether the item can be chosen.
    pub fn enabled(&self) -> bool {
        self.why.is_none()
    }

    /// The word of what the item would do.
    pub fn word(&self) -> Option<&'static str> {
        self.own.or_else(|| self.effect.map(Effect::word))
    }
}
