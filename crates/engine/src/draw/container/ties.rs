//! A shape's `Relationships` cell, read and written: the one reader and writer of the ties of callouts, containers and lists
//! (`docs/commands/containers.md` "Containers").
//!
//! The cell is a `SUM` of `DEPENDSON` calls, each a code and the shapes after it by `Sheet.<id>!SheetRef()`: 1 a container's members and 4
//! the containers a shape is in, 7 to 10 a shape on a container's left, right, top or bottom edge, 3 the callouts tied to a shape and 6 the
//! shape a callout points at, and 2, 5 and 11 a list's. A call of a code the caller does not own is kept in its place, and a target that is
//! no `Sheet.<id>` of a shape is kept as its text.
//!
//! [`Ties::from_expr`] finds the calls wherever they are (a callout's reading); [`Ties::is_plain`] says whether the formula is nothing but them,
//! which a container's writer asks first; [`Ties::check_rewritable`] refuses one that names more than [`MAX_TIE_MARKS`] shapes.

use std::cell::OnceCell;
use std::collections::HashSet;

use diacraft_doc::{Cell, CellAddr, CellEdit, FormulaSlot, Shape, SheetRef, Value};
use diacraft_formula::{Expr, Qualifier};

use crate::draw::read::Reader;

/// The code of a container's members.
pub(crate) const MEMBERS: u32 = 1;
/// The code of a list's members, in their order (a writer must not sort it).
pub(crate) const LIST_MEMBERS: u32 = 2;
/// The code of the callouts tied to a shape.
pub(crate) const CALLOUTS: u32 = 3;
/// The code of the containers a shape is in.
pub(crate) const IN_CONTAINER: u32 = 4;
/// The code of the list that holds a shape.
pub(crate) const IN_LIST: u32 = 5;
/// The code of the shape a callout points at.
pub(crate) const TARGET: u32 = 6;
/// The codes of a shape that sits on a container's left, right, top and bottom edge.
pub(crate) const ON_EDGE: [u32; 4] = [7, 8, 9, 10];

/// Most steps of the walk of one `Relationships` formula.
const MAX_TIE_STEPS: usize = 4_096;

/// The most shapes a `Relationships` formula is read as naming, in all its calls. A formula that names more is read as far as that and is **not rewritten** (a rewrite would drop the rest), so a command
/// that would change it is refused in words. The parser holds a formula to 131,072 nodes, so a formula names about 60,000 at most.
pub const MAX_TIE_MARKS: usize = 20_000;

/// What a `DEPENDSON` call names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// `Sheet.<id>!SheetRef()`.
    Sheet(u32),
    /// `REF()`: a shape that was lost.
    Lost,
    /// Anything else, as the formula printed it.
    Other(String),
}

/// A shape's `Relationships`: each `DEPENDSON` call, in formula order, as its code and what it names.
#[derive(Clone, Debug)]
pub(crate) struct Ties {
    pub(crate) calls: Vec<(u32, Vec<Mark>)>,
    /// The formula named more than [`MAX_TIE_MARKS`] shapes and the rest was not read.
    pub(crate) truncated: bool,
    /// The formula is nothing but a list of calls.
    plain: bool,
    /// The (code, shape) pairs named, made on the first question and kept in step by the changes.
    index: OnceCell<HashSet<(u32, u32)>>,
    /// The calls (by place) that a change left with no shape: [`Ties::drop_emptied`] takes them out. A call the file held empty is not among them.
    emptied: HashSet<usize>,
}

impl Ties {
    /// The calls of the formula `root`, walked and not evaluated.
    pub(crate) fn from_expr(root: &Expr) -> Ties {
        crate::tally::draw::tie_read();
        let mut calls = Vec::new();
        let mut kept = 0_usize;
        let mut truncated = false;
        let mut stack: Vec<&Expr> = vec![root];
        let mut steps = 0_usize;
        while let Some(e) = stack.pop() {
            steps += 1;
            if steps > MAX_TIE_STEPS {
                break;
            }
            match e {
                Expr::Call(call) if call.is("DEPENDSON") && call.qualifiers.is_empty() => {
                    if let Some(code) = code_of(call) {
                        let mut marks = Vec::new();
                        for arg in call.args.iter().skip(1).flatten() {
                            if kept >= MAX_TIE_MARKS {
                                truncated = true;
                                break;
                            }
                            kept += 1;
                            marks.push(mark_of(arg));
                        }
                        calls.push((code, marks));
                    }
                }
                Expr::Call(call) => stack.extend(call.args.iter().rev().flatten()),
                Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
                Expr::Binary(_, a, b) => {
                    stack.push(b);
                    stack.push(a);
                }
                _ => {}
            }
        }
        Ties { calls, truncated, plain: is_plain_list(root), index: OnceCell::new(), emptied: HashSet::new() }
    }

