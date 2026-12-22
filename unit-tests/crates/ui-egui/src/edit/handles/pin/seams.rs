//! Where the pin of the selection shows, as the tests read it, behind the `test-support` feature.

use crate::app::DiacraftApp;
use crate::edit::geom::P;

impl DiacraftApp {
    /// Where the pin is on the page, in paper inches, when the window shows it; `None` when it does not.
    pub fn pin_shown(&self) -> Option<P> {
        let cx = self.cx_of(self.ui.page?)?;
        if !self.pin_live(&cx) {
            return None;
        }
        self.pin_spot(&cx).map(|spot| spot.at)
    }
}
