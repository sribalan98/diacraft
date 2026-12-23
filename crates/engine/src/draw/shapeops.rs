//! Shape operations: Union, Combine, Fragment, Intersect and Subtract, Join and Trim, and Offset and Fit Curve (`docs/commands/draw.md` "Shape
//! operations" and "Offset and Fit Curve").
//!
//! The areas are worked out by `craft-pathops`, the Craft apps' path library, through [`ops`], which takes and gives `kurbo::BezPath`s and knows no
//! document (so the pure part can move to the layer-2 `pathops` crate); Join, Trim, Offset and Fit Curve work on the operands' paths ([`runs`]). The
//! steps of a command, so that a refusal changes nothing: [`operand::validate`]; [`operand::read`] in the container's coordinates,
//! counted against [`Budget`] before any section is merged; [`ops`] near the origin, its refusals in words; [`rows`] and [`look`];
//! [`apply`], which deletes the originals by the engine's own delete and puts the made shapes at the front, in one undo step.

mod apply;
mod args;
mod budget;
mod carry;
mod fit;
mod join;
mod look;
mod offset;
mod operand;
mod ops;
mod rows;
mod runs;
mod snap;
mod ties;
mod touch;
mod trim;

pub use apply::{Made, check, run, run_with};
pub use args::Args;

pub(crate) use operand::MAX_OPERANDS;

/// What the drawing tools (`draw/pen.rs`) share with Combine's writer: a row of any kind in absolute coordinates, written as the shares of a box (`carry::drawn_row_of`), and read
/// back from a shape's rows (`carry::carry`).
pub(crate) use budget::Budget;
pub(crate) use carry::{CRow, NurbsKnots, carry, closing_row_of, drawn_row_of, rel_row_of, tie_to_first};
pub(crate) use operand::why_not;
pub(crate) use ops::only_path;
pub(super) use ops::{may_cover_area, sweep_limits};
pub(crate) use rows::{Frame, share_of, share_text};

use kurbo::Point;

use self::args::{MAX_REACH, MAX_WORK_EXTENT};

// ---- the limits (SHAPEOPS-CAPS) ------------------------------------------------------------------------------------------

/// The most shapes one command produces: a Fragment past it is refused. Ours, not the reference app's.
const MAX_PRODUCED: usize = 10_000;

/// The most `Geometry` sections one shape may have, counted over the shape, its master and its styles before any is merged, to be an operand at all.
pub(crate) const MAX_SECTIONS_PER_SHAPE: usize = 1_024;

/// The most cells and rows that one command writes of the first shape's formatting into the shapes it makes, counted as what each shape is given times the shapes made,
/// before any shape is built (SHAPEOPS-CAPS): the cells the first shape holds itself (up to the 97 of its families) and its frame's, and the rows and cells of its
/// formatting sections (its gradients and, where a command gives text, its text's rows). The sections are shared, so they are held once in memory, but a file written from
/// the drawing writes them for each shape and the cells are held by each. A plain shape with a gradient of five stops (three cells each) under 10,000 pieces is about
/// 400,000, and the recalculation that follows holds about a kilobyte for each cell, which a million cells fill.
pub(crate) const MAX_LOOK_UNITS: usize = 500_000;

// ---- the precision (SHAPEOPS-PRECISION) --------------------------------------------------------------------------------

/// The refit tolerance and sliver width handed to the path library: curved edges of a result stay within 1E-4 of the exact one, and this is a tenth of it.
pub(crate) const PRECISION: f64 = 1.0e-5;

/// Two points this close are one: a path's ends, the ends of paths that abut, and the vertices of a result. Units
/// are the cells' own, which are inches on a page of the default scale.
pub(crate) const MERGE: f64 = 1.0e-5;

/// A region of less area than this is dropped, in square cell units.
pub(crate) const MIN_AREA: f64 = 1.0e-8;

/// The nine operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    /// One shape with the outline of all.
    Union,
    /// One shape with a section for each section of each original.
    Combine,
    /// One shape for each region of the shapes laid together.
    Fragment,
    /// One shape for the area every operand covers.
    Intersect,
    /// The first shape less the area the others cover.
    Subtract,
    /// One shape holding the paths of all, those that abut chained into one section.
    Join,
    /// One shape for each stretch of the paths between the places they cross or touch.
    Trim,
    /// Parallel paths on each side of each path, the originals kept.
    Offset,
    /// Fewer segments within a tolerance, each shape changed in place.
    FitCurve,
}

