//! The type of a column: one of the eight Shape Data types, by the numbers of the `Type` cell.

/// The type of a column: one of the eight Shape Data types, by the numbers of the `Type` cell. A linked field takes its column's type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnType {
    #[default]
    String,
    FixedList,
    Number,
    Boolean,
    VariableList,
    Date,
    Duration,
    Currency,
}

impl ColumnType {
    pub const ALL: [ColumnType; 8] = [
        ColumnType::String,
        ColumnType::FixedList,
        ColumnType::Number,
        ColumnType::Boolean,
        ColumnType::VariableList,
        ColumnType::Date,
        ColumnType::Duration,
        ColumnType::Currency,
    ];

    /// The number of the `Type` cell, and of a file's `DataType`.
    pub const fn code(self) -> u8 {
        match self {
            ColumnType::String => 0,
            ColumnType::FixedList => 1,
            ColumnType::Number => 2,
            ColumnType::Boolean => 3,
            ColumnType::VariableList => 4,
            ColumnType::Date => 5,
            ColumnType::Duration => 6,
            ColumnType::Currency => 7,
        }
    }

    /// The type a number names; `None` outside the eight.
    pub fn from_code(code: u32) -> Option<ColumnType> {
        ColumnType::ALL.into_iter().find(|t| u32::from(t.code()) == code)
    }

    /// The word the commands use, the same as the Shape Data commands'.
    pub const fn word(self) -> &'static str {
        match self {
            ColumnType::String => "string",
            ColumnType::FixedList => "fixed_list",
            ColumnType::Number => "number",
            ColumnType::Boolean => "boolean",
            ColumnType::VariableList => "variable_list",
            ColumnType::Date => "date",
            ColumnType::Duration => "duration",
            ColumnType::Currency => "currency",
        }
    }

    /// The type a word names, in any case, with a space, a hyphen or an underscore between words.
    pub fn from_word(text: &str) -> Option<ColumnType> {
        let word = text.trim().to_ascii_lowercase().replace([' ', '-'], "_");
        ColumnType::ALL.into_iter().find(|t| t.word() == word)
    }

    /// Whether the values of such a column are numbers, which a key compares as numbers.
    pub const fn is_numeric(self) -> bool {
        matches!(self, ColumnType::Number | ColumnType::Duration | ColumnType::Currency)
    }
}
