//! The real-file salt: the comparer is shown to compare on the cells of the file it scores, and not only on the synthetic control.
//!
//! **Why.** A calculator that hands back the saved values (an echo) agrees with every cell of a real file, and the control the harness scores first is one small
//! synthetic document. So every file is salted too: for a seeded sample of the real cells that **agreed**, the saved value (or, for a cell compared by its error
//! alone, the saved error) is put right out, a wrong value of its own kind that cannot agree with what the calculator gave. The cell is worked out again by the
//! same calculator and compared by the same comparer: one that is **caught** shows the comparer compares it, and one that still agrees fails the run.
//!
//! The sample is [`SaltPolicy`]'s. Two allowances let a wrong value pass by design and are counted apart ([`RealSalt::by_allowance`]): `ATAN2`'s zero-length rule
//! and the curve of an elliptical arc's `C` and `D` (`compare.rs`). The cells are worked out again after the walk, on the budget it left and with the counters put
//! back, so the salt changes no score and ends no run as `budget_exhausted`; a cell too large to copy is not salted and is counted ([`RealSalt::too_large`]).

mod salt_class;
mod salt_policy;
mod salt_run;

pub use salt_class::SaltClass;
pub use salt_policy::SaltPolicy;
pub(crate) use salt_run::{SaltRun, Salted};

use std::collections::BTreeMap;

use diacraft_doc::CellAddr;

use crate::recalc::SheetPlace;

/// The most misses a report keeps, by place and kind, to say where the comparer failed.
pub const MAX_MISSES_KEPT: usize = 20;

/// How the salted cells came out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaltTally {
    pub salted: u64,
    pub caught: u64,
}

/// A salted cell that still agreed: where it is, by numbers and fixed words, and what it was compared by.
#[derive(Clone, Debug, PartialEq)]
pub struct SaltMiss {
    pub place: SheetPlace,
    pub address: CellAddr,
    pub functions: Vec<String>,
    pub class: SaltClass,
}

/// What salting the real cells of a file found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RealSalt {
    /// Cells salted and worked out again: `salted` is `caught + by_allowance + missed`.
    pub salted: u64,
    /// Salted cells that differed from the calculator's result, as they must.
    pub caught: u64,
    /// Salted cells that agreed only through an allowance a wrong value can pass by design: `ATAN2`'s zero-length rule,
    /// which agrees with any saved value, and the curve of an elliptical arc's pair (`_ELLIPSE_THETA`, `_ELLIPSE_ECC`), which agrees with the angle
    /// of a circle.
    pub by_allowance: u64,
    /// Salted cells that agreed with no allowance to say why: the comparer or the calculator reads the saved value in place of the result.
    pub missed: u64,
    /// Cells chosen and not worked out again, because the budget the walk left was spent.
    pub not_checked: u64,
    /// Agreed cells that were not salted because their value is too large to copy.
    pub too_large: u64,
    /// Salted and caught, by kind of value (every kind with a cell).
    pub by_class: BTreeMap<SaltClass, SaltTally>,
    /// The first misses, at most [`MAX_MISSES_KEPT`].
    pub misses: Vec<SaltMiss>,
}

impl RealSalt {
    /// Whether no salted cell agreed.
    pub fn passed(&self) -> bool {
        self.missed == 0
    }

    pub(crate) fn tally(&mut self, class: SaltClass, caught: bool) {
        let t = self.by_class.entry(class).or_default();
        t.salted += 1;
        t.caught += u64::from(caught);
    }

    /// Adds another file's salt to this one (a source's files).
    pub(crate) fn merge(&mut self, other: RealSalt) {
        self.salted += other.salted;
        self.caught += other.caught;
        self.by_allowance += other.by_allowance;
        self.missed += other.missed;
        self.not_checked += other.not_checked;
        self.too_large += other.too_large;
        for (class, t) in other.by_class {
            let e = self.by_class.entry(class).or_default();
            e.salted += t.salted;
            e.caught += t.caught;
        }
        for miss in other.misses {
            if self.misses.len() < MAX_MISSES_KEPT {
                self.misses.push(miss);
            }
        }
    }
}
