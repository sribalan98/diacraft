//! A parsed formula expression.

use std::sync::Arc;

use super::{BinaryOp, Call, Number, Qualifier, Segment, UnaryOp};

/// A parsed formula expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// A number, with its unit if it has one (`12`, `2.54 cm`, `3 IN^2`, `8FT 4IN`).
    Number(Number),
    /// `TRUE` or `FALSE`, in any case.
    Bool(bool),
    /// A string between double quotes. `""` inside one is a quote.
    Str(Arc<str>),
    /// A colour, `#` and six hex digits, red first.
    Color {
        /// Red.
        r: u8,
        /// Green.
        g: u8,
        /// Blue.
        b: u8,
    },
    /// A number followed by a currency code, `12.5USD` or `12.5 USD` (a blank may stand between, and the
    /// tree does not keep one). The parser reads only the 192 codes, in capitals ([`crate::CURRENCIES`]), so a parsed
    /// tree holds one of them; a tree built by hand may hold any text, and then its print does not parse back. `12.5ZZZ` and `12.5eur` are a number
    /// and then a name, which no operator joins. A currency prints with no blank (`12.5EUR`), which reads back as the same tree.
    Currency {
        /// The number, as written.
        value: f64,
        /// The three capital letters of the code.
        code: Arc<str>,
    },
    /// A GUID in braces with no quotes: `{`, eight, four, four, four and twelve hexadecimal digits with hyphens between, `}`.
    /// It is read only as the one argument of `USE`, and it reads as the string it
    /// spells, so this holds that string with its braces, as written. There is no error literal: R55 says an error value
    /// only arises from evaluation, and `REF()` and `NA()` are the calls that make one.
    Guid(Arc<str>),
    /// A reference to a cell, `Width`, `Prop.Cost.Value`, `Sheet.12!PinX`. Names are not looked up.
    Ref(Box<CellRef>),
    /// A call, `IF(a, b, c)`, `_ADD(a, b)`, `Sheet.5!SHEETREF()`: any name followed by an argument list is a call, known or
    /// not.
    Call(Box<Call>),
    /// A unary sign: `-a` and `+a` (rank 2).
    Unary(UnaryOp, Box<Expr>),
    /// A binary operator (`+ - * / ^ &`, the comparisons).
    Binary(BinaryOp, Box<Expr>, Box<Expr>),
    /// `a%` (rank 2). `40%` is `Percent(Number(40))`: the evaluator stores 0.4 with the unit `PER`.
    Percent(Box<Expr>),
}

/// A reference to a cell, `qualifier!Section.Row.Cell`. The parts are kept as written; which sheet, section, row and cell
/// they name is for whoever has the document (`doc`, `calc`).
#[derive(Clone, Debug, PartialEq)]
pub struct CellRef {
    /// The sheet qualifiers before the cell, outermost first: `Pages[Site-2]!Sheet.9!EndY` has two.
    pub qualifiers: Vec<Qualifier>,
    /// The dotted path, at least one segment: `Prop.Cost.Label`, `Char.Size[2]`, `Scratch.B3`, `Geometry2.X4`, `Width`.
    pub path: Vec<Segment>,
}

impl Expr {
    /// The nodes of the tree as `MAX_NODES` and the budget of `parse_with_budget` count them: every expression one, every path
    /// segment one (a call's name is one, and so is a name in a qualifier), and every empty argument slot one. A `TRUE` or a
    /// `FALSE` is one. For a tree this crate parsed it is what the parse used; the walk keeps its own stack and does not recurse,
    /// so a tree of any depth is counted.
    pub fn node_count(&self) -> usize {
        let mut count = 0usize;
        let mut stack: Vec<&Expr> = vec![self];
        while let Some(e) = stack.pop() {
            count = count.saturating_add(1);
            match e {
                Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
                Expr::Binary(_, a, b) => {
                    stack.push(a);
                    stack.push(b);
                }
                Expr::Ref(r) => {
                    count = count.saturating_add(r.path.len());
                    count = count.saturating_add(qualifier_nodes(&r.qualifiers, &mut stack));
                }
                Expr::Call(c) => {
                    // The name is a segment.
                    count = count.saturating_add(1);
                    count = count.saturating_add(qualifier_nodes(&c.qualifiers, &mut stack));
                    count = count.saturating_add(slot_nodes(&c.args, &mut stack));
                }
                Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
            }
        }
        count
    }

    /// Whether a call of `name` (in any letter case) is anywhere in the tree: as the formula itself, inside an argument, an operand, or a call that a reference is
    /// qualified by (`CONTAINERSHEETREF(1)!Width`) and its arguments. The walk keeps its own stack and does not recurse, so a tree of any depth is searched. A name in a
    /// string or a reference is no call.
    pub fn calls(&self, name: &str) -> bool {
        self.calls_any(&[name])
    }

    /// [`Expr::calls`] for any of `names`, in one walk of the tree.
    pub fn calls_any(&self, names: &[&str]) -> bool {
        let mut stack: Vec<&Expr> = vec![self];
        while let Some(e) = stack.pop() {
            match e {
                Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
                Expr::Binary(_, a, b) => {
                    stack.push(a);
                    stack.push(b);
                }
                Expr::Ref(r) => {
                    if qualified_by(&r.qualifiers, names) {
                        return true;
                    }
                    push_qualifier_args(&r.qualifiers, &mut stack);
                }
                Expr::Call(c) => {
                    if names.iter().any(|name| c.is(name)) || qualified_by(&c.qualifiers, names) {
                        return true;
                    }
                    push_qualifier_args(&c.qualifiers, &mut stack);
                    stack.extend(c.args.iter().flatten());
                }
                Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
            }
        }
        false
    }
}

/// Whether one of the calls among some qualifiers is a call of one of `names`, in any letter case.
fn qualified_by(qualifiers: &[Qualifier], names: &[&str]) -> bool {
    qualifiers.iter().any(|q| matches!(q, Qualifier::Call { name, .. } if names.iter().any(|n| name.eq_ignore_ascii_case(n))))
}

/// The argument expressions of the calls among some qualifiers, put on `stack`.
pub fn push_qualifier_args<'a>(qualifiers: &'a [Qualifier], stack: &mut Vec<&'a Expr>) {
    for q in qualifiers {
        if let Qualifier::Call { args, .. } = q {
            stack.extend(args.iter().flatten());
        }
    }
}

/// The nodes of some qualifiers that are not expressions (names, and empty slots), and their argument expressions put on `stack`.
fn qualifier_nodes<'a>(qualifiers: &'a [Qualifier], stack: &mut Vec<&'a Expr>) -> usize {
    qualifiers
        .iter()
        .map(|q| match q {
            Qualifier::Path(segments) => segments.len(),
            Qualifier::Call { args, .. } => 1usize.saturating_add(slot_nodes(args, stack)),
        })
        .fold(0usize, usize::saturating_add)
}

/// The empty slots of an argument list, and its expressions put on `stack`.
fn slot_nodes<'a>(args: &'a [Option<Expr>], stack: &mut Vec<&'a Expr>) -> usize {
    let mut empty = 0usize;
    for arg in args {
        match arg {
            Some(e) => stack.push(e),
            None => empty = empty.saturating_add(1),
        }
    }
    empty
}
