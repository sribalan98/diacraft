//! Seams of the check after a save that the tests reach: a tamper planted in the drawing read back.

use diacraft_doc::Document;

use super::TAMPER;

/// Runs `run` with `tamper` applied to the drawing every check in this thread reads back, so that a test can plant a loss in any class and see the save name it. It works in the calling
/// thread only.
pub fn with_tamper<R>(tamper: impl FnMut(&mut Document) + 'static, run: impl FnOnce() -> R) -> R {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            TAMPER.with(|slot| *slot.borrow_mut() = None);
        }
    }
    TAMPER.with(|slot| *slot.borrow_mut() = Some(Box::new(tamper)));
    let _reset = Reset;
    run()
}
