//! What the Save as Web Page card shows the tests, behind the `test-support` feature.

use super::WebPageOptions;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// What the card keeps for the session: the choices the next card starts with.
    pub fn web_page_options(&self) -> WebPageOptions {
        self.exporting.web.kept.clone()
    }

    /// Whether a browser is being started for a file just written.
    pub fn opening_web_page(&self) -> bool {
        self.exporting.web.opening.is_some()
    }
}
