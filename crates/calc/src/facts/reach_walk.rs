//! The walk of [`reach`]: what it has found, and the nodes it has met.

use diacraft_formula::{Expr, MAX_DEPTH, Qualifier};

use super::{Reach, USER_ROW_READS};

/// The functions that carry a point or an angle from one frame to another, reading the pose cells of both shapes.
pub(super) const FRAME_FUNCTIONS: [&str; 6] = ["PAR", "LOC", "LOCTOLOC", "LOCTOPAR", "ANGLETOLOC", "ANGLETOPAR"];

/// The functions that measure the size of a shape's text. They read the character and
/// paragraph formats of the runs, the tab stops, the margins and the page's scale, none of which the formula names: the dependency graph links
/// them (`affected.rs`).
pub(crate) const TEXT_MEASURES: [&str; 2] = ["TEXTHEIGHT", "TEXTWIDTH"];

/// The functions that read cells no reference in the formula names and that the graph cannot name: sheets chosen at run time, strings read as
/// formulas, and the two that measure a shape's box, which read the geometry of the shape and of every member of a group, and their poses.
/// They are worked out after every edit that changed anything; no file holds either of the box
/// functions, so no saved value is at risk of being rewritten by it.
///
/// **`SETF` is not one of them**. It reads the cells its text names, as any call does, and none by a choice made at run time. In the
/// list it would be worked out after every edit: a counter would move by sixteen on each edit, and an idempotent call would ask for its write
/// each time.
/// No rule of the action functions says a call is worked out on any edit but the ones that change what it reads.
/// Where a `SETF` sits with a call that is dynamic (or is reached by an `EVALCELL` of its cell), it runs when that call does.
pub(super) const DYNAMIC_FUNCTIONS: [&str; 12] = [
    "EVALCELL",
    "EVALTEXT",
    "LISTSHEETREF",
    "LISTMEMBERCOUNT",
    "LISTORDER",
    "CONTAINERSHEETREF",
    "CONTAINERCOUNT",
    "CONTAINERMEMBERCOUNT",
    "CALLOUTTARGETREF",
    "CALLOUTCOUNT",
    "BOUNDINGBOXDIST",
    "BOUNDINGBOXRECT",
];

/// The walk of [`reach`]: what it has found, and the nodes it has met.
#[derive(Default)]
struct ReachWalk {
    found: Reach,
    nodes: usize,
}

impl ReachWalk {
    /// Meets `e` and everything under it. From [`MAX_DEPTH`] levels down the rest of the tree is walked with a stack of its own.
    fn visit(&mut self, e: &Expr, depth: usize) {
        if depth >= MAX_DEPTH {
            return self.visit_deep(e);
        }
        self.nodes += 1;
        self.note(e);
        each_child(e, &mut |child| self.visit(child, depth + 1));
    }

    /// Meets `root` and everything under it with a stack on the heap: a tree no parser made, or the levels of one that are past the recursion.
    fn visit_deep(&mut self, root: &Expr) {
        let mut stack: Vec<&Expr> = vec![root];
        while let Some(e) = stack.pop() {
            self.nodes += 1;
            self.note(e);
            each_child(e, &mut |child| stack.push(child));
        }
    }

    /// What the node `e` says of itself, and not what is under it.
    fn note(&mut self, e: &Expr) {
        let found = &mut self.found;
        match e {
            Expr::Call(c) => {
                let is = |names: &[&str]| names.iter().any(|n| c.name.eq_ignore_ascii_case(n));
                found.frame |= is(&FRAME_FUNCTIONS);
                found.dynamic |= is(&DYNAMIC_FUNCTIONS);
                found.measures_text |= is(&TEXT_MEASURES);
                // A call read on another sheet reads that sheet's `User` rows (`USER_ROW_READS`), so it reaches beyond the formula's own.
                found.qualified |= !c.qualifiers.is_empty() && USER_ROW_READS.iter().any(|(name, _)| c.name.eq_ignore_ascii_case(name));
                if is(&["LOC"]) || (is(&["PAR"]) && !c.args.first().and_then(Option::as_ref).is_some_and(names_a_cell)) {
                    found.frame_own = true;
                }
                // A call before the call's name chooses the sheet it is read on at run time.
                found.dynamic |= c.qualifiers.iter().any(|q| matches!(q, Qualifier::Call { .. }));
            }
            Expr::Ref(r) => {
                found.qualified |= !r.qualifiers.is_empty();
                found.dynamic |= r.qualifiers.iter().any(|q| matches!(q, Qualifier::Call { .. }));
            }
            Expr::Unary(..) | Expr::Percent(_) | Expr::Binary(..) => {}
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
}

/// What a formula reaches, found by one walk that allocates nothing, so that every formula of a page can be asked. With the number of nodes met,
/// for the caller to charge.
///
/// **No allocation.** The walk recurses on the tree, which the parser keeps at most [`MAX_DEPTH`] deep (the formula crate: "code that walks a tree
/// may recurse to `MAX_DEPTH`"), so it needs no stack of its own: a formula costs the frames of its depth and no heap. A tree built by hand that
/// is deeper than that is walked from the level where it passes the depth with a stack of its own, on the heap, so that no tree is answered
/// differently or overflows the thread's stack (the tests hold this walk to the answers of one that keeps a stack from the root, for trees of
/// every depth).
pub(crate) fn reach(expr: &Expr) -> (Reach, usize) {
    let mut walk = ReachWalk::default();
    walk.visit(expr, 0);
    (walk.found, walk.nodes)
}

/// Calls `f` with each expression directly under `e`: the arguments of a call and of the calls in its qualifiers, the arguments of the calls in a
/// reference's qualifiers, and the operands of an operator.
fn each_child<'a>(e: &'a Expr, f: &mut impl FnMut(&'a Expr)) {
    match e {
        Expr::Call(c) => {
            c.args.iter().flatten().for_each(&mut *f);
            for q in &c.qualifiers {
                if let Qualifier::Call { args, .. } = q {
                    args.iter().flatten().for_each(&mut *f);
                }
            }
        }
        Expr::Ref(r) => {
            for q in &r.qualifiers {
                if let Qualifier::Call { args, .. } = q {
                    args.iter().flatten().for_each(&mut *f);
                }
            }
        }
        Expr::Unary(_, x) | Expr::Percent(x) => f(x),
        Expr::Binary(_, a, b) => {
            f(a);
            f(b);
        }
        Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
    }
}

/// Whether an expression names a cell anywhere in its operands and call arguments (not in the arguments of a qualifier's call). By recursion to
/// [`MAX_DEPTH`], and with a stack of its own below that, as [`reach`] walks.
fn names_a_cell(expr: &Expr) -> bool {
    fn names(e: &Expr, depth: usize) -> bool {
        if depth >= MAX_DEPTH {
            return names_a_cell_by_stack(e);
        }
        match e {
            Expr::Ref(_) => true,
            Expr::Call(c) => c.args.iter().flatten().any(|a| names(a, depth + 1)),
            Expr::Unary(_, x) | Expr::Percent(x) => names(x, depth + 1),
            Expr::Binary(_, a, b) => names(a, depth + 1) || names(b, depth + 1),
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => false,
        }
    }
    names(expr, 0)
}

/// [`names_a_cell`] with a stack on the heap, for the levels of a tree past the recursion.
pub(super) fn names_a_cell_by_stack(expr: &Expr) -> bool {
    let mut stack: Vec<&Expr> = vec![expr];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(_) => return true,
            Expr::Call(c) => stack.extend(c.args.iter().flatten()),
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/calc/src/facts/reach_walk/tests.rs"]
mod tests;
