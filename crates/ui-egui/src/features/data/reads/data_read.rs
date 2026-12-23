//! A read of data files that was asked for: its answer, once it has come.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Weak};

use diacraft_engine::{EngineError, FilesRead, Result};

/// A read of data files that was asked for. Letting go of it cancels it.
pub(crate) struct DataRead {
    command: &'static str,
    coming: Receiver<Result<FilesRead>>,
    /// Alive while somebody waits for the read.
    wanted: Arc<()>,
}

impl DataRead {
    pub(super) fn new(command: &'static str, coming: Receiver<Result<FilesRead>>) -> DataRead {
        DataRead { command, coming, wanted: Arc::new(()) }
    }

    pub(super) fn wanted(&self) -> Weak<()> {
        Arc::downgrade(&self.wanted)
    }

    /// What was read, once the read is over: it is given once. An `Err` is a read that could not be made or that panicked; a file that could not be read is told by the command that takes the
    /// answer.
    pub(crate) fn take(&self) -> Option<Result<FilesRead>> {
        match self.coming.try_recv() {
            Ok(read) => Some(read),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                let msg = "the read stopped without an answer".to_owned();
                Some(Err(EngineError::Internal { cmd: self.command.to_owned(), msg }))
            }
        }
    }
}
