//! How one manager's reports are set out (the choices of Arrange Subordinates).

use super::super::place_code;
use diacraft_layout::Align;
use diacraft_layout::Direction;
use diacraft_layout::Side;
use diacraft_layout::Style;

/// The arrangements, in the order of the menu.
pub(crate) const ARRANGEMENTS: [Arrangement; 4] =
    [Arrangement::Horizontal, Arrangement::VerticalRight, Arrangement::VerticalLeft, Arrangement::Inherit];

/// How one manager's reports are set out (the choices of Arrange Subordinates).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Arrangement {
    /// The page's choice (`ShapePlaceStyle` 0).
    Inherit,
    /// Side by side under the manager.
    Horizontal,
    /// In a column, a space to the right of the manager's middle line (for a flow across the page: below it).
    VerticalRight,
    /// In a column to the left (for a flow across the page: above).
    VerticalLeft,
}

impl Arrangement {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Arrangement::Inherit => "inherit",
            Arrangement::Horizontal => "horizontal",
            Arrangement::VerticalRight => "vertical_right",
            Arrangement::VerticalLeft => "vertical_left",
        }
    }

    pub(crate) fn parse(word: &str) -> Option<Arrangement> {
        ARRANGEMENTS.into_iter().find(|a| a.name() == word)
    }

    /// The `ShapePlaceStyle` code that holds it, in a chart that flows `flow`.
    pub(super) fn code(self, flow: Direction) -> u8 {
        match self {
            Arrangement::Inherit => 0,
            Arrangement::Horizontal => place_code(Style::Hierarchy(flow, Align::Center)),
            Arrangement::VerticalRight => place_code(Style::CompactTree { run: Side::Down, level: Side::Right }),
            Arrangement::VerticalLeft => place_code(Style::CompactTree { run: Side::Down, level: Side::Left }),
        }
    }

    /// What a `ShapePlaceStyle` code says (0 and 15: the page's; 1 to 6 and 16 to 27: across; 7 to 14: hanging, to the right for levels that go right or down, else to the left).
    pub(super) fn of_code(code: u8) -> Arrangement {
        match code {
            7..=14 => match super::super::style_of_code(code) {
                Style::CompactTree { level: Side::Left | Side::Up, .. } => Arrangement::VerticalLeft,
                _ => Arrangement::VerticalRight,
            },
            1..=6 | 16..=27 => Arrangement::Horizontal,
            _ => Arrangement::Inherit,
        }
    }
}
