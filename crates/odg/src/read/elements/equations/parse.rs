//! The parser state and phases of compiling one equation: operand, operator and finish.

use super::Func;
use super::{ByName, Compiled, Env, Frame, MOST_NESTING, Op, Pending, broken, is_word, is_word_start, nesting, number_end, variable};

pub(super) struct Parse<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) at: usize,
    pub(super) operand: bool,
    stack: Vec<Pending>,
    frames: Vec<Frame>,
    after_slash: bool,
    out: Compiled,
    shown: String,
}

impl<'a> Parse<'a> {
    pub(super) fn new(text: &'a str) -> Parse<'a> {
        Parse {
            bytes: text.as_bytes(),
            at: 0,
            operand: true,
            stack: Vec::new(),
            frames: Vec::new(),
            after_slash: false,
            out: Compiled::default(),
            shown: String::with_capacity(text.len() + text.len() / 4),
        }
    }
}

fn flush(stack: &mut Vec<Pending>, ops: &mut Vec<Op>, down_to: u8) {
    while let Some(top) = stack.last().copied() {
        if top.power() < down_to || top == Pending::Mark {
            break;
        }
        stack.pop();
        if let Some(op) = top.op() {
            ops.push(op);
        }
    }
}

pub(super) fn operand(p: &mut Parse<'_>, b: u8, names: &ByName<'_>, env: &Env<'_>) -> bool {
    match b {
        b'-' | b'+' => {
            p.at += 1;
            if b == b'-' {
                p.stack.push(Pending::Neg);
                p.shown.push('-');
            }
            true
        }
        b'(' => {
            p.at += 1;
            if p.frames.len() >= MOST_NESTING {
                return false;
            }
            p.frames.push(Frame::Bracket);
            p.stack.push(Pending::Mark);
            p.shown.push('(');
            p.after_slash = false;
            true
        }
        b'$' => modifier(p),
        b'?' => equation_name(p, names),
        b'0'..=b'9' | b'.' => number(p),
        c if is_word_start(c) => word(p, env),
        _ => false,
    }
}

fn modifier(p: &mut Parse<'_>) -> bool {
    let digits = p.bytes.get(p.at + 1..).map_or(0, |r| r.iter().take_while(|d| d.is_ascii_digit()).count());
    let Some(n) = p.bytes.get(p.at + 1..p.at + 1 + digits).and_then(|d| std::str::from_utf8(d).ok()).and_then(|d| d.parse::<u32>().ok()) else {
        return false;
    };
    p.at += 1 + digits;
    p.out.ops.push(Op::Modifier(n));
    p.out.mods.push(n);
    p.shown.push_str("User.ODFMod");
    p.shown.push_str(&n.to_string());
    p.operand = false;
    p.after_slash = false;
    true
}

fn equation_name(p: &mut Parse<'_>, names: &ByName<'_>) -> bool {
    let len = p.bytes.get(p.at + 1..).map_or(0, |r| r.iter().take_while(|c| is_word(**c)).count());
    let Some(name) = p.bytes.get(p.at + 1..p.at + 1 + len).and_then(|s| std::str::from_utf8(s).ok()).filter(|n| !n.is_empty()) else {
        return false;
    };
    let Some(&index) = names.get(name) else { return false };
    p.at += 1 + len;
    p.out.ops.push(Op::Equation(index));
    p.out.deps.push(index);
    p.shown.push_str("User.ODFEq");
    p.shown.push_str(&index.to_string());
    p.operand = false;
    p.after_slash = false;
    true
}

fn number(p: &mut Parse<'_>) -> bool {
    let end = number_end(p.bytes, p.at);
    let Some(literal) = p.bytes.get(p.at..end).and_then(|s| std::str::from_utf8(s).ok()) else { return false };
    let Some(n) = literal.parse::<f64>().ok().filter(|n| n.is_finite()) else { return false };
    p.out.ops.push(Op::Num(n));
    // The digits as written, when they are plain; any other form (`.5`, `1e2`) as the number's own decimal.
    if literal.bytes().all(|d| d.is_ascii_digit() || d == b'.') && !literal.starts_with('.') && !literal.ends_with('.') {
        p.shown.push_str(literal);
    } else {
        p.shown.push_str(&n.to_string());
    }
    p.at = end;
    p.operand = false;
    p.after_slash = false;
    true
}

fn word(p: &mut Parse<'_>, env: &Env<'_>) -> bool {
    let len = p.bytes.get(p.at..).map_or(0, |r| r.iter().take_while(|c| is_word(**c)).count());
    let Some(word) = p.bytes.get(p.at..p.at + len).and_then(|s| std::str::from_utf8(s).ok()) else { return false };
    p.at += len;
    let next = p.bytes.get(p.at..).and_then(|r| r.iter().find(|c| !c.is_ascii_whitespace())).copied();
    if next == Some(b'(') {
        // A call: `(` follows, maybe after white space.
        while p.bytes.get(p.at).is_some_and(u8::is_ascii_whitespace) {
            p.at += 1;
        }
        p.at += 1;
        if p.frames.len() >= MOST_NESTING {
            return false;
        }
        if word == "if" {
            p.frames.push(Frame::If { seen: 0, to_else: usize::MAX, to_end: usize::MAX });
            p.shown.push_str("IF((");
        } else {
            let Some((func, arity)) = Func::of(word) else { return false };
            p.frames.push(Frame::Call { func, arity, seen: 0 });
            p.shown.push_str(func.shown());
            p.shown.push('(');
        }
        p.stack.push(Pending::Mark);
        p.after_slash = false;
        return true;
    }
    let Some((op, translation, compound)) = variable(word, env) else { return false };
    p.out.ops.push(op);
    if compound && p.after_slash {
        p.shown.push('(');
        p.shown.push_str(&translation);
        p.shown.push(')');
    } else {
        p.shown.push_str(&translation);
    }
    p.operand = false;
    p.after_slash = false;
    true
}

pub(super) fn operator(p: &mut Parse<'_>, b: u8) -> bool {
    match b {
        b'+' | b'-' | b'*' | b'/' => {
            p.at += 1;
            let incoming = match b {
                b'+' => Pending::Add,
                b'-' => Pending::Sub,
                b'*' => Pending::Mul,
                _ => Pending::Div,
            };
            // Left to right: an operator of the same or higher power on the stack is done first.
            flush(&mut p.stack, &mut p.out.ops, incoming.power());
            p.stack.push(incoming);
            p.shown.push(b as char);
            p.after_slash = b == b'/';
            p.operand = true;
            true
        }
        b',' => comma(p),
        b')' => close(p),
        _ => false,
    }
}

fn comma(p: &mut Parse<'_>) -> bool {
    p.at += 1;
    flush(&mut p.stack, &mut p.out.ops, 1);
    match p.frames.last_mut() {
        Some(Frame::Call { arity, seen, .. }) => {
            *seen += 1;
            if *seen >= *arity {
                return false;
            }
        }
        Some(Frame::If { seen, to_else, to_end }) => {
            *seen += 1;
            match *seen {
                1 => {
                    *to_else = p.out.ops.len();
                    p.out.ops.push(Op::ElseWhenNotPositive(0));
                    p.shown.push_str(")>0");
                }
                2 => {
                    *to_end = p.out.ops.len();
                    p.out.ops.push(Op::Jump(0));
                    // The else-branch starts here.
                    let here = u32::try_from(p.out.ops.len()).unwrap_or(u32::MAX);
                    if let Some(op) = p.out.ops.get_mut(*to_else) {
                        *op = Op::ElseWhenNotPositive(here);
                    }
                }
                _ => return false,
            }
        }
        _ => return false,
    }
    p.shown.push(',');
    p.after_slash = false;
    p.operand = true;
    true
}

fn close(p: &mut Parse<'_>) -> bool {
    p.at += 1;
    flush(&mut p.stack, &mut p.out.ops, 1);
    // The mark of the frame being closed.
    if p.stack.pop() != Some(Pending::Mark) {
        return false;
    }
    match p.frames.pop() {
        Some(Frame::Bracket) => {}
        Some(Frame::Call { func, arity, seen }) => {
            if seen + 1 != arity {
                return false;
            }
            p.out.ops.push(Op::Call(func));
        }
        Some(Frame::If { seen, to_end, .. }) => {
            if seen != 2 {
                return false;
            }
            let here = u32::try_from(p.out.ops.len()).unwrap_or(u32::MAX);
            if let Some(op) = p.out.ops.get_mut(to_end) {
                *op = Op::Jump(here);
            }
        }
        None => return false,
    }
    p.shown.push(')');
    p.after_slash = false;
    true
}

pub(super) fn finish(p: &mut Parse<'_>, text: &str) -> Compiled {
    if p.operand || !p.frames.is_empty() {
        return broken();
    }
    flush(&mut p.stack, &mut p.out.ops, 1);
    if !p.stack.is_empty() {
        return broken();
    }
    // The translation nests more than the source (see `MOST_NESTING`): a formula the formula crate would not read back is not written.
    if nesting(&p.shown) > MOST_NESTING {
        return broken();
    }
    p.out.plain = text.trim().parse::<f64>().ok().filter(|n| n.is_finite());
    p.out.text = std::mem::take(&mut p.shown);
    std::mem::take(&mut p.out)
}
