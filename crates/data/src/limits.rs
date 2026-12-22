//! The bounds of what a data source may hold: rows, columns, cells, sheets, names and styles.

/// Counts include the header row and every blank in a rectangular selection.
pub const MAX_ROWS: usize = 16_384;
pub const MAX_COLUMNS: usize = 256;
pub const MAX_CELLS: usize = 262_144;
pub const MAX_CELL_BYTES: usize = 65_536;
pub const MAX_TABLE_TEXT_BYTES: usize = 16 << 20;
pub const MAX_SHEETS: usize = 64;
/// Maximum number of defined names (in addition to the sheet list).
pub const MAX_DEFINED_NAMES: usize = 256;
/// The most number formats, and the most cell styles, read from a workbook.
pub const MAX_CELL_STYLES: usize = 65_536;