impl Op {
    /// The command's id.
    pub const fn id(self) -> &'static str {
        match self {
            Op::Union => "shape.union",
            Op::Combine => "shape.combine",
            Op::Fragment => "shape.fragment",
            Op::Intersect => "shape.intersect",
            Op::Subtract => "shape.subtract",
            Op::Join => "shape.join",
            Op::Trim => "shape.trim",
            Op::Offset => "shape.offset",
            Op::FitCurve => "shape.fit_curve",
        }
    }

    /// The fewest shapes the command takes: Fragment, Trim, Offset and Fit Curve take one, the others two.
    pub const fn fewest(self) -> usize {
        match self {
            Op::Fragment | Op::Trim | Op::Offset | Op::FitCurve => 1,
            Op::Union | Op::Combine | Op::Intersect | Op::Subtract | Op::Join => 2,
        }
    }

    /// The name the command is called by in a message.
    pub const fn name(self) -> &'static str {
        match self {
            Op::Union => "Union",
            Op::Combine => "Combine",
            Op::Fragment => "Fragment",
            Op::Intersect => "Intersect",
            Op::Subtract => "Subtract",
            Op::Join => "Join",
            Op::Trim => "Trim",
            Op::Offset => "Offset",
            Op::FitCurve => "Fit Curve",
        }
    }

    /// Whether every operand must have a fill area: Union, Intersect and Subtract do; Combine takes any path, and Fragment needs one operand with a fill
    /// area and takes paths of the others.
    pub(crate) const fn needs_fill_area(self) -> bool {
        matches!(self, Op::Union | Op::Intersect | Op::Subtract)
    }

    /// Whether the command deletes the operand at place `k` of the shapes named: Union, Combine, Fragment, Intersect, Join and Trim delete them all, Subtract all but the
    /// first, and Offset and Fit Curve none (Offset keeps the originals, R38, and Fit Curve changes them in place).
    pub(crate) const fn deletes(self, k: usize) -> bool {
        match self {
            Op::Union | Op::Combine | Op::Fragment | Op::Intersect | Op::Join | Op::Trim => true,
            Op::Subtract => k != 0,
            Op::Offset | Op::FitCurve => false,
        }
    }

    /// Whether the command changes the vertices of the operand at place `k`: Subtract's first shape, and every shape of Fit Curve.
    pub(crate) const fn edits_vertices(self, k: usize) -> bool {
        match self {
            Op::Subtract => k == 0,
            Op::FitCurve => true,
            Op::Union | Op::Combine | Op::Fragment | Op::Intersect | Op::Join | Op::Trim | Op::Offset => false,
        }
    }

    /// Whether a shape the command makes holds the first shape's text: Union, Combine, Intersect and Join do; Fragment, Trim and Offset make shapes with none.
    pub(crate) const fn gives_text(self) -> bool {
        matches!(self, Op::Union | Op::Combine | Op::Intersect | Op::Join)
    }
}

/// The cell of a hash [`MERGE`] wide that the point `p` falls in.
#[expect(clippy::cast_possible_truncation, reason = "the cell is floored and saturates at i64's range")]
pub(super) fn cell_of(p: Point) -> (i64, i64) {
    // The casts saturate: a point so far out that its cell is the last one is looked at with the others there, and the test of the distance is exact.
    ((p.x / MERGE).floor() as i64, (p.y / MERGE).floor() as i64)
}

/// The area each of the top-level shapes of a page covers, in the page's coordinates (inches), for the check of overlapping shapes: see [`operand::fill_areas`].
pub(crate) fn fill_areas(doc: &diacraft_doc::Document, shapes: &[(u32, diacraft_doc::ShapeRef)]) -> Vec<Option<kurbo::BezPath>> {
    operand::fill_areas(doc, shapes)
}

/// The area two fills share, in square inches, or `None` when the path library refuses them (a shape it cannot work on shares nothing a check can measure).
pub(crate) fn shared_area(a: &kurbo::BezPath, b: &kurbo::BezPath) -> Option<f64> {
    use kurbo::Shape as _;
    ops::intersect(&[a.clone(), b.clone()]).ok().map(|common| common.area().abs())
}
