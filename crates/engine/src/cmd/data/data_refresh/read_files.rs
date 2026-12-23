//! The half of `data.refresh` that reads the files. It needs of the session only the data sets and the files it may read, so a window does it beside its thread
//! ([`FileWork`](crate::FileWork)).

use std::path::Path;
use std::sync::Arc;

use diacraft_data::Encoding;
use diacraft_doc::data_sets::{DataSet, DataSets, Source};

use crate::cmd::data_link::notes;
use crate::data_import::{self, Input, KeyChoice, Problem, Request, Reread};
use crate::data_refresh::{self, FileMemory, Matched, Yes};
use crate::error::shown;

/// What one data set got from its file.
pub(super) enum Outcome {
    /// The rows to put in it, and what to tell.
    Read(Matched, Vec<String>),
    NeedsTrust(String),
    NeedsFile(String),
    Skipped(String),
    Failed(String),
}

/// A data set a refresh is asked for, and whether the call gives a yes to its file.
pub(in crate::cmd) struct SetAsked {
    pub(in crate::cmd) set: Arc<DataSet>,
    pub(super) trusted_now: bool,
}

/// What was read for one data set, and the data set as it was then: the rows of the file are matched to its rows.
pub(super) struct SetRead {
    pub(super) set: Arc<DataSet>,
    pub(super) outcome: Outcome,
}

/// What a refresh read beside the session: each data set, and the files it was given a yes for, with whose yes it is.
pub(crate) struct RefreshRead {
    pub(super) sets: Vec<SetRead>,
    pub(super) given: Vec<(Box<str>, Yes)>,
}

/// Reads the files of `asked`, one after another, by what `files` says of them. `bytes` is the file of the one data set asked for.
pub(super) fn read_sets(files: &mut FileMemory, asked: Vec<SetAsked>, bytes: Option<&str>) -> Vec<SetRead> {
    let read = |SetAsked { set, trusted_now }| {
        let outcome = read_set(files, &set, bytes, trusted_now);
        SetRead { set, outcome }
    };
    asked.into_iter().map(read).collect()
}

/// [`read_sets`] beside the session, with the files it may read as they were when the refresh was asked for.
pub(in crate::cmd) fn beside(mut files: FileMemory, asked: Vec<SetAsked>, bytes: Option<&str>) -> RefreshRead {
    let sets = read_sets(&mut files, asked, bytes);
    RefreshRead { sets, given: files.into_given() }
}

/// What was read, for the data sets as they are now: one that was removed meanwhile, or that reads another file or matches its rows another way, takes no rows.
pub(super) fn as_they_are_now(read: Vec<SetRead>, now: &DataSets) -> Vec<SetRead> {
    read.into_iter()
        .map(|SetRead { set, outcome }| match now.get(set.id()) {
            Some(current) if reads_the_same(&set, current) => SetRead { set: Arc::clone(current), outcome },
            Some(current) => {
                let words = "the data set changed while its file was read: refresh it again".to_owned();
                SetRead { set: Arc::clone(current), outcome: Outcome::Skipped(words) }
            }
            None => SetRead { set, outcome: Outcome::Skipped("the data set was removed while its file was read".to_owned()) },
        })
        .collect()
}

/// Whether what a file gave the data set `then` is what it gives `now`: the same file, read into the same columns, and matched to the same rows by the same key.
pub(super) fn reads_the_same(then: &Arc<DataSet>, now: &Arc<DataSet>) -> bool {
    Arc::ptr_eq(then, now)
        || (then.source() == now.source()
            && then.key() == now.key()
            && then.next_row_id() == now.next_row_id()
            && then.settings().refreshes() == now.settings().refreshes()
            && then.columns().iter().map(|c| (&c.identity, c.kind)).eq(now.columns().iter().map(|c| (&c.identity, c.kind)))
            && then.rows() == now.rows())
}

