//! Why a data source could not be read.

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("table limit exceeded: {0}")]
    Limit(&'static str),
    /// A table with more rows, columns or cells than a data source may hold: how many it has and how many it may have.
    #[error("the table has {found} {unit}; DiaCraft reads at most {most}")]
    TooMany { found: usize, unit: &'static str, most: usize },
    #[error("invalid table: {0}")]
    Invalid(&'static str),
    /// What is wrong in the record of a text file that starts on this line.
    #[error("line {line}: {problem}")]
    Line { line: usize, problem: &'static str },
    #[error("line {line} has {found} fields; the first line has {first}")]
    Fields { line: usize, found: usize, first: usize },
    #[error("the table has no data rows")]
    Empty,
    #[error("unknown table selection")]
    Selection,
    #[error("the field is missing")]
    MissingField,
    #[error("multiple columns have that heading; use the column index")]
    AmbiguousField,
    #[error("{0}")]
    Package(#[from] diacraft_opc::OpcError),
    #[error("{0}")]
    Xml(#[from] diacraft_opc::XmlError),
}
