//! Fault helper for a panic while one of the reading context's cells is held open.

use crate::fault::Holding;

use super::Cx;

impl<'a, 'c> Cx<'a, 'c> {
    /// Panics while holding one of the cells open, as a bug that did so would: the test of `fault.rs` that a caught panic frees them.
    pub(crate) fn panic_holding(&self, held: Holding) -> ! {
        match held {
            Holding::Nothing => panic!("a test panic holding nothing"),
            Holding::Skips => {
                let _held = self.skips.borrow_mut();
                panic!("a test panic holding the list of notes")
            }
            Holding::Themed => {
                let _held = self.themed.borrow_mut();
                panic!("a test panic holding the kept theme answers")
            }
            Holding::Eval => {
                let _held = self.ev.borrow_mut();
                panic!("a test panic holding the evaluator")
            }
        }
    }
}