    /// The ties a cell holds in a formula of its own: none for a cell with none, or one that did not parse.
    pub(crate) fn of_cell(cell: Option<&Cell>) -> Ties {
        let Some(FormulaSlot::Local(formula)) = cell.map(|c| &c.formula) else { return Ties::default() };
        match &formula.ast {
            Ok(root) => Ties::from_expr(root),
            Err(_) => Ties { plain: false, ..Ties::default() },
        }
    }

    /// Whether the formula is nothing but a list of calls: what a container's writer asks before it rewrites a cell.
    pub(crate) fn is_plain(&self) -> bool {
        self.plain
    }

    /// Whether a command may rewrite these ties: the formula is nothing but a list of calls and was read to its end.
    pub(crate) fn is_rewritable(&self) -> bool {
        self.plain && !self.truncated
    }

    /// Whether the formula is a plain list of calls that holds a container's members (an empty one says the shape is a container too).
    pub(crate) fn lists_members(&self) -> bool {
        self.plain && self.has_code(MEMBERS)
    }

    /// Whether the formula is a plain list of calls that holds shapes as a whole: a container's members (code 1) or a list's (code 2). What goes along when the shape is moved, copied or deleted.
    pub(crate) fn holds_parts(&self) -> bool {
        self.plain && (self.has_code(MEMBERS) || self.has_code(LIST_MEMBERS))
    }

    /// Whether these ties are all of the formula's: refused in words when it named more shapes than were read, as what was not read could be a callout to follow, copy or delete, and a rewrite would drop it.
    pub(crate) fn check_rewritable(&self, id: u32) -> Result<(), crate::draw::Problem> {
        if self.truncated {
            return Err(crate::draw::Problem::failed(format!(
                "the Relationships of shape {id} names more than {MAX_TIE_MARKS} shapes, which is more than DiaCraft reads or rewrites: take some away first"
            )));
        }
        Ok(())
    }

    /// Keeps under `code` the shapes that `keep` says to, and everything that is not a shape of this page (a lost one, a name): one pass over the marks. → whether any went.
    pub(crate) fn retain_sheets(&mut self, code: u32, keep: impl Fn(u32) -> bool) -> bool {
        let mut removed = false;
        for (place, (c, marks)) in self.calls.iter_mut().enumerate() {
            if *c == code {
                crate::tally::draw::mark_scanned(marks.len());
                let before = marks.len();
                marks.retain(|m| !matches!(m, Mark::Sheet(id) if !keep(*id)));
                removed |= marks.len() != before;
                if marks.is_empty() && before > 0 {
                    self.emptied.insert(place);
                }
            }
        }
        if removed {
            self.index = OnceCell::new();
        }
        removed
    }

    /// The ties a shape holds in a `Relationships` formula of its own: `None` for a shape with none (a master's is not read, so a walk of the shapes inside a group costs a lookup each).
    pub(crate) fn of_shape(shape: &Shape) -> Option<Ties> {
        let cell = shape.sheet.cell("Relationships")?;
        let FormulaSlot::Local(formula) = &cell.formula else { return None };
        let Ok(root) = &formula.ast else { return None };
        Some(Ties::from_expr(root))
    }

    /// The ties of a sheet as inheritance finds them: its own formula, else its master's.
    pub(crate) fn of_sheet(reader: &Reader<'_>, sheet: &SheetRef) -> Ties {
        let Some(found) = reader.resolver().resolve(sheet, &CellAddr::direct("Relationships")) else { return Ties::default() };
        let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { return Ties::default() };
        let Ok(root) = &formula.ast else { return Ties::default() };
        Ties::from_expr(root)
    }

    /// The shapes named under `code`, in order: the lost ones and the ones that are not `Sheet.<id>` are no shapes here.
    pub(crate) fn targets(&self, code: u32) -> Vec<u32> {
        self.calls
            .iter()
            .filter(|(c, _)| *c == code)
            .flat_map(|(_, marks)| marks.iter())
            .filter_map(|m| if let Mark::Sheet(id) = m { Some(*id) } else { None })
            .collect()
    }

    /// The shapes named under `code`, in order, each once.
    pub(crate) fn ids(&self, code: u32) -> Vec<u32> {
        let mut seen: HashSet<u32> = HashSet::new();
        self.targets(code).into_iter().filter(|id| seen.insert(*id)).collect()
    }

