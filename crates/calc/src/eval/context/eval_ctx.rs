//! The state of an evaluation that outlives one call: the budget left, the memo of cells worked out, and what happened.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, SheetRef};

use crate::eval::ScratchHold;
use crate::eval::context::budget::Budget;
use crate::eval::context::eval_options::EvalOptions;
use crate::eval::context::eval_stats::EvalStats;
use crate::eval::reading::cells::{CellEval, CellKey};

/// The state of an evaluation that outlives one call: the budget left, the memo of cells worked out, and what happened.
#[derive(Debug)]
pub struct EvalCtx {
    pub opts: EvalOptions,
    pub(in crate::eval) steps_left: u64,
    pub(in crate::eval) bytes_cap: u64,
    pub(in crate::eval) bytes_held: u64,
    pub stats: EvalStats,
    pub(crate) memo: HashMap<CellKey, Arc<CellEval>>,
    /// The cells worked out under the oracle's second reading, with the file's first theme part selected (the narrowing):
    /// a memo of their own for the whole walk, swapped in for [`EvalCtx::memo`] while that reading runs, so that a chain of cells is worked out once under
    /// each reading and not once for each cell that reads it. It is held memory, accounted as the first memo is.
    pub(crate) theme_memo: HashMap<CellKey, Arc<CellEval>>,
    /// The cells worked out for a reader of cells (`Evaluator::evaluate_worked_out`), in the memo's place while it works: a reader reads an operand as it would read
    /// the cell, as saved unless the cell is worked out on its shape ([`EvalCtx::held_reads`]), so what it works out is not what a commit works out, and they do not share a memo.
    pub(crate) held_memo: HashMap<CellKey, Arc<CellEval>>,
    /// Set while a reader's working out runs (`Evaluator::evaluate_worked_out`): the cells it reads are read as the reader would read them (`Evaluator::read_as_worked`), and
    /// not all worked out.
    pub(crate) held_reads: bool,
    /// For a cell that holds another sheet's cache of a formula, whether the formula reads through other such cells a cell that calls a function that answers for the shape
    /// (`chain.rs`), found once for a cell. Held memory, accounted.
    pub(crate) answered: HashMap<CellKey, bool>,
    pub(crate) in_progress: HashSet<CellKey>,
    pub(crate) rand_state: u64,
    /// Set when a clock-reading function ran since it was last cleared: the oracle clears it before a cell and reads it after.
    pub(crate) clock_touched: bool,
    /// Set when a text measure (`TEXTWIDTH`, `TEXTHEIGHT`) was made in a stand-in face that is not the name's open metric twin, since it was last cleared:
    /// carried by a cell as `clock_touched` is, so the oracle can leave out the cell and the cells that read it (`functions/measure.rs`).
    pub(crate) stand_in_touched: bool,
    /// Times the native depth limit was met, counting the times a cell read from the memo carries with it: a cell's share of it (the rise
    /// while it was worked out) says whether anything it read was cut short, whether that was read fresh or found already worked out.
    pub(crate) depth_seen: u64,
    /// What each formula holds that an analysis wants, found once per formula: see [`crate::facts`].
    pub(crate) facts: HashMap<usize, Arc<crate::facts::Facts>>,
    /// A cell whose saved value and error are put right out while it is worked out, and no other read of it: the real-file salt (`salt.rs`).
    pub(crate) salt: Option<(CellKey, crate::salt::Salted)>,
    /// Set when `REF()` was worked out, or a reference to a cell its section can never hold found nothing, since it was last cleared: the
    /// formula being worked out can only fail there. A cell takes it for its own formula alone.
    pub(crate) must_fail_touched: bool,
    /// Set when a theme answered a shadow property on the no-shadow branch, where the effect entry holds no outer shadow, since it was last
    /// cleared. A cell takes it from the cells it reads too, as it takes the clock.
    pub(crate) no_shadow_touched: bool,
    /// Set while the oracle works a cell out a second time with the file's first theme part selected (the narrowing, a
    /// project rule): a scheme cell that gives 0 because the sheet holds none, or follows a page that holds none, reads as that part
    /// ([`crate::rules::FIRST_THEME_PART`]). See [`Evaluator::under_first_theme_part`](crate::eval::Evaluator::under_first_theme_part).
    pub(crate) first_theme_part: bool,
    /// The writes the `SETF` calls ask for, in the order the cells that hold them were worked out as themselves (`setf.rs`): held until the commit that worked the cells
    /// out makes them. **Only a cell worked out as itself puts its calls here** ([`crate::eval::calls::setf::ask`]); a cell read as an operand keeps them with its own result and asks
    /// for none.
    pub(crate) setf: Vec<crate::eval::calls::setf::SetfEffect>,
    /// The `SETF` calls past [`MAX_SETF_QUEUED`](crate::rules::MAX_SETF_QUEUED) that were dropped.
    pub(crate) setf_dropped: u64,
    /// The calls of the cell being worked out now, in the order they were reached (`setf.rs`): [`Evaluator::compute_cell`](crate::eval::Evaluator::compute_cell) opens a list for each cell it runs and
    /// hands it on with the cell's result ([`CellEval::setf`](crate::eval::reading::cells::CellEval)), so a call belongs to the cell that holds it, and to the cell whose
    /// `EVALCELL` or string formula reached it.
    pub(crate) calls: crate::eval::calls::setf::OpenCalls,
    /// The cells whose calls were asked for already, so that a cell worked out as itself twice in one pass asks once.
    pub(crate) setf_asked: HashSet<CellKey>,
    /// Declared last so dropping a reader releases its shared charge after dropping its memo and other cached data.
    pub(in crate::eval) shared: Option<ScratchHold>,
}

