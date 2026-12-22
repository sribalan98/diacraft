//! The container's plain judge, with the manifest's entry held to the manifest's cap.

use crate::package::MANIFEST_PATH;
use diacraft_container::zip::{self as zip, Entry, Plain, Verdict};
use diacraft_container::{ContainerError, Work};

/// The container's plain judge, with the manifest's entry held to the manifest's cap.
pub(super) struct OdfJudge {
    pub(super) plain: Plain,
    pub(super) manifest_cap: u64,
}

impl zip::Judge for OdfJudge {
    type Error = ContainerError;

    fn entry(&mut self, entry: &Entry, kept: &[Entry]) -> Result<Verdict, ContainerError> {
        match self.plain.entry(entry, kept)? {
            Verdict::Keep { rename, cap, counted } if !entry.folder && entry.name == MANIFEST_PATH => {
                Ok(Verdict::Keep { rename, cap: cap.min(self.manifest_cap), counted })
            }
            verdict => Ok(verdict),
        }
    }

    fn listed(&mut self, kept: &[Entry], work: &mut Work) -> Result<(), ContainerError> {
        self.plain.listed(kept, work)
    }
}
