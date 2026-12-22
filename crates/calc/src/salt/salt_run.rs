//! The choice of cells during a walk.

use diacraft_doc::{CellAddr, SheetRef};
use diacraft_units::{Quantity, Unit};

use crate::eval::reading::cells::{CellEval, CellKey};
use crate::eval::values::value::{CellError, Rgb, Value};

use super::{SaltClass, SaltPolicy};

/// The most values the plan of a report holds: at one in a thousand that is a file of 20 million agreeing cells, ten times the most the reader keeps.
pub(crate) const MAX_PLANNED: usize = 20_000;

/// The longest text or list a salted value is made from. A value past it is not salted.
const MAX_SALTED_ITEMS: usize = 4096;

/// The choice of cells during a walk.
#[derive(Debug)]
pub(crate) struct SaltRun {
    policy: SaltPolicy,
    /// Candidates met so far: agreed cells that a wrong value can be made for.
    candidates: u64,
    first_met: [bool; 9],
    pub plan: Vec<Planned>,
    /// Candidates that no wrong value could be made for (too large).
    pub too_large: u64,
}

/// What was put right out in a cell: the saved value and the saved error it is compared with in place of the file's.
#[derive(Clone, Debug)]
pub(crate) struct Salted {
    pub saved: Option<Value>,
    pub saved_error: Option<CellError>,
    pub class: SaltClass,
}

/// A cell chosen to be salted, and what it is salted with.
#[derive(Clone, Debug)]
pub(crate) struct Planned {
    pub key: CellKey,
    pub salted: Salted,
    /// The cell's own tolerance and colour step, so that it is compared as it was.
    pub tolerance: f64,
    pub colour_step: i32,
}

impl SaltRun {
    pub fn new(policy: SaltPolicy) -> SaltRun {
        SaltRun { policy, candidates: 0, first_met: [false; 9], plan: Vec::new(), too_large: 0 }
    }

    /// Offers an agreed cell: it joins the plan when it is the first of its kind or the sample picks it.
    pub fn offer(&mut self, sheet: &SheetRef, addr: &CellAddr, outcome: &CellEval, tolerance: f64, colour_step: i32) {
        let Some(class) = class_of(outcome) else { return };
        let index = self.candidates;
        self.candidates += 1;
        let slot = class.slot();
        let first = !self.first_met.get(slot).copied().unwrap_or(true);
        if !(first || self.policy.picks(index)) || self.plan.len() >= MAX_PLANNED {
            return;
        }
        match wrong_saved(outcome) {
            Some(salted) => {
                if let Some(met) = self.first_met.get_mut(slot) {
                    *met = true;
                }
                self.plan.push(Planned { key: (sheet.clone(), addr.clone()), salted, tolerance, colour_step });
            }
            None => self.too_large += 1,
        }
    }
}

/// A number the comparer cannot take for the one it was: further from it than any tolerance of the comparer, which is relative to its size
/// above 1, so a distance of its size or of 1. A number that is not finite becomes 0, which agrees with no non-finite
/// number. Where the other side is a colour, the number is an index and a fraction is no index: it moves by a half.
fn away(x: f64, computed: &Value) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    if matches!(computed, Value::Color(_)) {
        return x + 0.5;
    }
    x + x.abs().max(1.0)
}

/// An error that is not `e`.
fn other_error(e: CellError) -> CellError {
    let all = CellError::ALL;
    let at = all.iter().position(|x| *x == e).unwrap_or(0);
    all.get((at + 1) % all.len()).copied().unwrap_or(CellError::Na)
}

fn moved(q: &Quantity, computed: &Value) -> Quantity {
    let mut m = *q;
    m.stored = away(q.stored, computed);
    m
}

