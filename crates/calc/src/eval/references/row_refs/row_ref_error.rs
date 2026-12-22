//! Why a text was not read or could not be given a new row.

/// Why a text was not read or could not be given a new row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowRefError {
    /// The budget ran out: the text is longer than the work the caller allowed.
    BudgetSpent,
    /// A row number in a reference does not fit 4,294,967,295; `at` is the byte where its digits start.
    NumberTooLarge { at: usize },
    /// The section is none that this scanner reads.
    UnknownSection(String),
    /// The row a map gave cannot be written: why.
    Unwritable(String),
}

impl std::fmt::Display for RowRefError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RowRefError::BudgetSpent => {
                f.write_str("the formula is too long to look through for references to the rows of a section (the work budget is spent)")
            }
            RowRefError::NumberTooLarge { at } => write!(f, "a row number in a reference is larger than {} (at byte {at})", u32::MAX),
            RowRefError::UnknownSection(name) => write!(f, "references to the rows of the section `{name}` are not read"),
            RowRefError::Unwritable(why) => write!(f, "a reference cannot be written: {why}"),
        }
    }
}

impl std::error::Error for RowRefError {}
