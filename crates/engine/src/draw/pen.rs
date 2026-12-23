//! The drawing tools: Rectangle, Ellipse, Line, Freeform, Arc and Pencil (`docs/commands/draw.md` "The drawing tools").
//! **The pure part is here, and the
//! edit of the document is in `edit`.** A tool takes the points of a drag, in **paper inches on the page**, and gives `Drawn`: the rows of one path
//! as `CRow`s (in absolute coordinates), whether it is closed, and its box. `edit` makes a shape of it (`shape.draw`) or carries a shape's path on
//! from its end vertex (`continue`), each row written as the shares of the shape's box (`Width*0.25`).
//!
//! The rows are the specification's: an `Ellipse` row, an `ArcTo`, the Pencil's lines and arcs
//! (`pencil`) and the Freeform's one `NURBSTo` row (`freeform`). Only the Rectangle's tooltip names Shift;
//! the other keys are ours. **Every length is bounded before work is done** ([`MAX_STROKE_POINTS`],
//! [`MAX_PIECES`]), and a refusal says in words what was wrong.

pub mod vertices;

pub(crate) mod bounds;
pub(crate) mod edit;
mod freeform;
pub(crate) mod oned;
mod pencil;
mod renumber;
mod reverse;
mod settings;
mod shapes;

pub use edit::{Vertices, continuable};
pub use oned::is_drawn_line;
pub use settings::{DEFAULT_SMOOTHING, Settings};
pub use shapes::{square_corner, step_end};

use kurbo::Rect;
pub(crate) use settings::DEFAULT_TOLERANCE;

use super::shapeops::CRow;
use super::{MAX_COORD, Problem};

/// The most points one stroke may have. A window thins what the pointer gave to a point for every few screen points, so a stroke is a few hundred; a program may give more.
pub const MAX_STROKE_POINTS: usize = 5_000;

/// The most rows (lines and arcs) a Pencil stroke may be fitted with, so a scribble is refused and not cut into thousands of segments.
pub const MAX_PIECES: usize = 256;

/// The least a side of a rectangle or ellipse, and the least a line, an arc or a stroke is long, in inches: under it nothing is drawn (the press and release of a click).
pub const LEAST_SIDE: f64 = 1.0e-3;

/// A tool of Home, Tools, Drawing Tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Rectangle,
    Ellipse,
    Line,
    Freeform,
    Arc,
    Pencil,
}

/// What a tool drew: the rows of one path, in paper inches on the page.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Drawn {
    /// The rows in order: a move to the start, then the segments. An ellipse is its one `Ellipse` row.
    pub rows: Vec<CRow>,
    /// Whether the path ends where it began (it takes the fill, `NoFill` 0).
    pub closed: bool,
    /// The box round what the rows draw.
    pub rect: Rect,
}

/// What a tool would draw, for the preview of a drag: the outline as lines, in paper inches.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    /// One run of points, the path flattened.
    pub points: Vec<P>,
    /// Whether the path is closed.
    pub closed: bool,
    /// How many rows the shape would have (a line is two, a freeform stroke two, a pencil stroke one more for each segment).
    pub rows: usize,
}

/// A point of the page, in paper inches (`x` right, `y` up).
pub type P = (f64, f64);

impl Tool {
    /// The six tools in the order of the Drawing Tools menu.
    pub const ALL: [Tool; 6] = [Tool::Rectangle, Tool::Ellipse, Tool::Line, Tool::Freeform, Tool::Arc, Tool::Pencil];

    /// The word the command takes for the tool.
    pub const fn name(self) -> &'static str {
        match self {
            Tool::Rectangle => "rectangle",
            Tool::Ellipse => "ellipse",
            Tool::Line => "line",
            Tool::Freeform => "freeform",
            Tool::Arc => "arc",
            Tool::Pencil => "pencil",
        }
    }

    /// The tool a word names, in any case.
    pub fn from_name(word: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(word.trim()))
    }

    /// Whether the tool makes a path that has an end vertex to go on from (a line, arc, pencil or freeform stroke), as the rectangle and the ellipse do not.
    pub const fn goes_on(self) -> bool {
        matches!(self, Tool::Line | Tool::Freeform | Tool::Arc | Tool::Pencil)
    }
}

/// The points a stroke is read from: finite, within the page's reach, not too many.
fn checked(points: &[P]) -> Result<(), Problem> {
    if points.len() > MAX_STROKE_POINTS {
        return Err(Problem::bad(format!("a stroke has at most {MAX_STROKE_POINTS} points, and this has {}", points.len())));
    }
    if points.len() < 2 {
        return Err(Problem::bad("a stroke needs at least two points: where it began and where it ended"));
    }
    if points.iter().any(|(x, y)| !(x.is_finite() && y.is_finite() && x.abs() <= MAX_COORD && y.abs() <= MAX_COORD)) {
        return Err(Problem::bad(format!("every point of a stroke must be a number within {MAX_COORD} of the page's origin")));
    }
    Ok(())
}

/// The settings a caller gave, checked.
fn checked_settings(s: &Settings) -> Result<(), Problem> {
    if !(s.tolerance.is_finite() && s.tolerance >= 1.0e-4 && s.tolerance <= 10.0) {
        return Err(Problem::bad("`tolerance` must be a number of inches from 0.0001 to 10"));
    }
    if !(s.smoothing.is_finite() && (0.0..=1.0).contains(&s.smoothing)) {
        return Err(Problem::bad("`smoothing` must be a number from 0 to 1"));
    }
    Ok(())
}

/// What `tool` draws for the stroke `points` (paper inches) under `settings`. The rectangle, ellipse, line and arc tools read the first and the last point (the two ends of a drag); the
/// pencil and the freeform tool read the whole stroke. A stroke too short, too long, or with a point that is no number, and a drag that makes nothing (a click), are refused in words.
pub(crate) fn draw(tool: Tool, points: &[P], settings: &Settings) -> Result<Drawn, Problem> {
    checked(points)?;
    checked_settings(settings)?;
    match tool {
        Tool::Rectangle | Tool::Ellipse | Tool::Line | Tool::Arc => {
            let (Some(first), Some(last)) = (points.first().copied(), points.last().copied()) else {
                return Err(Problem::bad("a stroke needs at least two points"));
            };
            shapes::by_drag(tool, first, last, settings.shift)
        }
        Tool::Pencil => {
            let points = shapes::straightened(points, settings.shift)?;
            pencil::draw(&points, settings.tolerance)
        }
        Tool::Freeform => {
            let points = shapes::straightened(points, settings.shift)?;
            freeform::draw(&points, settings.tolerance, settings.smoothing)
        }
    }
}

/// What `tool` would draw for the stroke, as an outline (the preview of a drag, which asks what the release would make); `None` when it would make nothing or refuse.
pub fn outline(tool: Tool, points: &[P], settings: &Settings) -> Option<Outline> {
    let drawn = draw(tool, points, settings).ok()?;
    Some(Outline { points: bounds::flatten(&drawn.rows), closed: drawn.closed, rows: drawn.rows.len() })
}

/// Whether what `tool` draws for the stroke `points` is a **line with two ends**: a 1-D shape, an open path of one segment. `shape.draw` takes `begin` and `end`, which glue
/// those ends, for such a shape only, so the window asks this before it names them.
pub fn draws_a_line(tool: Tool, points: &[P], settings: &Settings) -> bool {
    draw(tool, points, settings).is_ok_and(|drawn| edit::one_d_of(&drawn).is_some())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/pen/tests.rs"]
mod tests;
