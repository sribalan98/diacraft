//! The walk of two drawings: the older and the newer.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};

use diacraft_doc::Document;

use super::{Item, Kind, MOST_ITEMS, Request, Side};
use crate::check::meter::{Meter, Stop};

/// What a walk has found so far.
#[derive(Default)]
pub(crate) struct Out {
    pub(crate) items: Vec<Item>,
    pub(crate) counts: BTreeMap<Kind, usize>,
    pub(crate) total: usize,
    pub(crate) cut: bool,
}

/// The walk of two drawings: the older and the newer. Every method takes `&self`; what it finds goes through `emit`.
pub(crate) struct Walk<'d> {
    pub(crate) req: &'d Request,
    /// While a master is compared and only whether it differs is wanted: the changes found so far, which are not told.
    pub(crate) dry: std::cell::Cell<Option<usize>>,
    pub(crate) old: Side<'d>,
    pub(crate) new: Side<'d>,
    pub(crate) meter: Meter,
    pub(crate) out: RefCell<Out>,
    pub(crate) notes: RefCell<Vec<String>>,
    keep: Option<HashSet<Kind>>,
}

impl<'d> Walk<'d> {
    /// A walk of `old` and `new`, charged `max` steps.
    pub(crate) fn new(old: &'d Document, new: &'d Document, req: &'d Request, max: u64) -> Walk<'d> {
        Walk {
            req,
            dry: std::cell::Cell::new(None),
            old: Side::new(old),
            new: Side::new(new),
            meter: Meter::new(max),
            out: RefCell::new(Out::default()),
            notes: RefCell::new(Vec::new()),
            keep: req.kinds.as_ref().map(|kinds| kinds.iter().copied().collect()),
        }
    }

    /// Charges `n` steps; the walk ends with [`Stop`] when the budget is gone.
    pub(crate) fn step(&self, n: usize) -> Result<(), Stop> {
        self.meter.charge(n);
        self.meter.check()
    }

    /// Whether a kind is asked for.
    pub(crate) fn wants(&self, kind: Kind) -> bool {
        if kind == Kind::Formula && !self.req.formulas {
            return false;
        }
        self.keep.as_ref().is_none_or(|keep| keep.contains(&kind))
    }

    /// Takes one change: counted always, listed while the list has room. `make` builds the item only when it is listed.
    pub(crate) fn emit(&self, kind: Kind, make: impl FnOnce() -> Item) {
        if let Some(found) = self.dry.get() {
            self.dry.set(Some(found.saturating_add(1)));
            return;
        }
        if !self.wants(kind) {
            return;
        }
        let mut out = self.out.borrow_mut();
        let count = out.counts.entry(kind).or_insert(0);
        *count = count.saturating_add(1);
        out.total = out.total.saturating_add(1);
        if out.items.len() < self.req.limit.clamp(1, MOST_ITEMS) {
            out.items.push(make());
        } else {
            out.cut = true;
        }
    }

    /// Tells a sentence the answer's `notes` carry (once).
    pub(crate) fn note(&self, words: &str) {
        let mut notes = self.notes.borrow_mut();
        if !notes.iter().any(|n| n == words) {
            notes.push(words.to_owned());
        }
    }
}
