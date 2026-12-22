//! The equations of an enhanced geometry: each `draw:formula` is read once into a
//! program ([`compile`]), translated term by term into the ShapeSheet text of its `User` row, and evaluated once, in dependency order
//! ([`evaluate_all`]). It is written for this reader (`docs/provenance.md` says why not WordCraft's): an explicit stack in the parser, so that a
//! formula of a million opening parentheses is a refusal and not a stack overflow, and counters on equations, steps and operations ([`Work`]).
//!
//! **Errors.** A formula that breaks the syntax, names an equation that is not there, calls a function this module does not know, or nests deeper
//! than [`MOST_NESTING`] is `#NAME?`; a cycle is `#REF!` on each of its members; a division by zero is `#DIV/0!`; any other result that is not a
//! finite number is `#NUM!`. An error reaches every equation that reads the one that has it, as a cell reads an erroring cell. **Cost**: a formula is
//! read once, in time linear in its length; what it compiles to is charged by the caller ([`Compiled::bytes`]) before it reads the next.
mod compiled;
mod eval;
mod func;
mod parse;
mod pending;

use std::collections::HashMap;

use super::geometry::ViewBox;
use crate::read::values;
pub(crate) use compiled::Compiled;
pub(crate) use eval::Eval;
use func::Func;
use pending::Pending;

/// The most equations one shape's geometry holds that are read.
pub(crate) const MOST_EQUATIONS: usize = 10_000;

/// The deepest nesting in one formula's translation: the formula crate's own limit on the text a cell holds (`diacraft_formula::MAX_NESTING`),
/// so that every translation can be parsed back. It is counted on the translation, which nests more than the source does: an `if` becomes
/// `IF((`, a call and a bracket round its condition, so two levels for one of the source's; `logwidth` after a `/` is bracketed and holds a
/// bracket of its own; a sign nests until its operand ends. [`nesting`] counts what the formula crate counts, and [`compile`] refuses a
/// formula whose translation is past it, as it refuses one that breaks the syntax.
pub(crate) const MOST_NESTING: usize = 100;

/// What an expression is read against: the view box, the frame, and the shape's own switches.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Env<'a> {
    pub vb: ViewBox,
    /// `draw:path-stretchpoint-x` and `-y`, 0 when absent.
    pub stretch: (f64, f64),
    /// The frame's width and height in hundredths of a millimetre (`logwidth`, `logheight`).
    pub log: (f64, f64),
    pub has_fill: bool,
    pub has_stroke: bool,
    /// The values of `draw:modifiers`.
    pub mods: &'a [f64],
}

/// The identifiers of a formula that stand for a number of the shape's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Var {
    Left,
    Top,
    Right,
    Bottom,
    Width,
    Height,
    LogWidth,
    LogHeight,
    XStretch,
    YStretch,
    HasFill,
    HasStroke,
    Pi,
}

/// One operation of a program, run on a stack of numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Num(f64),
    /// `$n`: the n-th modifier, 0 when there is none.
    Modifier(u32),
    /// `?name`: the value of the equation at this index.
    Equation(u32),
    Var(Var),
    Neg,
    Add,
    Sub,
    Mul,
    Div,
    Call(Func),
    /// `if`'s test is on the stack: take it, and go to this operation when it is not positive.
    ElseWhenNotPositive(u32),
    /// Go to this operation.
    Jump(u32),
}

/// The work an evaluation did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Work {
    /// Equations evaluated: each once, whatever number of equations and parameters read it.
    pub equations: u64,
    /// Operations run, over all the equations and parameters evaluated.
    pub ops: u64,
    /// Steps of the walk over the equations' dependencies: each dependency looked at, once, and each equation put in a cycle, once. The
    /// walk is linear in the equations and their dependencies whatever shape they make.
    pub steps: u64,
    /// Bytes of expression text compiled: each equation's formula and each parameter's, once.
    pub compiled: u64,
}

/// What stands open while a formula is read: a bracket, or a call and what it has had.
#[derive(Clone, Copy, Debug)]
enum Frame {
    /// A parenthesis, and where the operators on the stack below it end.
    Bracket,
    /// A call of a function of `arity` arguments, `seen` of them finished.
    Call { func: Func, arity: usize, seen: usize },
    /// `if`: the arguments finished, and the operation to patch when the then-branch ends and the else-branch starts.
    If { seen: usize, to_else: usize, to_end: usize },
}

/// The names of a shape's equations, to the index of the first equation of each name.
pub(crate) type ByName<'a> = HashMap<&'a str, u32>;

