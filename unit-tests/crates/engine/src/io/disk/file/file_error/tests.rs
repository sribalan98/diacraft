use super::*;

use super::super::fixtures::read_opened;

use std::time::Duration;

#[cfg(unix)]
use diacraft_testkit_base::tool;

use super::super::tests::scratch;

/// The part of `read_file` that answers for a path swapped for a pipe between the look at it and the open: a pipe opened without waiting is
/// looked at again and refused, and the reader does not block on a writer that never comes.
#[cfg(unix)]
#[test]
fn a_pipe_that_stands_where_the_file_was_is_refused_after_the_open_and_does_not_block() {
    let fifo = scratch("swapped");
    let _ = std::fs::remove_file(&fifo);
    if !tool::is_here("mkfifo") {
        return;
    }
    assert!(std::process::Command::new("mkfifo").arg(&fifo).status().is_ok_and(|s| s.success()), "mkfifo makes the pipe");
    let (tx, rx) = std::sync::mpsc::channel();
    let path = fifo.clone();
    std::thread::spawn(move || {
        let _ = tx.send(read_opened(&path, 100));
    });
    let answer = rx.recv_timeout(Duration::from_secs(10)).expect("the open of a pipe blocked: it is not opened without waiting");
    assert_eq!(answer, Err(FileError::NotAFile));
    let _ = std::fs::remove_file(&fifo);
}

#[test]
fn what_is_opened_is_what_is_judged_and_a_regular_file_reads_whatever_the_flag() {
    let file = scratch("regular.bin");
    std::fs::write(&file, [5u8; 20]).unwrap();
    assert_eq!(read_opened(&file, 20).unwrap(), [5u8; 20]);
    assert_eq!(read_opened(&file, 19), Err(FileError::TooLarge { limit: 19 }));
    assert_eq!(read_opened(&scratch("nothing-here"), 20), Err(FileError::NotFound));
    let _ = std::fs::remove_file(&file);
}
