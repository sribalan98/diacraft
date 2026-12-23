//! What a metafile reads to: a display list in **frame coordinates**, which are device pixels with the origin at the frame's top-left
//! corner, x right and y down. `render` stretches the frame's rectangle onto the picture box and needs no knowledge of EMF.
//!
//! Paths are stored in 32-bit floats: a picture can hold a million items and the list is kept between frames. Every number in a
//! [`Picture`] is finite.

mod detail;
mod path;
mod picture;
mod report;

pub use detail::Detail;
pub use path::Path;
pub use picture::{
    BitmapItem, Cap, Clip, ClipPart, Drawn, Fill, Font, HAlign, Image, Item, Join, Kind, LinearPaint, Paint, PathItem, Picture, Placement,
    RadialPaint, Stroke, TextItem, VAlign,
};
pub use report::Report;

/// One step of a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(Pt),
    Line(Pt),
    Cubic(Pt, Pt, Pt),
    Close,
}

/// A point in frame coordinates.
pub type Pt = [f32; 2];
