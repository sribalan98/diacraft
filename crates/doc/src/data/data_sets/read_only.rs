//! Why a data set read from a file is read only: it is shown, its links can be removed and none can be made, and it cannot be refreshed.

/// Why a data set read from a file is read only: it is shown, its links can be removed and none can be made, and it cannot be refreshed. A save writes its connection, the attributes
/// of its `DataRecordSet` and its rows as they were read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOnly {
    /// Its connection is not one of a workbook or a text file, or it names none.
    Connection,
    /// Its command is not one DiaCraft runs.
    Query,
    /// A column has a type that is not one of the eight.
    ColumnType,
    /// Its rows could not be read from the file.
    Rows,
    /// The file has no part with its rows.
    NoRows,
}

impl ReadOnly {
    pub const ALL: [ReadOnly; 5] = [ReadOnly::Connection, ReadOnly::Query, ReadOnly::ColumnType, ReadOnly::Rows, ReadOnly::NoRows];

    /// The word DiaCraft's own files and the commands use.
    pub const fn word(self) -> &'static str {
        match self {
            ReadOnly::Connection => "connection",
            ReadOnly::Query => "query",
            ReadOnly::ColumnType => "column_type",
            ReadOnly::Rows => "rows",
            ReadOnly::NoRows => "no_rows",
        }
    }

    pub fn from_word(text: &str) -> Option<ReadOnly> {
        ReadOnly::ALL.into_iter().find(|r| r.word() == text)
    }

    /// What a person is told of why the data set cannot be refreshed.
    pub const fn tip(self) -> &'static str {
        match self {
            ReadOnly::Connection => "this data set's connection is not one DiaCraft reads",
            ReadOnly::Query => "this data set's query is not one DiaCraft runs",
            ReadOnly::ColumnType => "this data set has a column of a type DiaCraft does not read",
            ReadOnly::Rows | ReadOnly::NoRows => "DiaCraft could not read this data set's rows from the file",
        }
    }

    /// Whether the rows the data set shows are the file's: a data set whose rows could not be read shows none, and its links name rows it does not hold.
    pub const fn rows_read(self) -> bool {
        matches!(self, ReadOnly::Connection | ReadOnly::Query | ReadOnly::ColumnType)
    }
}
