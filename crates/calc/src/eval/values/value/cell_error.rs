//! An error value.

/// An error value. [`CellError::Name`] is outside MS-VSDX's list; files hold it in `E` (17 cells),
/// and a reader keeps it, but nothing here makes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CellError {
    /// `#DIV/0!`.
    DivZero,
    /// `#VALUE!`.
    Value,
    /// `#REF!`.
    Ref,
    /// `#NUM!`.
    Num,
    /// `#N/A`.
    Na,
    /// `#DIM!`.
    Dim,
    /// `#NAME?`.
    Name,
}

impl CellError {
    /// Every error, once.
    pub const ALL: [CellError; 7] =
        [CellError::DivZero, CellError::Value, CellError::Ref, CellError::Num, CellError::Na, CellError::Dim, CellError::Name];

    /// The spelling `E` holds.
    pub fn text(self) -> &'static str {
        match self {
            CellError::DivZero => "#DIV/0!",
            CellError::Value => "#VALUE!",
            CellError::Ref => "#REF!",
            CellError::Num => "#NUM!",
            CellError::Na => "#N/A",
            CellError::Dim => "#DIM!",
            CellError::Name => "#NAME?",
        }
    }

    /// A short class name for reports: no formula text and no value, only the kind of failure.
    pub fn class(self) -> &'static str {
        match self {
            CellError::DivZero => "div0",
            CellError::Value => "value",
            CellError::Ref => "ref",
            CellError::Num => "num",
            CellError::Na => "na",
            CellError::Dim => "dim",
            CellError::Name => "name",
        }
    }

    /// The error a text names: the spelling of R55, and the others of D1 (`#N/A!`, `#NA!`, `#NUM`, `#DIV/0`). `None` for any other text.
    pub fn from_text(text: &str) -> Option<CellError> {
        let t = text.trim();
        Some(match t {
            "#DIV/0!" | "#DIV/0" => CellError::DivZero,
            "#VALUE!" | "#VALUE" => CellError::Value,
            "#REF!" | "#REF" => CellError::Ref,
            "#NUM!" | "#NUM" => CellError::Num,
            "#N/A" | "#N/A!" | "#NA!" | "#NA" => CellError::Na,
            "#DIM!" | "#DIM" => CellError::Dim,
            "#NAME?" | "#NAME" => CellError::Name,
            _ => return None,
        })
    }
}
