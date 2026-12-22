//! Helpers of the table model and the CSV writer that the tests read and the program does not.

use crate::{ColumnType, Writer};

impl ColumnType {
    /// The `Type` of a Shape Data field of this type.
    pub const fn shape_data_type(self) -> u8 {
        match self {
            Self::String => 0,
            Self::Number => 2,
            Self::Boolean => 3,
            Self::Date => 5,
        }
    }
}

impl Writer {
    /// The bytes held so far, the byte order mark included.
    pub fn byte_len(&self) -> usize {
        self.out.len()
    }
}
