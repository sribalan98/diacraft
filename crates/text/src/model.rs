//! What a layout is given: runs of text, each with the character and paragraph format the caller resolved for it, and the block's format.
//!
//! **Resolved values, not cells.** Everything here is a value as the ShapeSheet cell holds it after the caller has done the resolving:
//! a theme marker is already a face name or a colour, and a `Font` of 0 is already the empty name,
//! which asks for the default face. Lengths are paper inches, as the cells hold them:
//! text ignores the drawing scale, so the caller multiplies a block's drawing-unit width by `PageScale` over `DrawingScale` once,
//! and nothing here sees the scale. **Defaults** are the root style's values, which every file's root holds (of both batches), so a
//! format built with `Default` draws as a shape with no cell of its own does: 12 points, centred, lines at 120%.

mod block_format;
mod char_format;
mod para_format;
mod run;

pub use block_format::BlockFormat;
pub use char_format::CharFormat;
pub use diacraft_color::Rgba;
pub use para_format::{ParaFormat, TabStop};
pub use run::Run;

/// `Style` bits: one switch each, tested with AND and never by equality.
pub mod style {
    pub const BOLD: u8 = 1;
    pub const ITALIC: u8 = 2;
    pub const UNDERLINE: u8 = 4;
    pub const SMALL_CAPS: u8 = 8;
    /// Bold for complex script letters.
    pub(crate) const COMPLEX_BOLD: u8 = 16;
    /// Italic for complex script letters.
    pub(crate) const COMPLEX_ITALIC: u8 = 32;
}
