//! The four sides, as the arrows of a shape and the directions of `connector.autoconnect` are.

use diacraft_engine::draw::route::Dir;
use egui::Key;

/// The four sides, as the arrows of a shape and the directions of `connector.autoconnect` are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Up,
    Down,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::Right, Side::Left, Side::Up, Side::Down];

    /// The word the engine's commands take.
    pub const fn word(self) -> &'static str {
        self.dir().word()
    }

    pub(super) const fn dir(self) -> Dir {
        match self {
            Side::Right => Dir::Right,
            Side::Left => Dir::Left,
            Side::Up => Dir::Up,
            Side::Down => Dir::Down,
        }
    }

    /// The side an arrow key of the drawing stands for.
    pub(super) fn of_key(key: Key) -> Option<Side> {
        match key {
            Key::ArrowRight => Some(Side::Right),
            Key::ArrowLeft => Some(Side::Left),
            Key::ArrowUp => Some(Side::Up),
            Key::ArrowDown => Some(Side::Down),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/connectors/autoconnect/side/tests.rs"]
mod tests;
