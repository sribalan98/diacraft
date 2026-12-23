//! **A data file read beside the session.** A command that reads a data file has two halves: the one that reads and parses the file, which may take long, and the one that changes the drawing. A
//! program that must not wait asks [`Session::file_work`] for the first, runs it on any thread ([`FileWork::run`]), hands what it read to the session ([`Session::hold_files_read`]) and runs
//! the command, which then reads nothing. The command alone does both in a row, with the same answer and the same refusals.
//!
//! **The file is read under the automation roots of the thread that runs the work**, so a program takes its scope with it (`file_access::ScopeHandle`).

use std::path::PathBuf;
use std::sync::Arc;

use diacraft_doc::data_sets::DataSet;
use serde_json::Value;

use super::data_link::read_file;
use super::data_refresh::{self, SetAsked, SourceAsked};
use super::files_read::{FilesRead, ReadHalf};
use crate::Session;
use crate::cmd::{checked_params, find_command};
use crate::data_refresh::FileMemory;
use crate::error::{EngineError, Result, bad, shown};
use crate::org_import::{self, EmployeeSource};

/// The reading half of a command that reads data files, or of a step of the organization chart wizard. It holds nothing of the session: it runs on any thread.
pub struct FileWork {
    command: &'static str,
    params: Value,
    half: Half,
}

/// What a work reads, with the copies of the session's that it needs.
enum Half {
    Preview,
    Import,
    Refresh(FileMemory, Vec<SetAsked>),
    Source(FileMemory, SourceAsked),
    Chart,
    Employees { path: String, format: Option<String> },
    EmployeeTable { source: Arc<EmployeeSource>, choice: usize, headers: bool },
}

impl FileWork {
    /// The work that opens the employee file at `path`, of `format` or the one its extension says ([`org_import::open_source`]). Its answer is [`FilesRead::into_employees`].
    #[must_use]
    pub fn employees(path: &str, format: Option<&str>) -> FileWork {
        FileWork::chart_step(Half::Employees { path: path.to_owned(), format: format.map(str::to_owned) })
    }

    /// The work that reads one table of an employee file, whose cells are parsed for it ([`EmployeeSource::table`]). Its answer is [`FilesRead::into_employee_table`].
    #[must_use]
    pub fn employee_table(source: Arc<EmployeeSource>, choice: usize, headers: bool) -> FileWork {
        FileWork::chart_step(Half::EmployeeTable { source, choice, headers })
    }

    fn chart_step(half: Half) -> FileWork {
        FileWork { command: "orgchart.import", params: Value::Null, half }
    }

    /// The id of the command it reads for.
    #[must_use]
    pub fn command(&self) -> &'static str {
        self.command
    }

    /// The parameters it reads for: null for a step of the wizard.
    #[must_use]
    pub fn params(&self) -> &Value {
        &self.params
    }

    /// The files it opens, in their order. A program that starts many works does not run two of one file at once.
    #[must_use]
    pub fn files(&self) -> Vec<PathBuf> {
        let named = |p: &Value| match p.get("bytes") {
            None | Some(Value::Null) => p.get("path").and_then(Value::as_str).map(str::to_owned),
            Some(_) => None,
        };
        let own = |set: &Arc<DataSet>| set.source().map(|source| source.path.to_string());
        let paths: Vec<String> = match &self.half {
            Half::Preview | Half::Import | Half::Chart => named(&self.params).into_iter().collect(),
            Half::Refresh(_, asked) if self.params.get("bytes").is_none_or(Value::is_null) => asked.iter().filter_map(|one| own(&one.set)).collect(),
            Half::Refresh(..) | Half::EmployeeTable { .. } => Vec::new(),
            Half::Source(_, asked) => match &asked.source {
                Some(source) => named(source).into_iter().collect(),
                None => own(&asked.set).into_iter().collect(),
            },
            Half::Employees { path, .. } => vec![path.clone()],
        };
        paths.into_iter().map(|path| std::path::absolute(&path).unwrap_or_else(|_| PathBuf::from(path))).collect()
    }

    /// Reads and parses the files. A refusal is part of the answer: the command says it.
    #[must_use]
    pub fn run(self) -> FilesRead {
        let FileWork { command, params, half } = self;
        let half = match half {
            Half::Preview => ReadHalf::Preview(read_file::preview(&params)),
            Half::Import => ReadHalf::Import(read_file::import(&params)),
            Half::Refresh(files, asked) => ReadHalf::Refresh(data_refresh::beside(files, asked, params.get("bytes").and_then(Value::as_str))),
            Half::Source(files, asked) => ReadHalf::Source(asked.read(&files)),
            Half::Chart => ReadHalf::Chart(org_import::read_chart(&params)),
            Half::Employees { path, format } => ReadHalf::Employees(org_import::open_source(&path, format.as_deref())),
            Half::EmployeeTable { source, choice, headers } => ReadHalf::EmployeeTable(source.table(choice, headers)),
        };
        FilesRead::new(command, params, half)
    }
}

impl Session {
    /// The half of the command `id` that reads its files, for a program that runs it beside the session: `data.preview`, `data.import`, `data.refresh`, `data.configure_refresh` or
    /// `orgchart.import`. `None` when this call reads no file, as one of `data.configure_refresh` that changes the interval alone. What the command refuses before it reads is refused here.
    pub fn file_work(&self, id: &str, params: &Value) -> Result<Option<FileWork>> {
        let spec = find_command(id).ok_or_else(|| EngineError::UnknownCommand(shown(id)))?;
        let params = checked_params(spec, params)?.into_owned();
        (spec.enabled)(self).map_err(|reason| EngineError::Disabled { cmd: spec.id.to_owned(), reason })?;
        let half = match spec.id {
            "data.preview" => Half::Preview,
            "data.import" => Half::Import,
            "data.refresh" => Half::Refresh(self.data_files().beside(), data_refresh::sets_asked(self, &params)?),
            "data.configure_refresh" => match data_refresh::source_asked(self, &params)? {
                Some(asked) => Half::Source(self.data_files().beside(), asked),
                None => return Ok(None),
            },
            "orgchart.import" => Half::Chart,
            _ => return Err(bad(spec.id, "the command reads no data file")),
        };
        Ok(Some(FileWork { command: spec.id, params, half }))
    }

    /// Keeps what a [`FileWork`] read for the command that runs next, which then reads no file, or with `None` lets go of it. Only the call the work was made for takes it: a call with other
    /// parameters reads its files itself.
    pub fn hold_files_read(&mut self, read: Option<FilesRead>) {
        self.data_files_mut().hold(read);
    }
}
