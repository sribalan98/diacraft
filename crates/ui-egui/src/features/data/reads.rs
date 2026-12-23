//! Data files read beside the window's thread. A file of many rows takes long to read and to parse, so a dialog, a refresh or the clock asks for the reading half of its command
//! ([`diacraft_engine::FileWork`]) here, goes on drawing, and gives what was read to the command when it has come ([`DiacraftApp::execute_read`]): only the change of the drawing is done on
//! the window's thread.
//!
//! **A read is made under the automation roots in force where it is asked for**, on whatever thread and in whatever frame it runs. **One file is read by one thread at a time**: a read of a file
//! that is being read waits for that read to end. What asked for a read keeps the [`DataRead`]; to let go of it is to cancel it: a read that has not begun is never made, and the answer of one that
//! is under way is thrown away. In a browser, which has no thread to give, the reads are made one after another on the page's own thread, each after a frame that says so.

mod data_read;

pub(crate) use data_read::DataRead;

use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Weak};

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{EngineError, FileWork, FilesRead, Result, guard};
use egui::Context;
use serde_json::Value;

use crate::app::DiacraftApp;

/// The name of the threads that read.
const THREAD: &str = "diacraft-data-read";

/// The most reads that are made at one time. The others wait.
const MOST_RUNNING: usize = 4;

/// The reads the window has asked for.
#[derive(Default)]
pub(crate) struct DataReads {
    waiting: Vec<Waiting>,
    running: Vec<Running>,
    /// The window's context, which is asked for a frame when a read is over.
    wake: Option<Context>,
    /// What makes the reads in place of [`FileWork::run`].
    pub(crate) reader: Option<Reader>,
    /// The reads are made where they are asked for, for tests that fix the order of events.
    pub(crate) inline: bool,
}

/// A read that has not begun.
struct Waiting {
    work: FileWork,
    files: Vec<PathBuf>,
    scope: ScopeHandle,
    answer: Sender<Result<FilesRead>>,
    /// Gone when nobody waits for the read any more.
    wanted: Weak<()>,
}

/// A read that is being made.
struct Running {
    files: Vec<PathBuf>,
    /// Gone when the read is over.
    going: Weak<()>,
}

/// What makes a read: [`FileWork::run`], unless a test holds it back or counts it.
pub(crate) type Reader = Arc<dyn Fn(FileWork) -> FilesRead + Send + Sync>;

impl DataReads {
    /// The first read that may begin now: one that somebody waits for and whose files nobody reads. A read of a file that an earlier one waits for waits behind it.
    fn next(&mut self) -> Option<Waiting> {
        self.waiting.retain(|read| read.wanted.strong_count() > 0);
        self.running.retain(|read| read.going.strong_count() > 0);
        if self.running.len() >= MOST_RUNNING {
            return None;
        }
        let mut taken: Vec<&PathBuf> = self.running.iter().flat_map(|read| &read.files).collect();
        let mut free = None;
        for (n, read) in self.waiting.iter().enumerate() {
            if read.files.iter().all(|file| !taken.contains(&file)) {
                free = Some(n);
                break;
            }
            taken.extend(&read.files);
        }
        free.map(|n| self.waiting.remove(n))
    }
}

impl DiacraftApp {
    /// Asks for the read of `work`, under the automation roots in force now. The answer comes in a later frame, which the read asks for.
    pub(crate) fn read_data_files(&mut self, work: FileWork) -> DataRead {
        let (answer, coming) = channel();
        let read = DataRead::new(work.command(), coming);
        if self.ui.data.reads.inline {
            let made = made(work, self.ui.data.reads.reader.as_ref());
            // The receiver is `read`.
            let _ = answer.send(made);
            return read;
        }
        self.ui.data.reads.waiting.push(Waiting { files: work.files(), work, scope: ScopeHandle::capture(), answer, wanted: read.wanted() });
        self.start_data_reads();
        read
    }

    /// Asks for the read of the files that the command `id` with `params` reads. `None` when it reads none, and an `Err` when it is refused before it reads.
    pub(crate) fn read_for_command(&mut self, id: &str, params: &Value) -> Result<Option<DataRead>> {
        Ok(self.session.file_work(id, params)?.map(|work| self.read_data_files(work)))
    }

    /// Runs the command `id` with what was read for it, and opens no file.
    pub(crate) fn execute_read(&mut self, id: &str, params: &Value, read: FilesRead) -> Result<Value> {
        self.session.hold_files_read(Some(read));
        let answer = self.execute(id, params);
        // A command that was refused before it took what was read has left it.
        self.session.hold_files_read(None);
        answer
    }

    /// Whether a file is being read for a change of the drawing on view that the person waits for: an import, a refresh or a new data source.
    pub(crate) fn reads_for_the_drawing(&self) -> bool {
        self.ui.data.selector.as_ref().is_some_and(|selector| selector.finishing())
            || self.ui.data.quick.as_ref().is_some_and(|quick| quick.can_stop())
            || self.refreshing_now()
            || self.ui.refresh.configure.reading()
            || self.importing_employees_now()
    }

    /// Starts the reads that waited for another to end. Runs before every frame.
    pub(crate) fn advance_data_reads(&mut self, ctx: &Context) {
        if self.ui.data.reads.wake.is_none() {
            self.ui.data.reads.wake = Some(ctx.clone());
        }
        self.start_data_reads();
    }

    fn start_data_reads(&mut self) {
        while let Some(waiting) = self.ui.data.reads.next() {
            self.start_data_read(waiting);
        }
    }

    fn start_data_read(&mut self, waiting: Waiting) {
        let Waiting { work, files, scope, answer, wanted } = waiting;
        let going = Arc::new(());
        let reads = &mut self.ui.data.reads;
        reads.running.push(Running { files, going: Arc::downgrade(&going) });
        let (reader, wake) = (reads.reader.clone(), reads.wake.clone());
        let (command, refused) = (work.command(), answer.clone());
        let body = move || {
            // In a browser the read may have been let go of since it was put off.
            let read = (wanted.strong_count() > 0).then(|| made(work, reader.as_ref()));
            // The read is over before its answer is seen: what the answer leads to may read the file again.
            drop(going);
            if let Some(read) = read {
                // Whoever asked may have let go of the read meanwhile: there is nobody to tell.
                let _ = answer.send(read);
            }
            if let Some(ctx) = wake {
                ctx.request_repaint();
            }
        };
        if let Err(error) = scope.run(|| self.run_in_background(THREAD, body)) {
            let msg = format!("the file could not be read in the background: {error}");
            // The same: nobody may wait for it.
            let _ = refused.send(Err(EngineError::Failed { cmd: command.to_owned(), msg }));
        }
    }
}

/// Makes the read. A reader that panics ends as a refusal.
fn made(work: FileWork, reader: Option<&Reader>) -> Result<FilesRead> {
    let command = work.command();
    guard::catch_panic(|| match reader {
        Some(reader) => reader(work),
        None => work.run(),
    })
    .map_err(|msg| EngineError::Internal { cmd: command.to_owned(), msg })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/reads/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/reads/seams.rs"]
mod seams;
