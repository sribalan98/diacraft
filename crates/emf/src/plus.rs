//! EMF+ records beside the GDI records, for an EMF+ Dual file (section I).
//!
//! **What this module makes**: the bytes of EMF+ records (MS-EMFPLUS §2.3), packed into `EMR_COMMENT` records ([`Comment`]) of at most [`MAX_COMMENT_BYTES`](crate::limits::MAX_COMMENT_BYTES)
//! bytes, cut only at a record's end: the header, settings and end of file, the GetDC record, path and pen objects,
//! `FillPath` and `DrawPath`, and the saves and clip paths of clips. Which item writes what, and when, is `dual.rs`'s.
//!
//! **Objects.** Three ids of the 64: [`id::PATH`], [`id::PEN`] and [`id::CLIP`]; EMF+ has no deletion, so an object written to an id replaces the one
//! there. Text has no EMF+ records: it is GDI in GetDC sections, as the reference app writes its own.
//! **Caps.** Every record is sized before it is made, and counts toward the caps on records and bytes ([`Out`]) and toward what DiaCraft's own reader spends
//! on the EMF+ half (`Out::charge_plus`).

mod comment;
mod data;
mod floats;
mod item;
mod objects;
mod pen;
mod unit;

pub(crate) use comment::Comment;
pub(crate) use data::Data;
pub(crate) use floats::Floats;
pub(crate) use item::Item;
pub(crate) use objects::Objects;
pub(crate) use pen::{CAP_FLAT, DASH_CAP_FLAT, Pen};
pub(crate) use unit::Unit;

use crate::records::Out;

/// `EmfPlusGraphicsVersion`: the signature `0xDBC01` and `GraphicsVersion1_1` (MS-EMFPLUS §2.2.2.19, §2.1.1.12).
pub(crate) const VERSION: u32 = 0xDBC0_1002;

/// EMF+ record types (MS-EMFPLUS §2.1.1.1), the ones the writer writes and no others.
pub(crate) mod pty {
    pub const HEADER: u16 = 0x4001;
    pub const END_OF_FILE: u16 = 0x4002;
    pub const GET_DC: u16 = 0x4004;
    pub const OBJECT: u16 = 0x4008;
    pub const FILL_PATH: u16 = 0x4014;
    pub const DRAW_PATH: u16 = 0x4015;
    pub const SET_ANTI_ALIAS_MODE: u16 = 0x401E;
    pub const SET_TEXT_RENDERING_HINT: u16 = 0x401F;
    pub const SET_INTERPOLATION_MODE: u16 = 0x4021;
    pub const SET_PIXEL_OFFSET_MODE: u16 = 0x4022;
    pub const SAVE: u16 = 0x4025;
    pub const RESTORE: u16 = 0x4026;
    pub const SET_WORLD_TRANSFORM: u16 = 0x402A;
    pub const SET_PAGE_TRANSFORM: u16 = 0x4030;
    pub const SET_CLIP_RECT: u16 = 0x4032;
    pub const SET_CLIP_PATH: u16 = 0x4033;
    pub const SET_CLIP_REGION: u16 = 0x4034;
}

/// The object ids the writer uses: 3 of the 64.
pub(crate) mod id {
    /// The path being drawn.
    pub const PATH: u8 = 0;
    /// The pen of the line being drawn.
    pub const PEN: u8 = 1;
    /// The path of a clip.
    pub const CLIP: u8 = 2;
    /// How many: the table [`super::Objects`] keeps.
    pub const COUNT: usize = 3;
}

/// Object types, in bits 8 to 14 of an `EmfPlusObject`'s flags (MS-EMFPLUS §2.1.1.22).
pub(crate) mod kind {
    pub const PEN: u16 = 2;
    pub const PATH: u16 = 3;
    /// The region of the clip reset at the end.
    pub const REGION: u16 = 4;
}

/// `PathPointType` values (MS-EMFPLUS §2.1.1.23, §2.1.2.6): a figure's start, the end of a line, a point of a cubic, and the flag that
/// closes the figure at its last point.
pub(crate) const POINT_START: u8 = 0x00;
pub(crate) const POINT_LINE: u8 = 0x01;
pub(crate) const POINT_BEZIER: u8 = 0x03;
pub(crate) const POINT_CLOSE: u8 = 0x80;

pub(crate) const CAP_SQUARE: i32 = 1;
pub(crate) const CAP_ROUND: i32 = 2;
pub(crate) const JOIN_BEVEL: i32 = 1;
pub(crate) const JOIN_ROUND: i32 = 2;
pub(crate) const JOIN_MITER_CLIPPED: i32 = 3;

/// Whether a dashed line's EMF+ pen carries its dashes; off, every dashed line is its dashes as figures
/// in the EMF+ half too.
pub(crate) const PEN_DASHES: bool = true;

pub(crate) const DASH_CAP_ROUND: i32 = 2;

/// The identity, and the world transforms of an item in inches and in English Metric Units (914,400 to the inch), each to the reference
/// device's pixels at 96 to the inch.
pub(crate) const IDENTITY: [f32; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `EmfPlusARGB` (MS-EMFPLUS §2.2.2.1): the bytes blue, green, red and alpha, the `u32` `0xAARRGGBB`. Straight, not premultiplied.
pub(crate) fn argb(c: diacraft_color::Rgba) -> u32 {
    (u32::from(c.a) << 24) | (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
}

/// The comment right after the EMF header: the `EmfPlusHeader` alone, Dual, made for a video display, at `dpi` dots to the inch
/// both ways (the display's logical DPI; nothing DiaCraft writes is measured in it).
pub(crate) fn header(out: &mut Out, dpi: u32) {
    let mut c = Comment::new();
    let mut d = Data::with_capacity(16);
    d.u32(VERSION).u32(1).u32(dpi).u32(dpi);
    // Flags bit 0x0001: the file is Dual.
    c.record(out, pty::HEADER, 0x0001, &d.0);
    c.flush(out);
}

/// The second comment, after the prologue (the reference app's second comment): the page unit pixel at scale 1, pixel centres at
/// half-integers, the identity, the clip intersected with the picture's frame of `w` by `h` px, the identity again, and `GetDC`, which
/// opens the first GetDC section.
pub(crate) fn settings(out: &mut Out, w: f32, h: f32) {
    let mut c = Comment::new();
    let mut d = Data::with_capacity(4);
    d.f32(1.0);
    // UnitTypePixel (2) in the low byte.
    c.record(out, pty::SET_PAGE_TRANSFORM, 0x0002, &d.0);
    // PixelOffsetModeHalf.
    c.record(out, pty::SET_PIXEL_OFFSET_MODE, 0x0004, &[]);
    c.record(out, pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0);
    let mut d = Data::with_capacity(16);
    d.f32(0.0).f32(0.0).f32(w).f32(h);
    // CombineModeIntersect (1) in flag bits 8 to 11.
    c.record(out, pty::SET_CLIP_RECT, 0x0100, &d.0);
    c.record(out, pty::SET_WORLD_TRANSFORM, 0, &matrix(&IDENTITY).0);
    c.record(out, pty::GET_DC, 0, &[]);
    c.flush(out);
}

/// The data of `SetWorldTransform`: the six numbers of the matrix.
fn matrix(m: &[f32; 6]) -> Data {
    let mut d = Data::with_capacity(24);
    for v in m {
        d.f32(*v);
    }
    d
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/plus/tests.rs"]
mod tests;
