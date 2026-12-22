//! What the window keeps of refreshing, while a box is open and for the drawing on view.

use std::collections::BTreeMap;
use std::time::Duration;

use super::{Dialog, Failure, Run, Web};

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

    /// Whether a question or a box of an unreadable data set, which stand over the Refresh Data box, is up.
    pub(super) fn card_up(&self) -> bool {
        self.run.as_ref().is_some_and(|run| !run.asking.is_empty()) || !self.failures.is_empty()
    }
}
