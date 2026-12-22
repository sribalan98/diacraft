//! The manifest's inks that the ornaments paint with.

use diacraft_doc::{Cell, Value};

use crate::formatting::Rgb;

/// The manifest's inks that the ornaments paint with.
#[derive(Clone, Copy)]
pub(super) enum Ink {
    Paper,
    Black,
    Teal,
    Rust,
    Mist,
}

impl Ink {
    /// The ink as a colour.
    const fn rgb(self) -> Rgb {
        match self {
            Ink::Mist => Rgb(0xC3, 0xDC, 0xD6),
            Ink::Paper => Rgb(0xEF, 0xE9, 0xDC),
            Ink::Black => Rgb(0x0B, 0x0B, 0x0C),
            Ink::Teal => Rgb(0x00, 0x7A, 0x8C),
            Ink::Rust => Rgb(0xAE, 0x65, 0x49),
        }
    }

    /// The cell that holds it: the call and its value, as a formatting command writes a colour.
    pub(super) fn cell(self) -> Cell {
        let rgb = self.rgb();
        Cell::with_formula(&rgb.formula(), Some(Value::from_text(&rgb.hex())))
    }
}
