//! How the `direction` of an annotation that opens as its master turns its frame: a number of quarter turns clockwise.

use super::{icon_of, library_row};
use crate::model::figures::library;
use crate::style::{Direction, Key, Style};

/// How the `direction` of an annotation that opens as its master turns its frame: a number of quarter turns clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) struct Turned {
    /// 1 for `south`, 2 for `west`, 3 for `north`.
    quarters: u8,
}

impl Turned {
    /// How the style of a vertex turns its frame: `Some` for a shape the key table draws by a row that `turns` whose `direction` is one of the three that turn, a vertex with no member and
    /// no picture (`group`); `None` for every other shape and for a `direction` that turns nothing (a word that is none of the four reads as `east`, S-R5).
    pub(in crate::model) fn of(style: &Style, group: bool) -> Option<Turned> {
        let quarters = match style.direction() {
            Direction::East => return None,
            Direction::South => 1,
            Direction::West => 2,
            Direction::North => 3,
        };
        // A name that has no such row is left at once: this runs for each end of a connector too.
        library::find(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon)).filter(|row| row.turns())?;
        library_row(style, group).filter(|row| row.kind == library::Kind::Master && row.turns())?;
        Some(Turned { quarters })
    }

    /// The frame's size for the cell's `(w, h)`: the sides change places for a quarter turn or three.
    pub(in crate::model) fn size(self, (w, h): (f64, f64)) -> (f64, f64) {
        if self.quarters % 2 == 1 { (h, w) } else { (w, h) }
    }

    /// The frame's flips `(FlipX, FlipY)` for the file's `(flipH, flipV)`: draw.io changes them about for a quarter turn or three, mirrors, and then turns.
    pub(in crate::model) fn flips(self, (h, v): (bool, bool)) -> (bool, bool) {
        if self.quarters % 2 == 1 { (v, h) } else { (h, v) }
    }

    /// The turn in degrees, clockwise on the page.
    pub(in crate::model) fn degrees(self) -> f64 {
        f64::from(self.quarters) * 90.0
    }

    /// The quarter turns clockwise.
    pub(in crate::model) fn quarters(self) -> u8 {
        self.quarters
    }

    /// The word of the file's `direction` that this is, as `User.drawio_turned` keeps it.
    pub(super) fn word(self) -> &'static str {
        match self.quarters {
            1 => "south",
            2 => "west",
            _ => "north",
        }
    }
}
