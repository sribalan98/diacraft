//! What can go wrong building a path, and what is reported when a row is skipped or drawn by a fallback rule.

mod warning;
mod warning_kind;

pub use warning::Warning;
pub use warning_kind::WarningKind;

/// A failure that stops a whole path: too much to draw, or a number that cannot be a size. A row that cannot be drawn is not an
/// error of the path: it is skipped, or drawn by the spec's fallback, and a [`Warning`] says so.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GeomError {
    /// A section holds more rows than `MAX_ROWS` (a hostile file may carry any number).
    #[error("a geometry section holds {rows} rows and at most {max} are drawn")]
    TooManyRows { rows: usize, max: usize },
    /// The path would hold more elements than `MAX_PATH_ELEMENTS`.
    #[error("the path would hold more than {max} elements")]
    PathTooLarge { max: usize },
    /// The splines of a section spent all the work they may (`build_row_draws`): a curve was skipped for it, and the path is shorter than the
    /// rows say, so the section is refused and not drawn short.
    #[error("the splines of the section spent all the work they may, and the path would be short of a curve")]
    SplineWorkSpent,
    /// `Width` or `Height` is not a finite number.
    #[error("the shape's width or height is not a finite number")]
    BadSize,
    /// A `POLYLINE` or `NURBS` constructor that cannot be read: a wrong count of arguments, a number that is not finite, or
    /// text that is not a call of that name (a wrong count evaluates to `#VALUE!`).
    #[error("the {name} constructor cannot be read: {problem}")]
    BadConstructor { name: &'static str, problem: &'static str },
}
