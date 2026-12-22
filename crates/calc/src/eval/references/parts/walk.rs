//! What one walk of the drawing keeps from one sheet to the next.

use std::collections::HashMap;
use std::mem::{size_of, size_of_val};
use std::ops::Range;
use std::sync::Arc;

use diacraft_doc::{CellAddr, FormulaSlot, Lookup, Owner, Sheet, SheetRef, Source};
use diacraft_formula::{Call, Expr, Formula, Index, Number, Qualifier};
use diacraft_units::Unit;

use crate::eval::{Env, Evaluator};
use crate::propagate::changes::{SectionFormulas, each_formula};
use crate::rules::KEY_BYTES;

use super::{PartNames, QualifiedName, Uses};

/// The bytes of formula text searched for the words, and the places of formulas looked at, that one step pays for. The search is a look at bytes, far cheaper than the reading of a formula a
/// step stands for, and each formula is searched once for the walk, whatever the number of sheets that hold it; a walk of a drawing whose formulas read nothing of the names costs a few
/// steps for each hundred thousand bytes of its text.
const SEARCHED_PER_STEP: usize = 4096;

/// Sheet visits covered by one step, paid before the first visit of each batch, including formula-free sheets.
const SHEETS_PER_STEP: usize = 256;

/// What the entry of a formula searched is charged, as accounted: a pointer and what it reads.
const SEARCH_BYTES: u64 = (size_of::<usize>() + size_of::<Uses>()) as u64;

/// What one walk of the drawing keeps from one sheet to the next.
pub(super) struct Walk<'n> {
    pub(super) names: &'n PartNames,
    pub(super) words: Vec<&'static [u8]>,
    /// What each formula searched reads, by the allocation it is held in (the document holds it for the walk).
    pub(super) searched: HashMap<usize, Uses>,
    pub(super) qualified: Vec<QualifiedName>,
    /// The bytes searched and the places looked at that are not yet charged.
    pub(super) unpaid: usize,
    pub(super) sheets_left: usize,
    pub(super) sections: SectionFormulas,
    /// The formulas of each master shape looked at that read something of the names.
    pub(super) masters: HashMap<SheetRef, Arc<Vec<(CellAddr, Uses)>>>,
    /// Whether a style holds a formula that reads something of the names: only then are the cells a sheet holds as `Inh` asked for the formula a style gives them.
    pub(super) styled: bool,
}

