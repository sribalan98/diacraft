//! What a geometry's quantities are worked out against.

use super::super::equations::{self, ByName, Compiled, Env, Eval};
use super::super::geometry::ViewBox;
use super::Q;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::custom::MOST_FORMULA;
use crate::read::elements::custom::plain_number;
use std::collections::BTreeSet;

/// What a geometry's quantities are worked out against.
pub(super) struct Ctx<'a> {
    pub(super) by_name: ByName<'a>,
    pub(super) vb: ViewBox,
    pub(super) stretch: (f64, f64),
    pub(super) log: (f64, f64),
    pub(super) has_fill: bool,
    pub(super) has_stroke: bool,
    pub(super) mods: Vec<f64>,
    pub(super) values: Vec<Eval>,
    pub(super) work: equations::Work,
    /// The modifiers any formula named, to the number of times each was named: the rows of those past `mods` are made.
    pub(super) named_mods: BTreeSet<u32>,
    /// The bytes of the expressions compiled since the last charge ([`Ctx::charge`]).
    pub(super) unpaid: usize,
}

impl Ctx<'_> {
    pub(super) fn env(&self) -> Env<'_> {
        Env { vb: self.vb, stretch: self.stretch, log: self.log, has_fill: self.has_fill, has_stroke: self.has_stroke, mods: &self.mods }
    }

    /// The values of the equations `compiled`, each worked out once (`equations::evaluate_all`).
    pub(super) fn evaluate(&mut self, compiled: &[Compiled]) {
        let env = Env { vb: self.vb, stretch: self.stretch, log: self.log, has_fill: self.has_fill, has_stroke: self.has_stroke, mods: &self.mods };
        self.values = equations::evaluate_all(compiled, &env, &mut self.work);
    }

    /// A parameter of a path: a number, or an expression, and `None` for one that breaks the syntax (the path is drawn as its
    /// frame). The expression is compiled once.
    pub(super) fn param_strict(&mut self, token: &str) -> Option<Q> {
        if let Some(v) = plain_number(token) {
            return Some(Q::num(v));
        }
        let compiled = self.compile(token);
        if compiled.error.is_some() { None } else { Some(self.quantity(compiled)) }
    }

    /// A parameter of a path, a handle or a glue point: a number, or an expression; one that breaks the syntax is the error `#NAME?`.
    pub(super) fn param(&mut self, token: &str) -> Q {
        if let Some(v) = plain_number(token) {
            return Q::num(v);
        }
        let compiled = self.compile(token);
        self.quantity(compiled)
    }

    /// An expression compiled: counted, and owed to the items by its length ([`Ctx::charge`]).
    pub(super) fn compile(&mut self, token: &str) -> Compiled {
        self.work.compiled = self.work.compiled.saturating_add(token.len() as u64);
        self.unpaid = self.unpaid.saturating_add(token.len());
        equations::compile(token, &self.by_name, &self.env())
    }

    /// Charges the items the expressions compiled since the last call stand for (one for each 64 bytes of their text), before the next is
    /// read: the work of reading a parameter is made whether or not the geometry it belongs to makes a row (an arc of no sweep makes none).
    pub(super) fn charge(&mut self, r: &mut Reader) -> Result<(), OdgError> {
        r.take_model_bytes(std::mem::take(&mut self.unpaid))
    }

    /// The quantity an expression compiled is, with its value worked out against the equations.
    fn quantity(&mut self, compiled: Compiled) -> Q {
        if let Some(n) = compiled.plain {
            return Q::num(n);
        }
        for n in &compiled.mods {
            self.named_mods.insert(*n);
        }
        let value = {
            let env =
                Env { vb: self.vb, stretch: self.stretch, log: self.log, has_fill: self.has_fill, has_stroke: self.has_stroke, mods: &self.mods };
            equations::evaluate_one(&compiled, &env, &self.values, &mut self.work)
        };
        // An expression past the limit is let go of, as the arithmetic on quantities does it: the value stands, and no cell holds the text
        // (a long one would be parsed again by every close of a subpath that began at it).
        let keep = compiled.error.is_none() && compiled.text.len() <= MOST_FORMULA;
        Q { v: value.value, e: keep.then_some(compiled.text), err: value.error }
    }
}