/// The nesting the formula crate counts in `text`, a ShapeSheet formula written by this reader: each `(` (a bracket, or the arguments of a
/// call) is one level until its `)`, and each sign (a `-` where an operand is expected) is one until its operand ends. The count stops past
/// [`MOST_NESTING`], so a longer text costs no more to count than that and the open brackets are never more than that.
pub(crate) fn nesting(text: &str) -> usize {
    let mut depth = 0usize;
    let mut deepest = 0usize;
    // The signs open now (before their operand), and the signs that were open outside each bracket now open.
    let mut signs = 0usize;
    let mut outer: Vec<usize> = Vec::new();
    // True where an operand is expected: at the start, after an operator, after `(` and after `,`.
    let mut operand = true;
    for b in text.bytes() {
        match b {
            b' ' | b'\t' => {}
            b'(' => {
                outer.push(signs);
                signs = 0;
                depth += 1;
                operand = true;
            }
            b')' => {
                // The signs of the last operand end with it, and so do those that wrapped the bracket, when it closes.
                depth = depth.saturating_sub(signs);
                let wrapping = outer.pop().unwrap_or(0);
                depth = depth.saturating_sub(1 + wrapping);
                signs = 0;
                operand = false;
            }
            b'-' if operand => {
                signs += 1;
                depth += 1;
            }
            b'+' | b'-' | b'*' | b'/' | b'^' | b'&' | b'<' | b'>' | b'=' | b',' => {
                depth = depth.saturating_sub(signs);
                signs = 0;
                operand = true;
            }
            _ => operand = false,
        }
        deepest = deepest.max(depth);
        if deepest > MOST_NESTING {
            break;
        }
    }
    deepest
}

fn is_word_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'.'
}

/// A formula that cannot be read: the program and the text are left empty.
fn broken() -> Compiled {
    Compiled { error: Some("#NAME?"), ..Compiled::default() }
}

/// Reads `source` and translates it in one pass over its bytes, with a stack of its own: `names` gives each `?name` its
/// equation's index and `env` the numbers `left` to `bottom`, `width`, `height` and the stretch points stand for. A formula that cannot be
/// read is [`Compiled::error`].
pub(crate) fn compile(text: &str, names: &ByName<'_>, env: &Env<'_>) -> Compiled {
    let mut p = parse::Parse::new(text);
    while let Some(&b) = p.bytes.get(p.at) {
        if b.is_ascii_whitespace() {
            p.at += 1;
            continue;
        }
        let ok = if p.operand { parse::operand(&mut p, b, names, env) } else { parse::operator(&mut p, b) };
        if !ok {
            return broken();
        }
    }
    parse::finish(&mut p, text)
}

/// Where the number that starts at `at` ends: digits, a fraction, and an exponent with at least one digit.
fn number_end(bytes: &[u8], at: usize) -> usize {
    let digits = |from: usize| bytes.get(from..).map_or(0, |r| r.iter().take_while(|d| d.is_ascii_digit()).count());
    let mut i = at + digits(at);
    if bytes.get(i) == Some(&b'.') {
        i += 1 + digits(i + 1);
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(i + 1), Some(b'+' | b'-')));
        let exponent = digits(i + 1 + sign);
        if exponent > 0 {
            i += 1 + sign + exponent;
        }
    }
    i
}

/// An identifier that stands for a number: its operation, its translation (the numbers of the view box and the stretch points written
/// out), and whether the translation is more than one term (a product), which a divisor is put in brackets for.
fn variable(word: &str, env: &Env<'_>) -> Option<(Op, String, bool)> {
    let vb = &env.vb;
    let n = |v: f64| values::cells::number(v).text().to_owned();
    let (var, text, compound) = match word {
        "pi" => (Var::Pi, "PI()".to_owned(), false),
        "left" => (Var::Left, n(vb.left), false),
        "top" => (Var::Top, n(vb.top), false),
        "right" => (Var::Right, n(vb.left + vb.width), false),
        "bottom" => (Var::Bottom, n(vb.top + vb.height), false),
        "width" => (Var::Width, n(vb.width), false),
        "height" => (Var::Height, n(vb.height), false),
        "logwidth" => (Var::LogWidth, "Width/(1 in)*2540".to_owned(), true),
        "logheight" => (Var::LogHeight, "Height/(1 in)*2540".to_owned(), true),
        "xstretch" => (Var::XStretch, n(env.stretch.0), false),
        "ystretch" => (Var::YStretch, n(env.stretch.1), false),
        "hasfill" => (Var::HasFill, "IF(FillPattern=0,0,1)".to_owned(), false),
        "hasstroke" => (Var::HasStroke, "IF(LinePattern=0,0,1)".to_owned(), false),
        _ => return None,
    };
    Some((Op::Var(var), text, compound))
}