    /// Every shape named, under any code, each once.
    pub(crate) fn all_ids(&self) -> Vec<u32> {
        let mut seen: HashSet<u32> = HashSet::new();
        self.calls
            .iter()
            .flat_map(|(_, marks)| marks.iter())
            .filter_map(|m| if let Mark::Sheet(id) = m { Some(*id) } else { None })
            .filter(|id| seen.insert(*id))
            .collect()
    }

    pub(crate) fn count(&self, code: u32) -> usize {
        self.calls.iter().filter(|(c, _)| *c == code).map(|(_, marks)| marks.len()).sum()
    }

    /// How many marks the ties hold in all.
    pub(crate) fn named(&self) -> usize {
        self.calls.iter().map(|(_, marks)| marks.len()).sum()
    }

    /// Whether some call has this code, even one that names nobody (an empty container still says it is one).
    pub(crate) fn has_code(&self, code: u32) -> bool {
        self.calls.iter().any(|(c, _)| *c == code)
    }

    fn index(&self) -> &HashSet<(u32, u32)> {
        self.index.get_or_init(|| {
            self.calls
                .iter()
                .flat_map(|(code, marks)| marks.iter().filter_map(move |m| if let Mark::Sheet(id) = m { Some((*code, *id)) } else { None }))
                .collect()
        })
    }

    /// Whether `id` is named under `code`: a step, after the index is made.
    pub(crate) fn contains(&self, code: u32, id: u32) -> bool {
        self.index().contains(&(code, id))
    }

    /// Whether the shape holds a tie that puts it on an edge of the container `id`.
    pub(crate) fn ids_on_edge(&self, id: u32) -> bool {
        ON_EDGE.iter().any(|code| self.contains(*code, id))
    }

    /// Names `id` under `code`, in the first call of that code or a new one; nothing when it is named there already. → whether it was added.
    pub(crate) fn add(&mut self, code: u32, id: u32) -> bool {
        if self.contains(code, id) {
            return false;
        }
        match self.calls.iter_mut().find(|(c, _)| *c == code) {
            Some((_, marks)) => marks.push(Mark::Sheet(id)),
            None => self.calls.push((code, vec![Mark::Sheet(id)])),
        }
        if let Some(index) = self.index.get_mut() {
            index.insert((code, id));
        }
        true
    }

    /// Makes sure a call with this code is there, naming nobody when it has no one (a container with no members).
    pub(crate) fn ensure(&mut self, code: u32) {
        if !self.has_code(code) {
            self.calls.push((code, Vec::new()));
        }
    }

    /// Puts the shapes `ids` under `code`, in this order, in the first call of the code (a new call when there is none), and takes the other calls of the code out. A mark of the code
    /// that is no shape of the page (a lost target, a name) is kept, after them: nothing a file said is dropped. A list's order is its members' order. → whether the formula changed.
    pub(crate) fn set_order(&mut self, code: u32, ids: &[u32]) -> bool {
        let current: Vec<&Mark> = self.calls.iter().filter(|(c, _)| *c == code).flat_map(|(_, marks)| marks.iter()).collect();
        let mut wanted: Vec<Mark> = ids.iter().map(|id| Mark::Sheet(*id)).collect();
        wanted.extend(current.iter().filter(|m| !matches!(m, Mark::Sheet(_))).map(|m| (*m).clone()));
        if current.iter().copied().eq(wanted.iter()) {
            return false;
        }
        let mut placed = false;
        self.calls.retain_mut(|(c, marks)| {
            if *c != code {
                return true;
            }
            if placed {
                return false;
            }
            placed = true;
            *marks = std::mem::take(&mut wanted);
            true
        });
        if !placed {
            self.calls.push((code, wanted));
        }
        self.index = OnceCell::new();
        self.emptied.clear();
        true
    }

    /// Takes `id` out from under `code`. → whether it was there.
    pub(crate) fn remove(&mut self, code: u32, id: u32) -> bool {
        self.retain_sheets(code, |named| named != id)
    }

    /// Takes many shapes out from under `code`, in one pass over the marks. → how many marks went.
    pub(crate) fn remove_many(&mut self, code: u32, ids: &HashSet<u32>) -> usize {
        let gone = std::cell::Cell::new(0_usize);
        self.retain_sheets(code, |id| {
            let keep = !ids.contains(&id);
            gone.set(gone.get() + usize::from(!keep));
            keep
        });
        gone.get()
    }