impl Walk<'_> {
    pub(super) fn visit_sheet(&mut self, ev: &mut Evaluator<'_, '_>) -> bool {
        if ev.ctx.stats.budget_exhausted {
            return false;
        }
        if self.sheets_left == 0 {
            if !ev.steps(1) {
                return false;
            }
            self.sheets_left = SHEETS_PER_STEP;
        }
        self.sheets_left -= 1;
        true
    }

    /// Resolve the static calls on the sheet evaluating the cell, including a master's rebinding of `Sheet.<id>`.
    pub(super) fn qualified_changed(&self, ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, addr: &CellAddr, range: Range<usize>) -> bool {
        if range.is_empty() || !ev.steps(1) {
            return false;
        }
        let Some(res) = ev.res.resolve(sheet, addr) else { return false };
        let env = Env::new(res.on, res.rebind);
        let Some(calls) = self.qualified.get(range) else { return false };
        for call in calls {
            if ev.ctx.stats.budget_exhausted {
                break;
            }
            if call.changed(ev, self.names, &env) {
                return true;
            }
        }
        false
    }

    /// What one formula reads: nothing, and no walk of its tree, for a text that holds none of the words.
    fn scan(&mut self, ev: &mut Evaluator<'_, '_>, formula: &Arc<Formula>) -> Uses {
        if ev.ctx.stats.budget_exhausted {
            return Uses::default();
        }
        self.unpaid = self.unpaid.saturating_add(1);
        let at = Arc::as_ptr(formula) as usize;
        let known = self.searched.get(&at).cloned();
        let uses = match known {
            Some(uses) => uses,
            None => {
                self.unpaid = self.unpaid.saturating_add(formula.source.len());
                let uses = match &formula.ast {
                    Ok(expr) if holds_a_word(&formula.source, &self.words) && ev.work(formula.source.len()) && ev.steps(expr.node_count()) => {
                        read_by(self.names, expr, &mut self.qualified, ev)
                    }
                    _ => Uses::default(),
                };
                if ev.ctx.hold_bytes(SEARCH_BYTES) {
                    self.searched.insert(at, uses.clone());
                }
                uses
            }
        };
        let due = self.unpaid / SEARCHED_PER_STEP;
        if due > 0 {
            self.unpaid %= SEARCHED_PER_STEP;
            // A budget this spends is read by the caller from the evaluator (`stats.budget_exhausted`).
            let _ = ev.steps(due);
        }
        uses
    }

    /// The formulas the sheet is worked out by that read something of the names: those it holds, those its `Inh` cells take from a style, and those of its master shape that it holds no cell of
    /// or holds as `Inh`, each with its cell and what it reads.
    pub(super) fn formulas_of(&mut self, ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, data: &Sheet) -> Vec<(CellAddr, Uses)> {
        let mut out: Vec<(CellAddr, Uses)> = Vec::new();
        let mut inherited: Vec<CellAddr> = Vec::new();
        let mut sections = std::mem::take(&mut self.sections);
        each_formula(data, &mut sections, |addr, formula| match formula {
            Some(formula) => {
                let uses = self.scan(ev, formula);
                if uses.any() {
                    out.push((addr.clone(), uses));
                }
            }
            None if self.styled && ev.steps(1) && ev.ctx.hold_bytes(KEY_BYTES) => inherited.push(addr.clone()),
            None => {}
        });
        self.sections = sections;
        // The formulas a style gives; those a master shape gives are the master shape's, below.
        let inherited_bytes = (inherited.len() as u64).saturating_mul(KEY_BYTES);
        for addr in inherited {
            if ev.ctx.stats.budget_exhausted {
                break;
            }
            let Some(found) = ev.res.resolve(sheet, &addr) else { continue };
            if matches!(found.formula.source, Source::Style { .. })
                && let Some(cell) = found.formula.cell
                && let FormulaSlot::Local(formula) = &cell.formula
            {
                let uses = self.scan(ev, formula);
                if uses.any() {
                    out.push((addr, uses));
                }
            }
        }
        ev.ctx.release_bytes(inherited_bytes);
        let SheetRef::Shape(at) = sheet else { return out };
        if !matches!(at.owner, Owner::Page(_)) {
            return out;
        }
        let Ok(Some(step)) = ev.res.master_step(at) else { return out };
        let master = SheetRef::Shape(step.shape);
        let cells = match self.masters.get(&master) {
            Some(known) => Arc::clone(known),
            None => {
                let found = ev.res.sheet(&master).map(|shape| self.own_formulas(ev, shape)).unwrap_or_default();
                let found = Arc::new(found);
                self.masters.insert(master, Arc::clone(&found));
                found
            }
        };
        // A step for each cell of the master shape looked at, before it is.
        if !ev.steps(cells.len()) {
            return out;
        }
        out.extend(
            cells
                .iter()
                .filter(|(addr, _)| match ev.res.lookup(data, addr) {
                    Lookup::Missing => true,
                    Lookup::Found(cell) => matches!(cell.formula, FormulaSlot::Inherit),
                    Lookup::Deleted => false,
                })
                .cloned(),
        );
        out
    }

    /// The formulas a master shape holds itself that read something of the names.
    pub(super) fn own_formulas(&mut self, ev: &mut Evaluator<'_, '_>, data: &Sheet) -> Vec<(CellAddr, Uses)> {
        let mut out: Vec<(CellAddr, Uses)> = Vec::new();
        let mut sections = std::mem::take(&mut self.sections);
        each_formula(data, &mut sections, |addr, formula| {
            let Some(formula) = formula else { return };
            let uses = self.scan(ev, formula);
            if uses.any() {
                out.push((addr.clone(), uses));
            }
        });
        self.sections = sections;
        out
    }
}