/// Whether a path can be read again: a web program holds no path, only a file's name, and a drawing from another computer may hold one that is no path here.
pub(super) fn can_read(path: &str) -> bool {
    !crate::memfs::active() && Path::new(path).is_absolute()
}

/// How the file of `source` is read again.
pub(super) fn request_of<'a>(source: &'a Source, bytes: Option<&'a str>) -> Request<'a> {
    Request {
        kind: source.kind,
        input: match bytes {
            Some(base64) => Input::Bytes { base64, name: Some(&source.path) },
            None => Input::Path(&source.path),
        },
        selection: source.selection.as_deref(),
        named_range: source.named_range && source.selection.is_some(),
        headers: source.headers,
        delimiter: source.delimiter,
        encoding: source.encoding.as_deref().and_then(Encoding::from_name),
        columns: None,
        rows: None,
        key: KeyChoice::RowOrder,
    }
}

/// The words of a problem with a file, with the file's name where the reader's words do not say it.
fn words(problem: Problem, file: Option<&data_import::File>) -> String {
    match (problem, file) {
        (Problem::Reader(words), Some(file)) => format!("{}: {words}", file.shown),
        (Problem::Asked(words) | Problem::Unreadable(words) | Problem::Reader(words), _) => words,
    }
}

/// The file of `request` read again for the columns of `set`.
pub(super) fn read_again(request: &Request<'_>, set: &DataSet) -> Result<Reread, String> {
    let file = data_import::load(request).map_err(|e| words(e, None))?;
    data_import::reread(request, &file, set.columns()).map_err(|e| words(e, Some(&file)))
}

/// The notes of a refresh that read `read` for `set`: the columns the file has no more, and the formula cells that had no saved result.
fn read_notes(set: &DataSet, read: &Reread) -> Vec<String> {
    let mut said: Vec<String> = read
        .gone
        .iter()
        .filter_map(|identity| set.column(identity))
        .map(|column| format!("the column \"{}\" is not in the file any more, and reads blank", shown(&column.display_name)))
        .collect();
    said.extend(notes(read.blank_formulas));
    said
}

/// The rows the file holds now for `set`, matched to its rows, without the rows the person left out at import.
fn matched_rows(set: &DataSet, source: &Source, read: Reread) -> Outcome {
    if let Some(column) = data_refresh::missing_key_column(set, &read.gone) {
        return Outcome::Failed(format!(
            "the key column \"{}\" is not in the file any more: choose another key in Configure Refresh, or another file with Change Data Source",
            shown(column)
        ));
    }
    let said = read_notes(set, &read);
    let out = data_refresh::left_out(set, &source.rows_left_out, &read.rows);
    let rows: Vec<_> = read.rows.into_iter().zip(out).filter(|(_, out)| !out).map(|(row, _)| row).collect();
    match data_refresh::match_rows(set, rows) {
        Ok(matched) => Outcome::Read(matched, said),
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

/// Reads the file of data set `set`, when it may be read.
fn read_set(files: &mut FileMemory, set: &DataSet, bytes: Option<&str>, trusted_now: bool) -> Outcome {
    if let Some(why) = set.read_only() {
        return Outcome::Skipped(why.tip().to_owned());
    }
    if !set.settings().refreshes() {
        return Outcome::Skipped("the data set takes no part in a refresh".to_owned());
    }
    let Some(source) = set.source() else { return Outcome::Skipped("the data set does not say where its rows came from".to_owned()) };
    let read = || read_again(&request_of(source, bytes), set);
    // With the bytes in the call, nothing is read from the disk.
    let read = if bytes.is_some() {
        read()
    } else if !can_read(&source.path) {
        return Outcome::NeedsFile("DiaCraft holds only this file's name: choose the file again".to_owned());
    } else if let Some(read) = files.read(&source.path, trusted_now, read) {
        read
    } else {
        return Outcome::NeedsTrust(source.path.to_string());
    };
    match read {
        Ok(read) => matched_rows(set, source, read),
        Err(said) => Outcome::Failed(said),
    }
}