/// The counters of an evaluation, kept to be put back: the salt's work changes none of what a report says of the walk before it.
pub(crate) struct Counters {
    steps_left: u64,
    bytes_held: u64,
    shared_bytes: u64,
    stats: EvalStats,
}

impl EvalCtx {
    pub fn new(opts: EvalOptions, budget: Budget) -> EvalCtx {
        let rand_state = opts.rand_seed | 1;
        EvalCtx {
            opts,
            steps_left: budget.steps,
            bytes_cap: budget.bytes,
            bytes_held: 0,
            shared: crate::eval::SCRATCH
                .with_borrow(|slot| slot.as_ref().map(|allowance| ScratchHold { allowance: Arc::clone(allowance), bytes: 0 })),
            stats: EvalStats::default(),
            memo: HashMap::new(),
            theme_memo: HashMap::new(),
            held_memo: HashMap::new(),
            held_reads: false,
            answered: HashMap::new(),
            in_progress: HashSet::new(),
            rand_state,
            clock_touched: false,
            stand_in_touched: false,
            depth_seen: 0,
            facts: HashMap::new(),
            salt: None,
            must_fail_touched: false,
            no_shadow_touched: false,
            first_theme_part: false,
            setf: Vec::new(),
            setf_dropped: 0,
            calls: crate::eval::calls::setf::OpenCalls::default(),
            setf_asked: HashSet::new(),
        }
    }

    /// The counters now, to be put back by [`EvalCtx::restore_counters`].
    pub(crate) fn counters(&self) -> Counters {
        Counters {
            steps_left: self.steps_left,
            bytes_held: self.bytes_held,
            shared_bytes: self.shared.as_ref().map_or(0, |s| s.bytes),
            stats: self.stats,
        }
    }

