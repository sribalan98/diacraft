//! The pieces of [`Archive::inflate_each`](super::Archive::inflate_each): the one-at-a-time read, the runs of entries and a worker's run.

use crate::ContainerError;
use crate::work::Work;
use crate::zip::dir::corrupt;

use super::{Archive, Bounds, Entry, InflateJob, Piece, Probed, RUN_BYTES, Stop, inflate_core, run_of};

impl<'a> Archive<'a> {
    /// [`Archive::inflate_each`](super::Archive::inflate_each) one entry at a time, into the results already reserved for it.
    pub(super) fn inflate_each_serial(
        &mut self,
        indices: &[usize],
        tolerate: &(dyn Fn(&ContainerError) -> bool + Sync),
        work: &mut Work,
        mut out: Vec<Result<Vec<u8>, ContainerError>>,
    ) -> Vec<Result<Vec<u8>, ContainerError>> {
        for &index in indices {
            match self.inflate(index, work) {
                Ok(data) => out.push(Ok(data)),
                Err(e) => {
                    let ends = !tolerate(&e);
                    out.push(Err(e));
                    if ends {
                        break;
                    }
                }
            }
        }
        out
    }
}

/// Entries are given to the workers in runs of about a megabyte, in order, each run with one buffer: a package of thousands of small entries is a few tasks and not thousands.
pub(super) fn runs_of(jobs: &[InflateJob]) -> Vec<(&[InflateJob], usize)> {
    let mut runs: Vec<(&[InflateJob], usize)> = Vec::new();
    let (mut from, mut size) = (0usize, 0u64);
    for (at, job) in jobs.iter().enumerate() {
        size = size.saturating_add(job.size);
        if size >= RUN_BYTES {
            runs.push(run_of(jobs.get(from..=at).unwrap_or(&[])));
            (from, size) = (at + 1, 0);
        }
    }
    if from < jobs.len() {
        runs.push(run_of(jobs.get(from..).unwrap_or(&[])));
    }
    runs
}

/// A worker's run: each entry inflated through one buffer of its own, stopping at the first error the caller does not tolerate.
pub(super) fn inflate_run(
    run: &[InflateJob],
    entries: &[Entry],
    bytes: &[u8],
    max_ratio: u64,
    max_package: u64,
    tolerate: &(dyn Fn(&ContainerError) -> bool + Sync),
) -> Piece {
    let mut scratch: Vec<u8> = Vec::new();
    let mut piece: Piece = Vec::with_capacity(run.len());
    for job in run {
        let mut mine = Work::default();
        let read = match entries.get(job.index) {
            Some(entry) if entry.folder => Probed::Read(Ok(Vec::new()), mine),
            Some(entry) => {
                let bounds = Bounds { max_ratio, max_package, left: job.left };
                match inflate_core(bytes, entry, bounds, true, &mut scratch, &mut mine) {
                    Ok(data) => Probed::Read(Ok(data), mine),
                    Err(Stop::Error(e)) => Probed::Read(Err(e), mine),
                    Err(Stop::Overrun) => Probed::Overrun,
                }
            }
            None => Probed::Read(Err(corrupt(format!("the archive keeps no entry {}", job.index))), mine),
        };
        // The entries after one that is refused are not read: the one-at-a-time read ends there. (An entry that holds more than its row says is read again in its turn, and
        // the caller may go on past its error: the run goes on.)
        let stop = matches!(&read, Probed::Read(Err(e), _) if !tolerate(e));
        piece.push(read);
        if stop {
            break;
        }
    }
    piece
}
