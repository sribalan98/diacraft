//! Which read begins next, and what a reader that panics ends as. The reads as the window makes them are tested in `integration-tests/crates/ui-egui/it/features/data/file_reads.rs`.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::channel;

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{EngineError, FileWork};

use super::{DataReads, MOST_RUNNING, Reader, Running, Waiting, made};

/// Reads that wait, one for each of `paths` in this order, and what keeps each wanted.
fn waiting(paths: &[&str]) -> (DataReads, Vec<Arc<()>>) {
    let mut reads = DataReads::default();
    let mut wanted = Vec::new();
    for path in paths {
        let work = FileWork::employees(path, None);
        let wants = Arc::new(());
        reads.waiting.push(Waiting {
            files: vec![PathBuf::from(*path)],
            work,
            scope: ScopeHandle::default(),
            answer: channel().0,
            wanted: Arc::downgrade(&wants),
        });
        wanted.push(wants);
    }
    (reads, wanted)
}

/// Begins the next read: its file, and what lasts until it is over.
fn begin(reads: &mut DataReads) -> Option<(PathBuf, Arc<()>)> {
    let Waiting { files, .. } = reads.next()?;
    let going = Arc::new(());
    let file = files.first()?.clone();
    reads.running.push(Running { files, going: Arc::downgrade(&going) });
    Some((file, going))
}

fn file_of(begun: Option<&(PathBuf, Arc<()>)>) -> Option<&str> {
    begun.and_then(|(file, _)| file.to_str())
}

#[test]
fn a_file_is_read_by_one_read_at_a_time_and_another_file_does_not_wait_for_it() {
    let (mut reads, _wanted) = waiting(&["costs.csv", "costs.csv", "parts.csv", "costs.csv"]);
    let first = begin(&mut reads);
    assert_eq!(file_of(first.as_ref()), Some("costs.csv"));
    let other = begin(&mut reads);
    assert_eq!(file_of(other.as_ref()), Some("parts.csv"));
    assert!(begin(&mut reads).is_none(), "the file is being read");
    drop(first);
    let second = begin(&mut reads);
    assert_eq!(file_of(second.as_ref()), Some("costs.csv"));
    assert!(begin(&mut reads).is_none(), "and is read again now");
    drop((second, other));
    assert_eq!(file_of(begin(&mut reads).as_ref()), Some("costs.csv"));
    assert!(reads.waiting.is_empty());
}

/// A read of two files that waits for one of them keeps its place for both: a later read of the other file does not go before it again and again.
#[test]
fn a_read_of_several_files_is_not_passed_by_a_later_one_of_any_of_them() {
    let (mut reads, _wanted) = waiting(&["costs.csv", "both", "parts.csv"]);
    reads.waiting[1].files = vec![PathBuf::from("costs.csv"), PathBuf::from("parts.csv")];
    let first = begin(&mut reads);
    assert!(first.is_some() && begin(&mut reads).is_none());
    drop(first);
    let both = begin(&mut reads);
    assert_eq!(reads.running.last().map(|read| read.files.len()), Some(2));
    assert!(begin(&mut reads).is_none());
    drop(both);
    assert_eq!(file_of(begin(&mut reads).as_ref()), Some("parts.csv"));
}

#[test]
fn a_read_that_nobody_waits_for_never_begins() {
    let (mut reads, mut wanted) = waiting(&["costs.csv", "parts.csv"]);
    wanted.remove(0);
    assert_eq!(file_of(begin(&mut reads).as_ref()), Some("parts.csv"));
    assert!(begin(&mut reads).is_none() && reads.waiting.is_empty());
}

#[test]
fn no_more_reads_run_at_one_time_than_the_window_allows() {
    let names: Vec<String> = (0..MOST_RUNNING + 2).map(|n| format!("{n}.csv")).collect();
    let (mut reads, _wanted) = waiting(&names.iter().map(String::as_str).collect::<Vec<_>>());
    let mut running: Vec<_> = std::iter::from_fn(|| begin(&mut reads)).collect();
    assert_eq!((running.len(), reads.waiting.len()), (MOST_RUNNING, 2));
    running.pop();
    assert!(begin(&mut reads).is_some(), "one is over, and the next begins");
}

#[test]
fn a_reader_that_panics_is_a_refusal_that_names_the_command() {
    let breaks: Reader = Arc::new(|_| panic!("the reader broke"));
    let work = FileWork::employees("staff.csv", None);
    let command = work.command();
    match made(work, Some(&breaks)) {
        Err(EngineError::Internal { cmd, msg }) => assert!(cmd == command && msg.contains("the reader broke"), "{cmd}: {msg}"),
        Err(other) => panic!("{other}"),
        Ok(_) => panic!("a reader that panicked read a file"),
    }
}
