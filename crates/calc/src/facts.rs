//! What a formula holds that an analysis wants, found once per formula ("walk a formula once by pointer").
//!
//! The oracle asks of each cell which functions its formula calls, whether it names a clock function, which cells it names, and which
//! sheets' text it reads. Done by walking the tree for each question and for each cell, that is quadratic in a formula of 100,000 nodes
//! met by 100,000 instances. A [`Facts`] is made by one walk of the tree and kept under the address of the `Formula`, which a document
//! shares between every cell that inherits it and which lives as long as the document does.

mod reach;
mod reach_walk;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_formula::{Call, CellRef, Expr, Formula, Qualifier, Segment};

use crate::eval::Evaluator;

pub(crate) use reach::Reach;
pub(crate) use reach_walk::{TEXT_MEASURES, reach};

/// The functions whose argument names a cell and is no read of it ("A `GETREF` or `GETVAL` argument: No"). A change to the cell
/// does not work out the formula that holds the call, which is also why a `SETF` names its target through `GETREF`: a write to the target is no read of it. There the cell
/// is not even worked out for the call (see [`Named`]).
pub(crate) const ADDRESS_FUNCTIONS: [&str; 2] = ["GETREF", "GETVAL"];

/// The functions that walk a path. They read every cell of the `Geometry` section their first argument names,
/// and the `Width`, `Height` and `Rounding` of the shape that holds it, none of which the formula names: the dependency graph links them
/// (`affected.rs`), so an edit to a row, to the size or to the rounding works the cell out again and no other edit does.
pub(crate) const PATH_FUNCTIONS: [&str; 7] =
    ["ANGLEALONGPATH", "DISTTOPATH", "NEARESTPOINTONPATH", "PATHLENGTH", "PATHSEGMENT", "POINTALONGPATH", "SEGMENTCOUNT"];

/// The functions that read rows of the `User` section of the sheet they are read on, which their text does not name, each with the rows: `HASCATEGORY` the shape's categories, and
/// `THEME` its scheme numbers. The facts list each such cell as a reference the formula names, so that the dependency graph and the order the cells are worked out in hold it as any
/// other.
pub(crate) const USER_ROW_READS: [(&str, &[&str]); 2] = [("HASCATEGORY", &["msvShapeCategories"]), ("THEME", &["msvThemeColors", "msvThemeEffects"])];

/// A read of a shape's text that a formula makes: through `SHAPETEXT`, `TEXTWIDTH` or `TEXTHEIGHT`, or by naming `TheText`.
#[derive(Clone, Debug)]
pub(crate) enum TextRead {
    /// The formula's own sheet's text.
    Own,
    /// The text of the sheet this reference names.
    Of(CellRef),
}

/// A reference a formula names, with how it names it. **This is the one place the notions of "reads" are told apart**: a reference that is the argument of
/// [`ADDRESS_FUNCTIONS`] is *address only*, and a reference anywhere else is a read.
///
/// **The target of a `SETF` is neither and is not listed** ("`SETF`'s target is not read"): the reference of the `GETREF` that is the first argument
/// of a `SETF` ([`crate::eval::calls::setf::through_getref`]) gives the call a cell to write and no value, so no walk works that cell out, follows it or links it. Elsewhere in the
/// formula the same cell is listed as any other.
///
/// * The graph of what an edit reaches ([`Facts::links`]: `affected.rs`, the reader lists of `index.rs`) holds the reads: **a change to a cell that is only an address does
///   not work the formula out again.**
/// * The order cells are worked out in, and what follows the cells a cell's value comes from ([`Facts::named`]: `cycle.rs`, `entry.rs`, the clock walk of `recalc.rs`),
///   hold every reference that is listed. `GETVAL(Width)` and `GETREF(User.Q)*22` give the value of the cell they name, so the cell is worked out before them, in the same recalculation,
///   and a loop of such reads is a loop for the evaluator (it needs the result of the cell it is reading): what the graph leaves out is only when the formula is asked to run.
#[derive(Clone, Debug)]
pub(crate) struct Named {
    /// The reference, with a path qualifier or none.
    pub cell: CellRef,
    /// Whether the reference is the argument of `GETREF` or `GETVAL`: it names a cell and is no link of the dependency graph.
    pub address_only: bool,
}