/// Whether the qualifiers name a master or a style by a name in `names`, with the arguments of the calls among them pushed to `stack`.
fn qualifiers_name<'a>(names: &PartNames, qualifiers: &'a [Qualifier], stack: &mut Vec<&'a Expr>) -> bool {
    let mut found = false;
    let mut styles = false;
    for q in qualifiers {
        match q {
            Qualifier::Path(segments) => {
                if styles {
                    // A numeric style qualifier changes its lookup only when the ID appears or disappears.
                    found |= match segments.as_slice() {
                        [s, id] if s.name.eq_ignore_ascii_case("Sheet") => {
                            id.name.parse().ok().and_then(|id| names.renamed_styles.get(&id)).is_some_and(|c| c.membership)
                        }
                        [s, ..] => names.styles.contains(&s.name),
                        [] => false,
                    };
                }
                styles = false;
                if let [one] = segments.as_slice() {
                    if one.name.eq_ignore_ascii_case("Masters") {
                        found |= match &one.index {
                            Some(Index::Name(name)) => names.masters.contains(name),
                            Some(Index::Number(n)) => names.masters.contains(n.to_string().as_str()),
                            None => false,
                        };
                    }
                    styles = one.index.is_none() && one.name.eq_ignore_ascii_case("Styles");
                }
            }
            Qualifier::Call { args, .. } => {
                styles = false;
                stack.extend(args.iter().flatten());
            }
        }
    }
    found
}

/// What one call reads of the names, besides its qualifiers.
fn call_uses(names: &PartNames, call: &Call, out: &mut Uses, qualified: &mut Vec<QualifiedName>, ev: &mut Evaluator<'_, '_>) {
    if call.is("MASTERNAME") || call.is("NAME") {
        if call.qualifiers.is_empty() {
            out.own_name = true;
        } else if call.qualifiers.iter().any(|q| matches!(q, Qualifier::Call { .. })) {
            out.dynamic_name = true;
        } else {
            let bytes = call.qualifiers.iter().fold(size_of::<QualifiedName>(), |total, q| {
                let segments = match q {
                    Qualifier::Path(s) => size_of_val(s.as_slice()),
                    _ => 0,
                };
                total.saturating_add(size_of::<Qualifier>()).saturating_add(segments)
            });
            if ev.ctx.hold_bytes(bytes as u64) {
                let universal = match call.args.first().and_then(Option::as_ref) {
                    None => Some(false),
                    Some(Expr::Number(Number::Measured { value, unit: Unit::Unitless, power: None })) => Some(value.trunc() == 750.0),
                    _ => None,
                };
                qualified.push(QualifiedName { path: call.qualifiers.clone(), master_name: call.is("MASTERNAME"), universal });
            }
        }
    }
    // These calls can read a part name from shape text or a caller's bindings, with no such reference in their tree.
    if call.is("EVALTEXT") {
        out.named |= matches!(call.args.as_slice(), [] | [None] | [Some(Expr::Ref(_))]);
    } else if call.is("EVALCELL") {
        out.named |= !call.args.len().is_multiple_of(2) && matches!(call.args.first(), Some(Some(Expr::Ref(_))));
    }
    if call.is("USE")
        && let Some(Some(Expr::Str(name) | Expr::Guid(name))) = call.args.first()
    {
        out.uses_master |= names.masters.contains(name);
    }
    out.theme |= call.is("THEME");
}

/// What a formula reads of the names, found by a walk of its tree with a stack of its own.
fn read_by(names: &PartNames, expr: &Expr, qualified: &mut Vec<QualifiedName>, ev: &mut Evaluator<'_, '_>) -> Uses {
    let mut out = Uses::default();
    let first = qualified.len();
    let mut stack: Vec<&Expr> = vec![expr];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => out.named |= qualifiers_name(names, &r.qualifiers, &mut stack),
            Expr::Call(c) => {
                out.named |= qualifiers_name(names, &c.qualifiers, &mut stack);
                call_uses(names, c, &mut out, qualified, ev);
                stack.extend(c.args.iter().flatten());
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    out.qualified = first..qualified.len();
    out
}

fn holds_a_word(source: &str, words: &[&[u8]]) -> bool {
    words.iter().any(|word| source.as_bytes().windows(word.len()).any(|w| w.eq_ignore_ascii_case(word)))
}
