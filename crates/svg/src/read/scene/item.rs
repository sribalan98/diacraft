//! An item the walk finds: a shape, a text or a group.

use std::rc::Rc;

use kurbo::{BezPath, Point, Vec2};

use crate::read::scene::{Colour, Ink, Line};
use crate::read::style::Anchor;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paint {
    pub fill: Option<Ink>,
    pub line: Option<Line>,
}

/// The title and the description of an element (alt text).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Alt {
    pub title: Option<String>,
    pub description: Option<String>,
}

/// How an element's own axes lie in the viewport: where its x axis points, and whether they are mirrored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axes {
    pub x: Vec2,
    pub mirrored: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShapeItem {
    pub path: BezPath,
    /// A circle or an ellipse: its centre and the images of its two radii.
    pub ellipse: Option<(Point, Vec2, Vec2)>,
    pub axes: Axes,
    pub paint: Paint,
    pub alt: Alt,
}

/// A run of letters of one look.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub text: String,
    pub family: Option<Rc<str>>,
    /// The size in pixels.
    pub size: f64,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub colour: Colour,
}

/// A line of a text block: its runs, and how far below the block's first baseline its baseline is, in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    pub runs: Vec<Run>,
    pub below: f64,
}

/// The positions an element gave its letters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letters {
    /// Where the last one starts, as a distance along the axis from the viewport's origin.
    pub end: f64,
    /// Whether there was more than one.
    pub several: bool,
}

/// The room the letters of a label take, measured by the caller in the faces the drawing is set in. The label's box is then that wide, where it is otherwise as wide as its letters are likely to
/// be, and none of its lines is ever broken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    /// The width of the box, in pixels of the viewport.
    pub width: f64,
    /// Viewport pixels to a pixel of the letters' size: the drawing scale of the page the label goes on, 1 for a page of full size.
    pub scale: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextItem {
    pub lines: Vec<TextLine>,
    pub anchor: Anchor,
    /// Where the first baseline begins (or its middle or end, by the anchor), in viewport pixels.
    pub origin: Point,
    pub axes: Axes,
    pub right_to_left: bool,
    /// Where the letters were placed, when the element gave positions for them.
    pub letters: Option<Letters>,
    /// The room its letters take, when the caller has measured it.
    pub measured: Option<Measured>,
    pub alt: Alt,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupItem {
    pub items: Vec<Item>,
    pub alt: Alt,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Shape(Box<ShapeItem>),
    Text(Box<TextItem>),
    Group(Box<GroupItem>),
}

impl Item {
    /// The alt text the item carries.
    pub fn alt_mut(&mut self) -> &mut Alt {
        match self {
            Item::Shape(s) => &mut s.alt,
            Item::Text(t) => &mut t.alt,
            Item::Group(g) => &mut g.alt,
        }
    }
}