/// The result of one walk of a formula.
#[derive(Debug, Default)]
pub(crate) struct Facts {
    /// The functions called, in capitals, each once, in the order met.
    pub functions: Vec<String>,
    /// Whether a clock function (`NOW`, `RAND`, `DOC*`, `FILENAME`, `DIRECTORY`) is called anywhere, in a branch taken or not.
    pub calls_clock: bool,
    /// The references with no sheet-returning call before them, the targets of `SETF` aside, each with whether it is an address only (see [`Named`]); [`Facts::named`] and
    /// [`Facts::links`] are the two views the walks take of them.
    pub refs: Vec<Named>,
    /// The reads of shape text.
    pub text_reads: Vec<TextRead>,
    /// Whether a function that carries a point between frames is called (`PAR`, `LOC`, `LOCTOLOC`, `LOCTOPAR`, `ANGLETOLOC`, `ANGLETOPAR`): it
    /// reads the pose cells of the shapes whose frames it carries between, which no reference names.
    pub frame: bool,
    /// Whether one of those calls reads the pose of the formula's own shape too: `LOC`, which carries a point to it, and `PAR` of a point that
    /// names no cell, which is then in its own frame. (`PAR(PNT(Sheet.4!Connections.X1, ...))` is in the frame of shape 4 and goes to its
    /// parent's: the shape's own pose is not read. The groups it is in are, in every case.)
    pub frame_own: bool,
    /// Whether the formula reads cells that its text does not name: a reference with a call before it (`LISTSHEETREF()!Width`), or a function that
    /// reads the members of a list, a container or a callout, or works a string out as a formula.
    pub dynamic: bool,
}

/// Where a walk meets an expression, which says what a reference there is ([`Named`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Anywhere but the two below: a reference is read.
    Read,
    /// The argument of `GETREF` or `GETVAL` itself: a reference is an address only. What a sum or a branch under the call reads is no name of a cell, and is read.
    Address,
    /// The first argument of a `SETF` that names its target through `GETREF`, and the reference that call holds: a cell to write, which is not listed.
    Target,
}

impl Facts {
    /// The bytes the facts hold, as accounted.
    fn size(&self) -> u64 {
        64 + (self.functions.len() as u64) * 32 + (self.refs.len() as u64) * 160 + (self.text_reads.len() as u64) * 160
    }

    /// **Every reference whose cell the formula can take a value of**, the addresses of `GETREF` and `GETVAL` too: the cells a walk of the cells a cell reads follows, so that
    /// they are worked out first. The target of a `SETF` is not one of them.
    pub fn named(&self) -> impl Iterator<Item = &CellRef> {
        self.refs.iter().map(|named| &named.cell)
    }

    /// **The references that are links of the dependency graph**: the ones a change to the cell works the formula out again for. A cell named by `GETREF` or
    /// `GETVAL` only is not among them; one that is also named anywhere else is, once for each place that names it.
    pub fn links(&self) -> impl Iterator<Item = &CellRef> {
        self.refs.iter().filter(|named| !named.address_only).map(|named| &named.cell)
    }
}

impl Evaluator<'_, '_> {
    /// The facts of a formula, walked on the first ask and kept under the formula's address; `None` when the formula has no tree, or the
    /// budget or memory ran out. The walk is charged a step a node.
    pub(crate) fn facts_of(&mut self, formula: &Arc<Formula>) -> Option<Arc<Facts>> {
        let key = Arc::as_ptr(formula) as usize;
        if let Some(known) = self.ctx.facts.get(&key) {
            return Some(Arc::clone(known));
        }
        let expr = formula.ast.as_ref().ok()?;
        let nodes = expr.node_count();
        if !self.steps(nodes) {
            return None;
        }
        let facts = walk(expr);
        if !self.ctx.hold_bytes(facts.size()) {
            return None;
        }
        let facts = Arc::new(facts);
        self.ctx.facts.insert(key, Arc::clone(&facts));
        Some(facts)
    }
}

pub(crate) fn is_clock_function(name: &str) -> bool {
    matches!(name, "NOW" | "RAND" | "DOCCREATION" | "DOCLASTEDIT" | "DOCLASTPRINT" | "DOCLASTSAVE" | "FILENAME" | "DIRECTORY")
}

