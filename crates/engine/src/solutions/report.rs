//! Shape reports: a report reads the shapes of a page of one class and lists their text and Shape Data, and can place the list on the page as a table
//! (`docs/commands/file.md`, "Shape reports"). The commands are `report.list`, `report.run` and
//! `report.export` (`cmd/file/report.rs`); a drop of a report master runs its report and places nothing else (`cmd/shape.rs`); the
//! window's Review > Shape Reports opens the Reports dialog over the same commands.
//!
//! `defs.rs` holds the ten definitions (provisional), `scan.rs` one bounded scan of a page, `inventory.rs` the
//! rules of Inventory, which counts the shapes of a page by the name of their master (part E),
//! `table.rs` the table a run places and `export.rs` the report written to a CSV file. Not built: definitions
//! a person makes, changes, removes or browses for, a report written to a workbook, a web page or XML, and subtotals, grouping and sorting a person
//! chooses.

mod defs;
mod export;
mod inventory;
mod scan;
mod table;

pub use defs::{
    ASSET_REPORT, Column, DOOR_SCHEDULE, EQUIPMENT_LIST, INSTRUMENT_LIST, INVENTORY, MOVE_REPORT, Match, PIPELINE_LIST, REPORTS, Report, Rows,
    SPACE_REPORT, Section, Source, VALVE_LIST, WINDOW_SCHEDULE, find,
};
pub use export::{Exported, Limits, MAX_EXPORT_BYTES, Scope, export};
pub use inventory::kind_name;
pub use scan::{MAX_CELL_CHARS, MAX_REPORT_COLUMNS, MAX_REPORT_ROWS, MAX_REPORT_SHAPES, REPORT_ROW, Scanned, plain, scan};
pub use table::{Layout, MAX_LINES, Placed, layout, place};

pub(crate) use export::nothing_matched as nothing_exported;
pub(crate) use scan::nothing_matched;
