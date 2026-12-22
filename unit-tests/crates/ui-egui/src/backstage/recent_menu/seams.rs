//! What the list of recent drawings tells the tests, behind the `test-support` feature: the title-bar search's rows and what the last row action said.

use super::{Said, search_rows};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The title-bar search's recent drawings (`search_rows`): the paths of at most five recent drawings, newest first, whose names hold every word of
    /// `typed`. **The data only**: the title-bar search box is not built yet, and the task that builds it draws these rows; none when the window keeps no list.
    pub fn recent_search_rows(&self, typed: &str) -> Vec<String> {
        self.recent_store().map_or_else(Vec::new, |store| search_rows(store, typed).into_iter().map(|e| e.path.clone()).collect())
    }

    /// What the last action of a row's menu said, until the next.
    pub fn recent_said(&self) -> Option<&Said> {
        self.recent_menu.said.as_ref()
    }
}