fn is_text_function(name: &str) -> bool {
    matches!(name, "TEXTWIDTH" | "TEXTHEIGHT" | "SHAPETEXT")
}

fn names_the_text(r: &CellRef) -> bool {
    r.path.last().is_some_and(|s| &*s.name == "TheText")
}

/// The arguments of `call` (`upper` is its name in capitals), met at `place`, each with the place it is met at.
fn arguments<'a>(call: &'a Call, upper: &str, place: Place) -> impl Iterator<Item = (&'a Expr, Place)> {
    let inside = match place {
        Place::Target => Place::Target,
        _ if ADDRESS_FUNCTIONS.contains(&upper) => Place::Address,
        _ => Place::Read,
    };
    // `SETF(GETREF(cell), ...)`, and no other form of a first argument: any other is worked out for the value that names the cell (`setf::target_of`).
    let first = call.args.first().and_then(Option::as_ref);
    let sets = upper == "SETF" && first.and_then(crate::eval::calls::setf::through_getref).is_some_and(|args| matches!(args, [Some(Expr::Ref(_))]));
    call.args.iter().enumerate().filter_map(move |(nth, arg)| Some((arg.as_ref()?, if sets && nth == 0 { Place::Target } else { inside })))
}

/// Walks a tree once, with an explicit stack.
pub(crate) fn walk(expr: &Expr) -> Facts {
    let mut facts = Facts::default();
    // The names met so far, so that a formula of thousands of names is not searched once for each.
    let mut met: HashSet<String> = HashSet::new();
    // Each expression comes with the place it is met at.
    let mut stack: Vec<(&Expr, Place)> = vec![(expr, Place::Read)];
    while let Some((e, place)) = stack.pop() {
        match e {
            Expr::Call(c) => {
                let upper = c.name.to_ascii_uppercase();
                if is_clock_function(&upper) {
                    facts.calls_clock = true;
                }
                if is_text_function(&upper) {
                    // The first argument names the text when it is a reference to `TheText`; anything else reads the formula's own.
                    match c.args.first() {
                        Some(Some(Expr::Ref(r))) if names_the_text(r) => facts.text_reads.push(TextRead::Of((**r).clone())),
                        _ => facts.text_reads.push(TextRead::Own),
                    }
                }
                if let Some((_, rows)) = USER_ROW_READS.iter().find(|(name, _)| *name == upper)
                    && c.qualifiers.iter().all(|q| matches!(q, Qualifier::Path(_)))
                {
                    facts.refs.extend(rows.iter().map(|row| Named {
                        cell: CellRef { qualifiers: c.qualifiers.clone(), path: vec![Segment::new("User"), Segment::new(row)] },
                        address_only: false,
                    }));
                }
                stack.extend(arguments(c, &upper, place));
                if met.insert(upper.clone()) {
                    facts.functions.push(upper);
                }
                for q in &c.qualifiers {
                    if let Qualifier::Call { args, .. } = q {
                        stack.extend(args.iter().flatten().map(|arg| (arg, Place::Read)));
                    }
                }
            }
            Expr::Ref(r) => {
                if place != Place::Target {
                    if names_the_text(r) {
                        facts.text_reads.push(TextRead::Of((**r).clone()));
                    }
                    if r.qualifiers.iter().all(|q| matches!(q, Qualifier::Path(_))) {
                        facts.refs.push(Named { cell: (**r).clone(), address_only: place == Place::Address });
                    }
                }
                // What a call before the reference takes chooses the sheet: it is read, wherever the reference stands.
                for q in &r.qualifiers {
                    if let Qualifier::Call { args, .. } = q {
                        stack.extend(args.iter().flatten().map(|arg| (arg, Place::Read)));
                    }
                }
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push((x, Place::Read)),
            Expr::Binary(_, a, b) => {
                stack.push((a, Place::Read));
                stack.push((b, Place::Read));
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    let found = reach(expr).0;
    (facts.frame, facts.frame_own, facts.dynamic) = (found.frame, found.frame_own, found.dynamic);
    facts
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/calc/src/facts/tests.rs"]
mod tests;