    /// Takes many shapes out from under every code, in one pass over the marks. → whether any went.
    pub(crate) fn forget_many(&mut self, ids: &HashSet<u32>) -> bool {
        let codes: Vec<u32> = self.calls.iter().map(|(c, _)| *c).collect::<HashSet<u32>>().into_iter().collect();
        let mut any = false;
        for code in codes {
            any |= self.retain_sheets(code, |id| !ids.contains(&id));
        }
        any
    }

    /// Takes every shape out from under `code`, keeping the empty call.
    pub(crate) fn clear(&mut self, code: u32) {
        for (c, marks) in &mut self.calls {
            if *c == code {
                marks.clear();
            }
        }
        self.index = OnceCell::new();
    }

    /// Takes out the calls that a change left with no shape, except those of the codes in `keep` (a container's list of members stays, empty: it says the shape is a container). A call the file held with no
    /// shape stays, and so does one that a shape was put back into.
    pub(crate) fn drop_emptied(&mut self, keep: &[u32]) {
        if self.emptied.is_empty() {
            return;
        }
        let mut place = 0_usize;
        let emptied = std::mem::take(&mut self.emptied);
        self.calls.retain(|(code, marks)| {
            let here = place;
            place += 1;
            !(emptied.contains(&here) && marks.is_empty() && !keep.contains(code))
        });
        self.emptied = HashSet::new();
        self.index = OnceCell::new();
    }

    /// The formula: a `SUM` of the calls, as the files write it.
    pub(crate) fn print(&self) -> String {
        let calls: Vec<String> = self
            .calls
            .iter()
            .map(|(code, marks)| {
                let mut call = format!("DEPENDSON({code}");
                for mark in marks {
                    call.push(',');
                    match mark {
                        Mark::Sheet(id) => call.push_str(&format!("Sheet.{id}!SheetRef()")),
                        Mark::Lost => call.push_str("REF()"),
                        Mark::Other(text) => call.push_str(text),
                    }
                }
                call.push(')');
                call
            })
            .collect();
        format!("SUM({})", calls.join(","))
    }

    /// The write that makes the shape's `Relationships` these ties.
    pub(crate) fn write(&self, sheet: SheetRef) -> (SheetRef, CellAddr, CellEdit) {
        (sheet, CellAddr::direct("Relationships"), CellEdit::Cell(Cell::with_formula(&self.print(), Some(Value::from_text("0")))))
    }
}

impl Default for Ties {
    fn default() -> Ties {
        Ties { calls: Vec::new(), truncated: false, plain: true, index: OnceCell::new(), emptied: HashSet::new() }
    }
}

impl PartialEq for Ties {
    fn eq(&self, other: &Ties) -> bool {
        self.calls == other.calls && self.truncated == other.truncated
    }
}

impl Eq for Ties {}

fn mark_of(e: &Expr) -> Mark {
    match e {
        Expr::Call(call) if call.is("SHEETREF") => {
            if let [Qualifier::Path(segments)] = call.qualifiers.as_slice()
                && let [sheet, id] = segments.as_slice()
                && sheet.name.eq_ignore_ascii_case("sheet")
                && sheet.index.is_none()
                && id.index.is_none()
                && let Ok(id) = id.name.parse::<u32>()
            {
                return Mark::Sheet(id);
            }
            Mark::Other(diacraft_formula::print(e))
        }
        Expr::Call(call) if call.is("REF") && call.args.is_empty() => Mark::Lost,
        other => Mark::Other(diacraft_formula::print(other)),
    }
}

/// The code a `DEPENDSON` call opens with: a whole number from 0 to 999,999.
fn code_of(call: &diacraft_formula::Call) -> Option<u32> {
    let code = match call.args.first() {
        Some(Some(Expr::Number(n))) => n.quantity().map(|q| q.stored),
        _ => None,
    }?;
    whole_code(code)
}

/// `code` as the code of a call: a whole number from 0 to 999,999, and no other number.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked whole from 0 to 999,999")]
pub(crate) fn whole_code(code: f64) -> Option<u32> {
    ((0.0..1.0e6).contains(&code) && code.fract() == 0.0).then_some(code as u32)
}

/// Whether the formula is nothing but a list of `DEPENDSON` calls: one, or a `SUM` of them.
fn is_plain_list(root: &Expr) -> bool {
    let call = |e: &Expr| matches!(e, Expr::Call(c) if c.is("DEPENDSON") && c.qualifiers.is_empty() && code_of(c).is_some() && c.args.iter().skip(1).all(Option::is_some));
    match root {
        Expr::Call(c) if c.is("SUM") && c.qualifiers.is_empty() => c.args.iter().all(|a| a.as_ref().is_some_and(call)),
        other => call(other),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/container/ties/tests.rs"]
mod tests;
