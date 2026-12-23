//! What the window keeps of refreshing, while a box is open and for the drawing on view.

use std::collections::BTreeMap;
use std::time::Duration;

use serde_json::Value;

use super::{Asked, Dialog, Due, Failure, Run, Web};

#[derive(Default)]
pub(crate) struct RefreshState {
    pub(super) dialog: Option<Dialog>,
    pub(super) run: Option<Run>,
    pub(super) failures: Vec<Failure>,
    /// What the Progress column says of each data set refreshed in this window.
    pub(super) progress: BTreeMap<u32, &'static str>,
    /// Autolink After Refresh.
    pub(crate) autolink: bool,
    /// When, by the window's clock, the window last asked which data sets are due.
    pub(super) asked_at: Option<Duration>,
    /// The data sets the clock found due, while they are being refreshed.
    pub(super) due: Option<Due>,
    pub(super) web: Option<Web>,
    pub(crate) configure: crate::features::data::configure_refresh::ConfigureState,
    pub(crate) conflicts: crate::features::data::refresh_conflicts::ConflictsState,
}

impl RefreshState {
    /// Whether a box or a question of refreshing is on the screen, or the browser's chooser is open.
    pub(crate) fn is_open(&self) -> bool {
        self.dialog.is_some()
            || self.run.as_ref().is_some_and(|run| !run.asking.is_empty())
            || !self.failures.is_empty()
            || self.web.is_some()
            || self.configure.is_open()
            || self.conflicts.is_open()
    }

    /// The refresh of the person's whose files are being read.
    pub(super) fn asked(&self) -> Option<&Asked> {
        let run = self.run.as_ref().and_then(|run| run.reading.as_ref());
        run.or_else(|| self.web.as_ref().and_then(|web| web.reading.as_ref()).map(|(_, asked)| asked))
    }

    /// The data sets whose files are being read, for the person and by the clock.
    pub(super) fn sets_read(&self) -> Vec<u32> {
        let by_clock = self.due.as_ref().and_then(|due| due.reading.as_ref());
        self.asked().into_iter().chain(by_clock).flat_map(|asked| sets_of(&asked.params)).collect()
    }

    /// Whether a question or a box of an unreadable data set, which stand over the Refresh Data box, is up.
    pub(super) fn card_up(&self) -> bool {
        self.run.as_ref().is_some_and(|run| !run.asking.is_empty()) || !self.failures.is_empty()
    }
}

/// The data sets that `params`, given to `data.refresh`, names.
pub(super) fn sets_of(params: &Value) -> Vec<u32> {
    params["sets"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|id| u32::try_from(id).ok()).collect()
}
