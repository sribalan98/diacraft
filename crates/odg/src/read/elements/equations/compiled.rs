//! A formula read: the operations, the equations it names, and its translation.

use super::Func;
use crate::read::elements::equations::Env;
use crate::read::elements::equations::Eval;
use crate::read::elements::equations::Op;
use crate::read::elements::equations::Var;
use crate::read::elements::equations::Work;

/// A formula read: the operations, the equations it names, and its translation.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Compiled {
    pub(super) ops: Vec<Op>,
    /// The equations it names, in the order it names them (a name more than once is more than once).
    pub deps: Vec<u32>,
    /// The modifiers it names (`$n`), in the order it names them.
    pub mods: Vec<u32>,
    /// The ShapeSheet text of the formula, empty when the formula is in error.
    pub text: String,
    /// The error a formula that cannot be read is: `#NAME?`.
    pub error: Option<&'static str>,
    /// Whether the formula is one number written out (`5400`, `-2700`, `0.5`): such a parameter is a plain number in a cell, not a formula.
    pub plain: Option<f64>,
}

struct Machine {
    stack: Vec<f64>,
    at: usize,
}

impl Compiled {
    /// The bytes of memory this formula holds while it is kept: its operations, the names it reads, and its translation. The caller charges
    /// them before it reads the next formula, so that the formulas of a shape that are held together are charged together.
    pub(crate) fn bytes(&self) -> usize {
        use std::mem::size_of;
        size_of::<Compiled>()
            .saturating_add(self.ops.capacity().saturating_mul(size_of::<Op>()))
            .saturating_add(self.deps.capacity().saturating_add(self.mods.capacity()).saturating_mul(size_of::<u32>()))
            .saturating_add(self.text.capacity())
    }

    /// Runs the program against the values of the equations it names (`values`, by index) and `env`. Each operation run is counted in
    /// `work`. An equation it names that has an error is the error.
    pub(crate) fn run(&self, env: &Env<'_>, values: &[Eval], work: &mut Work) -> Eval {
        if let Some(error) = self.error {
            return Eval::failed(error);
        }
        let mut machine = Machine { stack: Vec::with_capacity(8), at: 0 };
        // `if` skips the branch not taken, so an operation of it is not run; a jump only goes forward, so every operation runs at most once.
        while let Some(op) = self.ops.get(machine.at).copied() {
            work.ops = work.ops.saturating_add(1);
            machine.at += 1;
            let value = match op {
                Op::Num(_) | Op::Modifier(_) | Op::Equation(_) | Op::Var(_) | Op::Neg => match stack_op(&mut machine, op, env, values) {
                    Ok(value) => value,
                    Err(error) => return error,
                },
                Op::Add | Op::Sub | Op::Mul | Op::Div => match arithmetic(&mut machine, op) {
                    Ok(value) => value,
                    Err(error) => return error,
                },
                Op::Call(func) => match function(&mut machine, func) {
                    Ok(value) => value,
                    Err(error) => return error,
                },
                Op::ElseWhenNotPositive(_) | Op::Jump(_) => {
                    if let Err(error) = jump(&mut machine, op) {
                        return error;
                    }
                    continue;
                }
            };
            if !value.is_finite() {
                return Eval::failed("#NUM!");
            }
            machine.stack.push(value);
        }
        match (machine.stack.pop(), machine.stack.is_empty()) {
            (Some(value), true) => Eval::number(value),
            _ => Eval::failed("#NAME?"),
        }
    }
}

fn stack_op(machine: &mut Machine, op: Op, env: &Env<'_>, values: &[Eval]) -> Result<f64, Eval> {
    match op {
        Op::Num(n) => Ok(n),
        Op::Modifier(n) => Ok(env.mods.get(n as usize).copied().unwrap_or(0.0)),
        Op::Equation(i) => match values.get(i as usize) {
            Some(Eval { error: Some(error), .. }) => Err(Eval::failed(error)),
            Some(Eval { value, .. }) => Ok(*value),
            None => Err(Eval::failed("#REF!")),
        },
        Op::Var(var) => Ok(match var {
            Var::Left => env.vb.left,
            Var::Top => env.vb.top,
            Var::Right => env.vb.left + env.vb.width,
            Var::Bottom => env.vb.top + env.vb.height,
            Var::Width => env.vb.width,
            Var::Height => env.vb.height,
            Var::LogWidth => env.log.0,
            Var::LogHeight => env.log.1,
            Var::XStretch => env.stretch.0,
            Var::YStretch => env.stretch.1,
            Var::HasFill => f64::from(u8::from(env.has_fill)),
            Var::HasStroke => f64::from(u8::from(env.has_stroke)),
            Var::Pi => std::f64::consts::PI,
        }),
        Op::Neg => {
            let Some(a) = machine.stack.pop() else { return Err(Eval::failed("#NAME?")) };
            Ok(-a)
        }
        _ => Err(Eval::failed("#NAME?")),
    }
}

fn arithmetic(machine: &mut Machine, op: Op) -> Result<f64, Eval> {
    match op {
        Op::Add | Op::Sub | Op::Mul | Op::Div => {
            let (Some(b), Some(a)) = (machine.stack.pop(), machine.stack.pop()) else {
                return Err(Eval::failed("#NAME?"));
            };
            match op {
                Op::Add => Ok(a + b),
                Op::Sub => Ok(a - b),
                Op::Mul => Ok(a * b),
                _ => {
                    if b == 0.0 {
                        return Err(Eval::failed("#DIV/0!"));
                    }
                    Ok(a / b)
                }
            }
        }
        _ => Err(Eval::failed("#NAME?")),
    }
}

fn function(machine: &mut Machine, func: Func) -> Result<f64, Eval> {
    match func {
        Func::Abs | Func::Sqrt | Func::Sin | Func::Cos | Func::Tan | Func::Atan => {
            let Some(a) = machine.stack.pop() else { return Err(Eval::failed("#NAME?")) };
            match func {
                Func::Abs => Ok(a.abs()),
                Func::Sqrt => {
                    if a < 0.0 {
                        return Err(Eval::failed("#NUM!"));
                    }
                    Ok(a.sqrt())
                }
                Func::Sin => Ok(a.sin()),
                Func::Cos => Ok(a.cos()),
                Func::Tan => Ok(a.tan()),
                _ => Ok(a.atan()),
            }
        }
        Func::Min | Func::Max | Func::Atan2 => {
            let (Some(b), Some(a)) = (machine.stack.pop(), machine.stack.pop()) else {
                return Err(Eval::failed("#NAME?"));
            };
            match func {
                Func::Min => Ok(a.min(b)),
                Func::Max => Ok(a.max(b)),
                _ => Ok(a.atan2(b)),
            }
        }
    }
}

fn jump(machine: &mut Machine, op: Op) -> Result<(), Eval> {
    match op {
        Op::ElseWhenNotPositive(to) => {
            let Some(test) = machine.stack.pop() else { return Err(Eval::failed("#NAME?")) };
            if test <= 0.0 {
                machine.at = to as usize;
            }
            Ok(())
        }
        Op::Jump(to) => {
            machine.at = to as usize;
            Ok(())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/equations/compiled/tests.rs"]
mod tests;
