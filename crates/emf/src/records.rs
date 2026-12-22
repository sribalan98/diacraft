//! The bytes of the file: records laid end to end, each a whole number of 4-byte words, little-endian, held to the byte, record and
//! point caps as they are written.
//!
//! **An EMF+ Dual file** is held to a second count beside them: the points a player of EMF+ reads (its path objects, and the GDI
//! records of GetDC sections), and what DiaCraft's own reader spends when it plays that half (its EMF+ records, every EMF record's words, and
//! the GDI records of the sections).

mod out;
mod rec;

pub(crate) use out::Out;
pub(crate) use rec::Rec;

/// Record types (MS-EMF §2.1.1), the ones the writer writes and no others.
pub(crate) mod ty {
    pub const HEADER: u32 = 1;
    pub const POLYBEZIER: u32 = 2;
    pub const POLYGON: u32 = 3;
    pub const POLYLINE: u32 = 4;
    pub const POLYBEZIERTO: u32 = 5;
    pub const POLYLINETO: u32 = 6;
    pub const POLYPOLYGON: u32 = 8;
    pub const SETWINDOWEXTEX: u32 = 9;
    pub const SETWINDOWORGEX: u32 = 10;
    pub const SETVIEWPORTEXTEX: u32 = 11;
    pub const SETVIEWPORTORGEX: u32 = 12;
    pub const EOF: u32 = 14;
    pub const SETMAPMODE: u32 = 17;
    pub const SETBKMODE: u32 = 18;
    pub const SETPOLYFILLMODE: u32 = 19;
    pub const SETSTRETCHBLTMODE: u32 = 21;
    pub const SETTEXTALIGN: u32 = 22;
    pub const SETTEXTCOLOR: u32 = 24;
    pub const MOVETOEX: u32 = 27;
    pub const SAVEDC: u32 = 33;
    pub const RESTOREDC: u32 = 34;
    pub const MODIFYWORLDTRANSFORM: u32 = 36;
    pub const SELECTOBJECT: u32 = 37;
    pub const CREATEPEN: u32 = 38;
    pub const CREATEBRUSHINDIRECT: u32 = 39;
    pub const DELETEOBJECT: u32 = 40;
    pub const BEGINPATH: u32 = 59;
    pub const ENDPATH: u32 = 60;
    pub const CLOSEFIGURE: u32 = 61;
    pub const FILLPATH: u32 = 62;
    pub const SELECTCLIPPATH: u32 = 67;
    pub const COMMENT: u32 = 70;
    pub const EXTSELECTCLIPRGN: u32 = 75;
    pub const STRETCHDIBITS: u32 = 81;
    pub const EXTCREATEFONTINDIRECTW: u32 = 82;
    pub const EXTTEXTOUTW: u32 = 84;
    pub const POLYBEZIER16: u32 = 85;
    pub const POLYGON16: u32 = 86;
    pub const POLYLINE16: u32 = 87;
    pub const POLYPOLYGON16: u32 = 91;
    pub const ALPHABLEND: u32 = 114;
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/records/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/emf/src/records/kani_k10.rs"]
mod kani_k10;
