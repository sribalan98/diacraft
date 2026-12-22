//! The work a layout has charged, and the most it may.

use super::Error;

/// The most steps of work one layout makes, counted by [`crate::Work`] before each pass (a step is one shape or one connector visited once).
pub const MAX_WORK: u64 = 200_000_000;

/// The work a layout has charged, and the most it may. A pass charges before it runs, so a layout that would pass the limit stops as a refusal, and no pass starts
/// that it could not finish.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    used: u64,
}

impl Work {
    pub fn new() -> Work {
        Work { used: 0 }
    }

    /// Steps charged so far.
    pub fn used(&self) -> u64 {
        self.used
    }

    /// Charges `steps` more.
    pub fn charge(&mut self, steps: u64) -> Result<(), Error> {
        match charged(self.used, steps) {
            Some(total) => {
                self.used = total;
                Ok(())
            }
            None => Err(Error::TooLarge(format!("the layout would take more than {MAX_WORK} steps of work: lay out part of the diagram"))),
        }
    }
}

/// The steps charged once `steps` more are charged on `used`, or `None` past [`MAX_WORK`]: [`Work::charge`]'s arithmetic.
pub(crate) fn charged(used: u64, steps: u64) -> Option<u64> {
    used.checked_add(steps).filter(|total| *total <= MAX_WORK)
}
