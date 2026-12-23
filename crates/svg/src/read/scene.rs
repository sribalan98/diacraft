//! What the walk of a drawing finds, in the pixels of the root viewport (y down), before it becomes shapes.

mod item;
mod line;

pub use item::{Alt, Axes, GroupItem, Item, Letters, Measured, Paint, Run, ShapeItem, TextItem, TextLine};
pub use line::Line;

use std::rc::Rc;

use diacraft_color::Rgba;
use kurbo::Vec2;

/// A colour with the share of it that is see-through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour {
    pub rgb: Rgba,
    pub trans: f64,
}

/// What a fill or a line is painted with.
#[derive(Clone, Debug, PartialEq)]
pub enum Ink {
    Solid(Colour),
    /// A linear gradient: the share along it of a point `p` of the viewport is `normal · p + offset`.
    Linear {
        normal: Vec2,
        offset: f64,
        stops: Rc<[(f64, Colour)]>,
    },
    /// A round gradient from the middle of the box.
    Radial {
        stops: Rc<[(f64, Colour)]>,
    },
}
