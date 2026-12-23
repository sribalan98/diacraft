//! What a [`FileWork`](super::file_work::FileWork) read, for the command that runs next or for the step of the wizard that asked.

use std::collections::BTreeMap;
use std::fmt;

use diacraft_data::Table;
use serde_json::Value;

use super::data_link::{ImportRead, PreviewRead};
use super::data_refresh::{RefreshRead, SourceRead};
use crate::error::{Result, internal};
use crate::file::FileStamp;
use crate::org_import::{ChartRead, EmployeeSource};

/// What a [`FileWork`](super::file_work::FileWork) read: the parsed files, or why they could not be read.
pub struct FilesRead {
    command: &'static str,
    params: Value,
    half: ReadHalf,
}

/// What the reading half of each command gives the half that changes the drawing.
pub(crate) enum ReadHalf {
    Preview(Result<PreviewRead>),
    Import(Result<ImportRead>),
    Refresh(RefreshRead),
    Source(Result<SourceRead>),
    Chart(Result<Option<ChartRead>>),
    Employees(Result<EmployeeSource>),
    EmployeeTable(Result<Table>),
}

impl FilesRead {
    pub(super) fn new(command: &'static str, params: Value, half: ReadHalf) -> FilesRead {
        FilesRead { command, params, half }
    }

    /// The id of the command the files were read for.
    #[must_use]
    pub fn command(&self) -> &'static str {
        self.command
    }

    /// How the file of a `data.preview` looked when it was read, for a program that keeps the answer; `None` for bytes in the call, for a file that could not be read and for another command.
    #[must_use]
    pub fn stamp(&self) -> Option<FileStamp> {
        match &self.half {
            ReadHalf::Preview(Ok(read)) => read.stamp,
            _ => None,
        }
    }

    /// How many columns and rows a `data.import` brings in, or why the file cannot be imported.
    pub fn imported_size(&self) -> Result<(usize, usize)> {
        match &self.half {
            ReadHalf::Import(Ok(read)) => Ok(read.size()),
            ReadHalf::Import(Err(refusal)) => Err(refusal.clone()),
            _ => Err(internal(self.command, "no import was read")),
        }
    }

    /// The employee file [`FileWork::employees`](super::file_work::FileWork::employees) opened.
    pub fn into_employees(self) -> Result<EmployeeSource> {
        match self.half {
            ReadHalf::Employees(read) => read,
            _ => Err(internal(self.command, "no employee file was opened")),
        }
    }

    /// The table [`FileWork::employee_table`](super::file_work::FileWork::employee_table) read.
    pub fn into_employee_table(self) -> Result<Table> {
        match self.half {
            ReadHalf::EmployeeTable(read) => read,
            _ => Err(internal(self.command, "no employee table was read")),
        }
    }

    /// What was read, for a call of `command` with `params`; `None` for a call it was not read for. The page a call links on has no part in the reading, and may have changed since.
    pub(crate) fn for_call(self, command: &str, params: &Value) -> Option<ReadHalf> {
        let late: &[&str] = match command {
            "data.import" => &["quick_link", "page"],
            "data.refresh" => &["autolink", "page"],
            _ => &[],
        };
        (self.command == command && without(&self.params, late) == without(params, late)).then_some(self.half)
    }
}

impl fmt::Debug for FilesRead {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilesRead").field("command", &self.command).finish_non_exhaustive()
    }
}

/// The parameters given, but for those of `late`.
fn without<'a>(params: &'a Value, late: &[&str]) -> BTreeMap<&'a str, &'a Value> {
    let given = params.as_object().into_iter().flatten().map(|(key, value)| (key.as_str(), value));
    given.filter(|(key, value)| !late.contains(key) && !value.is_null()).collect()
}
