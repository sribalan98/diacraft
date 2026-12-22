//! The budget's door to the work ahead: it ends the work before the bytes set aside go back, and, for a test, holds the memory in flight to what is set aside.

use std::sync::Arc;

use diacraft_sheetxml::LookaheadHook;

use super::Ahead;

/// The budget's door to the work ahead: it ends the work before the bytes set aside go back, and, for a test, holds the memory in flight to what is set aside.
pub(crate) struct Hook(pub Arc<Ahead>);

impl LookaheadHook for Hook {
    fn drain(&self) {
        self.0.drain();
    }

    fn changed(&self, set_aside: u64) {
        crate::test_support::work::lookahead_changed(&self.0, set_aside);
    }
}
