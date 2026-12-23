//! One row of the presentation mode's menu: its label, right end, tick, state and name.

use super::Trail;

/// One row of the mode's menu: its label, what its right end shows, whether it can be ticked, whether it works and its name.
pub(super) struct Row<'a> {
    pub(super) label: &'a str,
    pub(super) trail: Trail<'a>,
    pub(super) ticked: Option<bool>,
    pub(super) enabled: bool,
    pub(super) name: &'a str,
}

impl<'a> Row<'a> {
    /// A row of the menu.
    pub(super) fn new(label: &'a str, trail: Trail<'a>, ticked: Option<bool>, enabled: bool, name: &'a str) -> Row<'a> {
        Row { label, trail, ticked, enabled, name }
    }
}