    /// Puts the counters back as they were (the budget spent, the memory held, the statistics), so that work done in between is not in any
    /// figure of the report and cannot end the run as `budget_exhausted`.
    pub(crate) fn restore_counters(&mut self, c: Counters) {
        if let Some(shared) = &mut self.shared {
            if c.shared_bytes > shared.bytes && !shared.take(c.shared_bytes - shared.bytes) {
                self.stats.memory_exhausted = true;
                self.stats.budget_exhausted = true;
                self.steps_left = 0;
                return;
            }
            shared.release(shared.bytes.saturating_sub(c.shared_bytes));
        }
        self.steps_left = c.steps_left;
        self.bytes_held = c.bytes_held;
        self.stats = c.stats;
    }

    /// Whether `at` is the cell the salt is put right out in.
    pub(crate) fn salts(&self, sheet: &SheetRef, addr: &CellAddr) -> bool {
        self.salt.as_ref().is_some_and(|(key, _)| key.0 == *sheet && key.1 == *addr)
    }

    /// Forgets every cell worked out. A caller that changed the document calls it, since the memo belongs to the document it was made on.
    pub fn invalidate(&mut self) {
        self.memo.clear();
        self.theme_memo.clear();
        self.held_memo.clear();
        self.answered.clear();
        self.in_progress.clear();
        self.facts.clear();
        self.release_bytes(self.bytes_held);
    }

    /// Steps left of the budget.
    pub fn steps_left(&self) -> u64 {
        self.steps_left
    }

    /// Adds `steps` to the budget (the most there is a number for).
    pub fn grant_steps(&mut self, steps: u64) {
        self.steps_left = self.steps_left.saturating_add(steps);
    }

    pub(crate) fn take_step(&mut self) -> bool {
        self.take_steps(1)
    }

    /// Takes `n` steps in one go, charged before the work they pay for: false, and the run is over, when fewer are left.
    pub(crate) fn take_steps(&mut self, n: u64) -> bool {
        if self.stats.budget_exhausted || n > self.steps_left {
            self.steps_left = 0;
            self.stats.budget_exhausted = true;
            return false;
        }
        self.steps_left -= n;
        self.stats.steps += n;
        true
    }

    /// Holds `n` bytes more, as accounted: false, and the run is over (`memory_exhausted`), when that passes the budget's memory.
    pub(crate) fn hold_bytes(&mut self, n: u64) -> bool {
        self.charge_bytes(n, true)
    }

    /// The current evaluator also accounts for work in the previous document. The other evaluator owns the shared charge for those bytes.
    pub(crate) fn account_peer_bytes(&mut self, n: u64) -> bool {
        self.charge_bytes(n, false)
    }

    fn charge_bytes(&mut self, n: u64, take_shared: bool) -> bool {
        if self.stats.budget_exhausted {
            return false;
        }
        let held = self.bytes_held.saturating_add(n);
        if held > self.bytes_cap || (take_shared && self.shared.as_mut().is_some_and(|s| !s.take(n))) {
            self.stats.memory_exhausted = true;
            self.stats.budget_exhausted = true;
            self.steps_left = 0;
            return false;
        }
        self.bytes_held = held;
        self.stats.bytes_peak = self.stats.bytes_peak.max(held);
        true
    }

    /// Lets `n` bytes go.
    pub(crate) fn release_bytes(&mut self, n: u64) {
        self.bytes_held = self.bytes_held.saturating_sub(n);
        if let Some(shared) = &mut self.shared {
            shared.release(n);
        }
    }

    /// The memory held now, as accounted.
    pub fn bytes_held(&self) -> u64 {
        self.bytes_held
    }
    /// The next number of `RAND`: xorshift64*, in `[0, 1)`.
    #[expect(clippy::cast_precision_loss, reason = "the 53 random bits are exact in f64")]
    pub(crate) fn next_random(&mut self) -> f64 {
        let mut x = self.rand_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rand_state = x;
        let r = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        // 53 random bits make a double in [0, 1).
        (r >> 11) as f64 / (1u64 << 53) as f64
    }
}

impl Default for EvalCtx {
    fn default() -> Self {
        EvalCtx::new(EvalOptions::default(), Budget::default())
    }
}
