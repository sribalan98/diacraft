//! A colour of the designs.

use diacraft_doc::Cell;
use diacraft_doc::Value;

/// A colour of the designs. Each design lists the inks it may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Paper,
    Black,
    Teal,
    Mist,
    Rust,
    Ochre,
    /// The pale ink of the Sketch Paper's fibres and specks.
    Fibre,
}

impl Ink {
    /// The ink as `(red, green, blue)`.
    pub const fn rgb(self) -> (u8, u8, u8) {
        match self {
            Ink::Paper => (0xEF, 0xE9, 0xDC),
            Ink::Black => (0x0B, 0x0B, 0x0C),
            Ink::Teal => (0x00, 0x7A, 0x8C),
            Ink::Mist => (0xC3, 0xDC, 0xD6),
            Ink::Rust => (0xAE, 0x65, 0x49),
            Ink::Ochre => (0xCC, 0xA2, 0x52),
            Ink::Fibre => (0xD9, 0xCF, 0xBC),
        }
    }

    /// The ink as `#RRGGBB`.
    pub fn hex(self) -> String {
        let (r, g, b) = self.rgb();
        format!("#{r:02X}{g:02X}{b:02X}")
    }

    /// The cell that holds the ink: the call and its value, as the formatting commands write a colour.
    pub(crate) fn cell(self) -> Cell {
        let (r, g, b) = self.rgb();
        Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
    }
}
