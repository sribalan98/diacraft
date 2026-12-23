//! The work a frame has done, in the units of `Limits::max_work`, each piece charged before it was done, and whether the budget has said no: **once it
//! has, it says no to every charge after**, so the frame is cut at one point and no smaller piece of work slips in after it.

/// The work a frame has done, in the units of `Limits::max_work`, each piece charged before it was done, and whether the budget has said no: **once it
/// has, it says no to every charge after**, so the frame is cut at one point and no smaller piece of work slips in after it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WorkMeter {
    done: u64,
    out: bool,
}

impl WorkMeter {
    /// The units charged and added so far.
    pub(crate) fn done(self) -> u64 {
        self.done
    }

    /// Charges `units` within a budget of `max` before the work is done: true when they fit what is left, and they are added. False when they do not, or the
    /// budget said no before: nothing is charged, and the meter says no from then on.
    pub(crate) fn charge(&mut self, units: u64, max: u64) -> bool {
        if self.out {
            return false;
        }
        match self.done.checked_add(units) {
            Some(done) if done <= max => {
                self.done = done;
                true
            }
            _ => {
                self.out = true;
                false
            }
        }
    }

    /// The budget has said no for a reason of its own (a decode its room cut short): every charge after says no.
    pub(crate) fn cut(&mut self) {
        self.out = true;
    }

    /// What is left of a budget of `max`.
    pub(crate) fn left(self, max: u64) -> u64 {
        max.saturating_sub(self.done)
    }

    /// Adds `units` of work that was done within what [`WorkMeter::left`] said was left: it never passes the budget, nor goes down.
    pub(crate) fn add(&mut self, units: u64, max: u64) {
        self.done = self.done.saturating_add(units).min(max.max(self.done));
    }
}