/// The values of every equation, in `compiled` order, each worked out once in dependency order. This is Tarjan's walk for strongly connected
/// components, made with stacks of its own: it finds the components in the order a component's dependencies come before it, so each equation
/// is run when every equation it names has its value, and an equation that is on a cycle (a component of more than one equation, or one that
/// names itself) is `#REF!` and is not run. An equation that reads one has the error too. Each equation and each dependency is looked at once,
/// whatever the shape the dependencies make: `work` counts them ([`Work::steps`]), each equation once ([`Work::equations`]) and each operation
/// run.
pub(crate) fn evaluate_all(compiled: &[Compiled], env: &Env<'_>, work: &mut Work) -> Vec<Eval> {
    const NONE: usize = usize::MAX;
    let n = compiled.len();
    let mut values = vec![Eval::ZERO; n];
    // The order each equation was first reached in, the lowest order reachable from it, and whether it is waiting for its component.
    let mut order = vec![NONE; n];
    let mut low = vec![0usize; n];
    let mut waiting = vec![false; n];
    let mut component: Vec<usize> = Vec::new();
    // The equations on the walk's way down, each with the next of its dependencies to look at.
    let mut walk: Vec<(usize, usize)> = Vec::new();
    let mut next = 0usize;
    for start in 0..n {
        if order.get(start) != Some(&NONE) {
            continue;
        }
        reach(start, &mut next, &mut order, &mut low, &mut waiting, &mut component, &mut walk);
        while let Some(&(at, cursor)) = walk.last() {
            let deps = compiled.get(at).map_or(&[][..], |c| c.deps.as_slice());
            if let Some(&dep) = deps.get(cursor) {
                if let Some(top) = walk.last_mut() {
                    top.1 += 1;
                }
                work.steps = work.steps.saturating_add(1);
                let dep = dep as usize;
                match order.get(dep).copied() {
                    Some(NONE) => reach(dep, &mut next, &mut order, &mut low, &mut waiting, &mut component, &mut walk),
                    Some(reached) if waiting.get(dep) == Some(&true) => {
                        if let Some(l) = low.get_mut(at) {
                            *l = (*l).min(reached);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            walk.pop();
            let (mine, first) = (low.get(at).copied().unwrap_or(0), order.get(at).copied().unwrap_or(0));
            if let Some(&(parent, _)) = walk.last()
                && let Some(l) = low.get_mut(parent)
            {
                *l = (*l).min(mine);
            }
            if mine != first {
                continue;
            }
            // `at` is the root of a component: its members are on the component stack down to it.
            let mut members: Vec<usize> = Vec::new();
            while let Some(member) = component.pop() {
                if let Some(w) = waiting.get_mut(member) {
                    *w = false;
                }
                members.push(member);
                if member == at {
                    break;
                }
            }
            let cyclic = members.len() > 1 || deps.iter().any(|d| *d as usize == at);
            work.steps = work.steps.saturating_add(deps.len() as u64);
            for member in members {
                work.equations = work.equations.saturating_add(1);
                work.steps = work.steps.saturating_add(1);
                let value = match compiled.get(member) {
                    Some(_) if cyclic => Eval::failed("#REF!"),
                    Some(c) => c.run(env, &values, work),
                    None => Eval::ZERO,
                };
                if let Some(slot) = values.get_mut(member) {
                    *slot = value;
                }
            }
        }
    }
    values
}

/// Tarjan's step on first reaching equation `at`: it gets the next order, goes on the component stack and on the walk.
fn reach(
    at: usize,
    next: &mut usize,
    order: &mut [usize],
    low: &mut [usize],
    waiting: &mut [bool],
    component: &mut Vec<usize>,
    walk: &mut Vec<(usize, usize)>,
) {
    if let (Some(o), Some(l), Some(w)) = (order.get_mut(at), low.get_mut(at), waiting.get_mut(at)) {
        *o = *next;
        *l = *next;
        *w = true;
    }
    *next += 1;
    component.push(at);
    walk.push((at, 0));
}

/// The value of a formula that names equations whose values are known (a path parameter, a handle's position).
pub(crate) fn evaluate_one(formula: &Compiled, env: &Env<'_>, values: &[Eval], work: &mut Work) -> Eval {
    formula.run(env, values, work)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/equations/tests.rs"]
mod tests;