/// What an agreed cell was compared by, or `None` when it is no candidate (it was compared by neither a typed value nor its error).
fn class_of(outcome: &CellEval) -> Option<SaltClass> {
    match (&outcome.raw, &outcome.saved) {
        (Value::Error(_), _) => (outcome.error.is_some() && outcome.saved_error.is_some()).then_some(SaltClass::Error),
        (Value::Unsupported(_), _) | (_, None | Some(Value::Unsupported(_))) => None,
        (_, Some(Value::Number(q))) if q.unit == Unit::Date => Some(SaltClass::Date),
        (_, Some(Value::Number(_))) => Some(SaltClass::Number),
        (_, Some(Value::Bool(_))) => Some(SaltClass::Bool),
        (_, Some(Value::Text(_))) => Some(SaltClass::Text),
        (_, Some(Value::Color(_))) => Some(SaltClass::Colour),
        (_, Some(Value::Currency { .. })) => Some(SaltClass::Currency),
        (_, Some(Value::Point(_))) => Some(SaltClass::Point),
        (_, Some(Value::Constructor(_))) => Some(SaltClass::Constructor),
        (_, Some(Value::Sheet(_) | Value::Set(_) | Value::Error(_))) => None,
    }
}

/// The wrong value for an agreed cell, of the kind the cell was compared by, or `None` when the cell is no candidate or its value is too large.
/// The value is made from the saved one, to differ from it and from what the calculator gave (`computed`) by more than any rule of the comparer.
pub(crate) fn wrong_saved(outcome: &CellEval) -> Option<Salted> {
    class_of(outcome)?;
    match (&outcome.raw, &outcome.saved) {
        // Compared by the error alone: the file's error is another.
        (Value::Error(_), _) => {
            let saved_error = outcome.saved_error.map(other_error)?;
            Some(Salted { saved: outcome.saved.clone(), saved_error: Some(saved_error), class: SaltClass::Error })
        }
        (computed, Some(saved)) => {
            let (wrong, class) = wrong_value(computed, saved)?;
            Some(Salted { saved: Some(wrong), saved_error: outcome.saved_error, class })
        }
        _ => None,
    }
}

fn wrong_value(computed: &Value, saved: &Value) -> Option<(Value, SaltClass)> {
    Some(match saved {
        // A date holds whole seconds in a file and agrees within one: a day further is no date of the same instant.
        Value::Number(q) if q.unit == Unit::Date => {
            let mut m = *q;
            m.stored = if q.stored.is_finite() { q.stored + 1.0 } else { 0.0 };
            (Value::Number(m), SaltClass::Date)
        }
        Value::Number(q) => (Value::Number(moved(q, computed)), SaltClass::Number),
        Value::Bool(b) => (Value::Bool(!*b), SaltClass::Bool),
        // A text that no number reads as and that is not the text: it is exact against a text, and no number against a number.
        Value::Text(t) => (Value::text(if &**t == "\u{1}" { "\u{2}" } else { "\u{1}" }), SaltClass::Text),
        // Every channel half a range off: past any step the comparer allows, and no palette entry it was.
        Value::Color(c) => (Value::Color(Rgb { r: c.r ^ 0x80, g: c.g ^ 0x80, b: c.b ^ 0x80 }), SaltClass::Colour),
        Value::Currency { amount, currency } => (Value::Currency { amount: away(*amount, computed), currency: *currency }, SaltClass::Currency),
        Value::Point(p) => {
            let mut m = p.clone();
            m.x = moved(&p.x, computed);
            m.y = moved(&p.y, computed);
            (Value::Point(m), SaltClass::Point)
        }
        Value::Constructor(c) => {
            if c.numbers.len() > MAX_SALTED_ITEMS {
                return None;
            }
            let mut m = c.clone();
            // An empty constructor gains a number: the counts differ.
            if m.numbers.is_empty() {
                m.numbers.push(1.0);
            }
            for n in &mut m.numbers {
                *n = away(*n, computed);
            }
            (Value::Constructor(m), SaltClass::Constructor)
        }
        Value::Sheet(_) | Value::Set(_) | Value::Error(_) | Value::Unsupported(_) => return None,
    })
}
