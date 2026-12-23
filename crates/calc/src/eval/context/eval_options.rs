//! Options of an evaluation.

/// How an operand that is another cell is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandMode {
    /// As the file saved it. Each cell is then tested on its own, and nothing recurses across cells.
    Cached,
    /// By working the cell out, memoised: what a recalculation after an edit needs.
    Live,
}

/// The clock and zone the clock-reading functions use: inputs, so a test fixes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    /// The wall clock now, in the zone of the machine: no zone is attached. `None` where there is no clock (the browser build
    /// reads none here), and `NOW` is then unsupported.
    pub now: Option<jiff::civil::DateTime>,
    /// The machine's offset from UTC, in seconds, which the document dates are shifted by.
    pub utc_offset_seconds: i32,
}

/// What the machine says of the file: not in the file, so an input.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileInfo {
    /// The name of the file opened, or `None` for a file never saved.
    pub name: Option<String>,
    /// The folder it was opened from, or `None` where there is none (the web build).
    pub directory: Option<String>,
}

/// What a `SETF` does when its cell is worked out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SetfMode {
    /// **The documented behaviour, and the default** (documented behaviour wins): the call is 0, and the formula it
    /// writes is queued with its target. The evaluator holds the document and changes none, so **the commit that worked the cell out makes the writes**, in the
    /// order the calls were reached, and works out again the cells that read what they wrote (`commit.rs`), within the loop and work budgets
    /// ([`MAX_SETF_WRITES`](crate::rules::MAX_SETF_WRITES), [`MAX_SETF_ROUNDS`](crate::rules::MAX_SETF_ROUNDS) and the commit's own [`Budget`](crate::Budget)).
    #[default]
    Perform,
    /// **Working formulas out never writes.** The call is 0 whatever its target says, and nothing is queued: the oracle and the work before an edit take it.
    Inert,
}

/// Options of an evaluation.
#[derive(Clone, Debug)]
pub struct EvalOptions {
    pub operands: OperandMode,
    pub clock: Clock,
    pub file: FileInfo,
    /// The seed of `RAND` (the generator is ours).
    pub rand_seed: u64,
    /// The faces `TEXTWIDTH` and `TEXTHEIGHT` measure with: the machine's, given by the caller. `None` measures with the bundled faces, which are
    /// the same on every machine (`functions/measure.rs`).
    pub fonts: Option<crate::functions::measure::Fonts>,
    /// What a `SETF` does: [`SetfMode::Perform`] by default. The comparison with a file's saved values ([`recalc_all`](crate::recalc_all) and its kin) and
    /// the work of the document before an edit take [`SetfMode::Inert`] whatever this says: they write nothing.
    pub setf: SetfMode,
    /// A validation evaluation: the filter or the test of a rule is worked out, and the validation functions (`functions/validation.rs`) work. Off by default, and in every other
    /// evaluation those functions are unknown ones.
    pub validation: bool,
}

impl Default for EvalOptions {
    fn default() -> Self {
        EvalOptions {
            operands: OperandMode::Live,
            clock: Clock::default(),
            file: FileInfo::default(),
            rand_seed: 0x9E37_79B9_7F4A_7C15,
            fonts: None,
            setf: SetfMode::Perform,
            validation: false,
        }
    }
}
