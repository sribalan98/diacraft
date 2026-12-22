//! What an action formula asks for, found by walking its tree and never by working it out.
//!
//! A formula that asks for code of a file is not run at all, whatever stands beside the call: half of such an item would leave the shape in a state its author never meant. The reasons name
//! the kind of call and quote nothing of the file.

mod runs;

pub(super) use runs::Runs;

use diacraft_formula::{Expr, Formula, Number, Qualifier};
use diacraft_units::Unit;

use super::{Effect, Reason};

/// The functions that run an add-on or speak to one.
const ADD_ONS: [&str; 3] = ["RUNADDON", "RUNADDONWARGS", "QUEUEMARKEREVENT"];
/// The functions that run a macro.
const MACROS: [&str; 2] = ["RUNMACRO", "CALLTHIS"];

/// The other functions that act and that DiaCraft does not run from a menu.
const NOT_FROM_A_MENU: [&str; 10] =
    ["HYPERLINK", "GOTOPAGE", "HELP", "PLAYSOUND", "OPENFILE", "OPENTEXTWIN", "OPENGROUPWIN", "OPENSHEETWIN", "DOOLEVERB", "DEFAULTEVENT"];

/// What the walk met.
#[derive(Default)]
struct Met {
    outside: Option<Reason>,
    unperformed: Option<Reason>,
    sets_cells: bool,
}

impl Met {
    /// Notes a call of `name`; `plain` is its arguments, for a call that no sheet qualifies.
    fn note(&mut self, name: &str, plain: Option<&[Option<Expr>]>) {
        // An earlier release spelled the functions that act with an underscore before the name.
        let modern = name.strip_prefix('_').unwrap_or(name);
        let among = |names: &[&'static str]| names.iter().copied().find(|known| known.eq_ignore_ascii_case(modern));
        if among(&ADD_ONS).is_some() {
            self.outside = Some(Reason::AddOn);
        } else if among(&MACROS).is_some() {
            self.outside.get_or_insert(Reason::Macro);
        } else if let Some(known) = among(&NOT_FROM_A_MENU) {
            self.unperformed.get_or_insert(Reason::NotFromAMenu(known));
        } else if name.eq_ignore_ascii_case("DOCMD") {
            if let Err(reason) = plain.map_or(Err(Reason::CommandNotWrittenOut), command) {
                self.unperformed.get_or_insert(reason);
            }
        } else if name.eq_ignore_ascii_case("SETF") {
            self.sets_cells = true;
        }
    }
}

/// What `formula` does when its item is chosen, or why it cannot be. `nodes` is what the menu may still look at of its formulas: a formula past it is not read to its end and does not run.
pub(super) fn runs(formula: &Formula, nodes: &mut usize) -> Result<Runs, Reason> {
    let Ok(root) = &formula.ast else { return Err(Reason::NoEffect) };
    let met = walk(root, nodes)?;
    if let Some(reason) = met.outside.or(met.unperformed) {
        return Err(reason);
    }
    if met.sets_cells {
        return Ok(Runs::Cells);
    }
    match root {
        Expr::Call(c) if c.is("DOCMD") && c.qualifiers.is_empty() => command(&c.args).map(Runs::Command),
        _ => Err(Reason::NoEffect),
    }
}

/// Every call of the tree, with a stack of its own: those in arguments and operands, and those a reference or a call is qualified by.
fn walk(root: &Expr, nodes: &mut usize) -> Result<Met, Reason> {
    let mut met = Met::default();
    let mut stack: Vec<&Expr> = vec![root];
    while let Some(e) = stack.pop() {
        *nodes = nodes.checked_sub(1).ok_or(Reason::TooLong)?;
        let qualifiers: &[Qualifier] = match e {
            Expr::Unary(_, x) | Expr::Percent(x) => {
                stack.push(x);
                &[]
            }
            Expr::Binary(_, a, b) => {
                stack.extend([&**a, &**b]);
                &[]
            }
            Expr::Ref(r) => &r.qualifiers,
            Expr::Call(c) => {
                met.note(&c.name, c.qualifiers.is_empty().then_some(c.args.as_slice()));
                stack.extend(c.args.iter().flatten());
                &c.qualifiers
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => &[],
        };
        for qualifier in qualifiers {
            if let Qualifier::Call { name, args } = qualifier {
                met.note(name, None);
                stack.extend(args.iter().flatten());
            }
        }
    }
    Ok(met)
}

/// The command of a `DOCMD` with the arguments `args`: the one argument must be a plain whole number, with no unit, that DiaCraft has a command for.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked whole from 0 to u32::MAX")]
fn command(args: &[Option<Expr>]) -> Result<Effect, Reason> {
    let [Some(Expr::Number(Number::Measured { value, unit: Unit::Unitless, power: None }))] = args else {
        return Err(Reason::CommandNotWrittenOut);
    };
    if value.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(value) {
        return Err(Reason::CommandNotWrittenOut);
    }
    let id = *value as u32;
    Effect::of_command_id(id).ok_or(Reason::UnknownCommand(id))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/behavior/actions/formula/tests.rs"]
mod tests;
