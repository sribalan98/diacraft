//! The rules of an icon set as the formulas that hold them:
//! no row names an operator, so the rules are the IF chain of `visDGCalloutIconNumber` on a definition's member and `msvCalloutIconNumber` on a
//! page's.
//!
//! * A definition's member holds a `User` row `visDGField`*n* for each constant operand of the rules in use (each value once,
//!   numbers by value, then texts, letter case not told apart), the field's own row, and an IF for each rule in order that compares the field's row
//!   with the operand rows and gives the rule's number less one, the innermost else -1.
//! * A page's member holds the same chain over its own `visDGField` row, the operands as constants.
//! * A formula is read only as a chain of at most 64 IFs of the first form's tests over rows of the member, its values
//!   whole numbers 0 to 4 each once, ending in a number.

mod refer;

pub(super) use refer::{Refer, Used, master_formula};

use diacraft_doc::{Cell, FormulaSlot, RowKey, SectionKey, Sheet, Value};
use diacraft_formula::{BinaryOp, Call, Expr, Number, UnaryOp};
use diacraft_units::Unit;

use super::definition::{MAX_VALUE_CHARS, Operand, OperandKind, Operator, RULES, Rule};
use super::saved::{cut, string};
use crate::stencil::number_text;

/// The row of a definition's member that holds the number of the icon shown.
pub(super) const NUMBER_ROW: &str = "visDGCalloutIconNumber";
/// What `Prompt` of an operand's row says for an operand left empty.
const BLANK: &str = "blank";
/// The most IFs of a formula that is read.
const MAX_IFS: usize = 64;

// ---- reading the chain --------------------------------------------------------------------------------------------------------

/// What a test of the chain compares the field with: a row of the member, or a number or a text written in the formula.
enum Slot<'a> {
    Row(&'a str),
    Number(f64),
    Text(&'a str),
}

/// One test of the chain read: the rule's operator, the field's row, and what its operands are.
struct Test<'a> {
    operator: Operator,
    field: &'a str,
    first: Slot<'a>,
    second: Option<Slot<'a>>,
}

/// What a chain holds: the rules by their numbers, and the row of the field they compare.
pub(super) struct Chain {
    pub rules: Vec<Rule>,
    pub field_row: Option<String>,
}

// ---- the formula of a page's member -------------------------------------------------------------------------------------------

/// What a page member's field row holds, which decides how the rules compare it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// A number, a currency or a duration: the order operators work.
    Number,
    /// A date: its day is compared, and one never set is no day.
    Date,
    /// A text, a list or a truth: only equals, does not equal, contains and does not contain hold.
    Text,
    /// An expression, whose value may be either: told when the formula is worked out.
    Dynamic,
}

/// What a rule compares the field with, as the member's formula holds it.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Arg {
    /// The operand is none, or cannot be read: the rule holds nothing.
    Missing,
    /// A number, as typed.
    Num(String),
    /// A text, as typed.
    Text(String),
    /// A date: its serial, and as typed.
    Day(f64, String),
    /// A cell of the host that works out an expression or another field.
    Cell(String),
}

/// One used rule of a page member's formula.
pub(super) struct PageRule {
    pub value: usize,
    pub operator: Operator,
    pub first: Arg,
    pub second: Arg,
}

impl Arg {
    /// The operand as the text a text comparison and a search use.
    fn words(&self) -> Option<String> {
        match self {
            Arg::Missing => None,
            Arg::Num(text) | Arg::Text(text) | Arg::Day(_, text) => Some(words(text)),
            Arg::Cell(refer) => Some(refer.clone()),
        }
    }

    /// The operand as a number in a formula, and whether it is a day.
    fn number(&self) -> Option<(String, bool)> {
        match self {
            Arg::Num(text) => Some((text.clone(), false)),
            Arg::Day(serial, _) => Some((number_text(*serial), true)),
            Arg::Cell(refer) => Some((refer.clone(), false)),
            Arg::Missing | Arg::Text(_) => None,
        }
    }

    fn is_cell(&self) -> bool {
        matches!(self, Arg::Cell(_))
    }
}

/// A text as a formula holds it: in quotes, a quote doubled.
pub(super) fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

fn number_of(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Number(Number::Measured { value, unit: Unit::Unitless, power: None }) => Some(*value),
        Expr::Unary(UnaryOp::Minus, inner) => match &**inner {
            Expr::Number(Number::Measured { value, unit: Unit::Unitless, power: None }) => Some(-*value),
            _ => None,
        },
        _ => None,
    }
}

/// The number a text writes as a plain literal of a formula (no unit, no space), and so is compared as a number.
pub(super) fn literal(text: &str) -> Option<f64> {
    if text.is_empty() || text.trim() != text {
        return None;
    }
    diacraft_formula::parse(text).ast.ok().and_then(|expr| number_of(&expr)).filter(|n| n.is_finite())
}

// ---- the operand rows ---------------------------------------------------------------------------------------------------------

/// What the `Value` cell of an operand's row holds: a number as it is, a text as a quoted formula; an expression, a field's label and a blank as text, told by the row's `Prompt`.
pub(super) fn operand_cell(operand: Option<&Operand>) -> Cell {
    let Some(operand) = operand else { return string("") };
    let text = operand.text.as_str();
    match (operand.kind, literal(text)) {
        (OperandKind::Value, Some(n)) if number_text(n) == text => Cell::constant(Value::from_text(text)),
        (OperandKind::Value, Some(n)) => Cell::with_formula(text, Some(Value::from_text(&number_text(n)))),
        (OperandKind::Value | OperandKind::Date, _) => Cell::with_formula(&quoted(text), Some(Value::from_text(text))).with_unit("STR"),
        (OperandKind::Expression | OperandKind::Field, _) => string(text),
    }
}

/// What the `Prompt` of an operand's row says: its kind where it is not a plain value, `blank` for none.
pub(super) fn operand_prompt(operand: Option<&Operand>) -> &'static str {
    match operand.map(|o| o.kind) {
        None => BLANK,
        Some(OperandKind::Value) => "",
        Some(kind) => kind.word(),
    }
}

/// Whether an operand is compared as a number in a rule's test: a value that is a plain number.
pub(super) fn is_numeric(operand: Option<&Operand>) -> bool {
    operand.is_some_and(|o| o.kind == OperandKind::Value && literal(&o.text).is_some())
}

/// The operand the row `name` of the sheet of a member holds: `None` where there is no such row, `Some(None)` for an operand left empty.
pub(super) fn operand_in(sheet: &Sheet, name: &str) -> Option<Option<Operand>> {
    let row = sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(name))?;
    if row.del {
        return None;
    }
    let cell = row.cells.get("Value")?;
    let prompt = row.cells.get("Prompt").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
    if prompt == BLANK {
        return Some(None);
    }
    let mut kind = OperandKind::parse(prompt).unwrap_or(OperandKind::Value);
    let text = match &cell.formula {
        FormulaSlot::Local(f) => match &f.ast {
            Ok(Expr::Str(s)) => s.to_string(),
            Ok(expr) if number_of(expr).is_some() => f.source.trim().to_owned(),
            _ => {
                // A formula that works something out is an expression.
                if kind == OperandKind::Value {
                    kind = OperandKind::Expression;
                }
                f.source.to_string()
            }
        },
        _ => cell.value.as_ref().map_or_else(String::new, |v| v.text().to_owned()),
    };
    Some(Some(Operand { kind, text: cut(&text, MAX_VALUE_CHARS) }))
}

/// The name of a `User` row an expression refers to: `User.name` or `User.name.Value`, with no qualifier before it.
fn row_name(expr: &Expr) -> Option<&str> {
    let Expr::Ref(reference) = expr else { return None };
    if !reference.qualifiers.is_empty() || reference.path.iter().any(|s| s.index.is_some()) {
        return None;
    }
    let mut names = reference.path.iter().map(|s| &*s.name);
    let (section, row) = (names.next()?, names.next()?);
    let cell_ok = names.next().is_none_or(|c| c.eq_ignore_ascii_case("Value")) && names.next().is_none();
    (section.eq_ignore_ascii_case("User") && cell_ok).then_some(row)
}

/// An operand of a test: a row of the member, or a number or a text written in the formula.
fn slot_of(expr: &Expr) -> Option<Slot<'_>> {
    if let Some(row) = row_name(expr) {
        return Some(Slot::Row(row));
    }
    if let Some(n) = number_of(expr) {
        return Some(Slot::Number(n));
    }
    match expr {
        Expr::Str(text) => Some(Slot::Text(text)),
        _ => None,
    }
}

/// `left op right`: the field's row on the left, an operand on the right.
fn compare(expr: &Expr) -> Option<(BinaryOp, &str, Slot<'_>)> {
    let Expr::Binary(op, left, right) = expr else { return None };
    Some((*op, row_name(left)?, slot_of(right)?))
}

fn strsame_args(call: &Call) -> Option<(&str, Slot<'_>)> {
    if !call.is("STRSAME") || !call.qualifiers.is_empty() {
        return None;
    }
    match call.args.as_slice() {
        [Some(field), Some(operand)] => Some((row_name(field)?, slot_of(operand)?)),
        _ => None,
    }
}

/// `ISERRVALUE(FIND(operand, field))`, or the same with ISERROR: the operand is not in the field (FIND gives `#VALUE!` where it finds nothing), as (field, operand).
fn missing(call: &Call) -> Option<(&str, Slot<'_>)> {
    if !(call.is("ISERRVALUE") || call.is("ISERROR")) || !call.qualifiers.is_empty() {
        return None;
    }
    let [Some(Expr::Call(find))] = call.args.as_slice() else { return None };
    let [Some(operand), Some(field)] = find.args.as_slice() else { return None };
    if !find.is("FIND") || !find.qualifiers.is_empty() {
        return None;
    }
    Some((row_name(field)?, slot_of(operand)?))
}

/// The two comparisons of a between or a not between: the field with the first operand, and with the second.
fn two_compares(args: &[Option<Expr>], low: BinaryOp, high: BinaryOp) -> Option<(&str, Slot<'_>, Slot<'_>)> {
    let [Some(first), Some(second)] = args else { return None };
    let ((op_a, field_a, a), (op_b, field_b, b)) = (compare(first)?, compare(second)?);
    (op_a == low && op_b == high && field_a == field_b).then_some((field_a, a, b))
}

/// The call forms of a test: STRSAME, NOT around it, ISERRVALUE of FIND (and NOT around it), AND and OR.
fn call_test(call: &Call) -> Option<Test<'_>> {
    if !call.qualifiers.is_empty() {
        return None;
    }
    if call.is("STRSAME") {
        let (field, first) = strsame_args(call)?;
        return Some(Test { operator: Operator::Equals, field, first, second: None });
    }
    if let Some((field, first)) = missing(call) {
        return Some(Test { operator: Operator::DoesNotContain, field, first, second: None });
    }
    if call.is("NOT") {
        let [Some(Expr::Call(inner))] = call.args.as_slice() else { return None };
        if let Some((field, first)) = missing(inner) {
            return Some(Test { operator: Operator::Contains, field, first, second: None });
        }
        let (field, first) = strsame_args(inner)?;
        return Some(Test { operator: Operator::DoesNotEqual, field, first, second: None });
    }
    let (operator, low, high) = if call.is("AND") {
        (Operator::Between, BinaryOp::Ge, BinaryOp::Le)
    } else if call.is("OR") {
        (Operator::NotBetween, BinaryOp::Lt, BinaryOp::Gt)
    } else {
        return None;
    };
    let (field, first, second) = two_compares(&call.args, low, high)?;
    Some(Test { operator, field, first, second: Some(second) })
}

/// The test an IF's condition is, if it is one of the first form's.
fn test_of(expr: &Expr) -> Option<Test<'_>> {
    match expr {
        Expr::Call(call) => call_test(call),
        Expr::Binary(..) => {
            let (op, field, first) = compare(expr)?;
            let operator = match op {
                BinaryOp::Eq => Operator::Equals,
                BinaryOp::Ne => Operator::DoesNotEqual,
                BinaryOp::Gt => Operator::GreaterThan,
                BinaryOp::Ge => Operator::GreaterThanOrEqualTo,
                BinaryOp::Lt => Operator::LessThan,
                BinaryOp::Le => Operator::LessThanOrEqualTo,
                _ => return None,
            };
            Some(Test { operator, field, first, second: None })
        }
        _ => None,
    }
}

/// The icon number an IF gives: a whole number 0 to 4.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "RULES is 5, and the icon number is checked whole from 0 to 4"
)]
fn icon_number(expr: &Expr) -> Option<usize> {
    let n = number_of(expr).filter(|n| n.fract() == 0.0 && (0.0..RULES as f64).contains(n))?;
    Some(n as usize)
}

/// The operand a slot of a test is: the one the row holds, or the number or text written in the formula.
fn operand_of(slot: &Slot<'_>, operand: &impl Fn(&str) -> Option<Option<Operand>>) -> Option<Option<Operand>> {
    match slot {
        Slot::Row(name) => operand(name),
        Slot::Number(n) => Some(Some(Operand { kind: OperandKind::Value, text: number_text(*n) })),
        Slot::Text(text) => Some(Some(Operand { kind: OperandKind::Value, text: cut(text, MAX_VALUE_CHARS) })),
    }
}

/// The rules of the formula `expr`, with each operand taken from its row by `operand`; `None` where the formula is not one DiaCraft reads whole.
pub(super) fn read(expr: &Expr, operand: impl Fn(&str) -> Option<Option<Operand>>) -> Option<Chain> {
    let mut rules: Vec<Rule> = vec![Rule::default(); RULES];
    let mut seen = [false; RULES];
    let mut field_row: Option<&str> = None;
    let mut at = expr;
    let mut ifs = 0_usize;
    while let Expr::Call(call) = at {
        let [Some(test), Some(value), Some(rest)] = call.args.as_slice() else { return None };
        if !call.is("IF") || !call.qualifiers.is_empty() {
            return None;
        }
        ifs += 1;
        if ifs > MAX_IFS {
            return None;
        }
        let test = test_of(test)?;
        let number = icon_number(value)?;
        if field_row.is_some_and(|f| f != test.field) || seen.get(number).copied() != Some(false) {
            return None;
        }
        field_row = Some(test.field);
        let first = operand_of(&test.first, &operand)?;
        let second = match &test.second {
            Some(slot) => operand_of(slot, &operand)?,
            None => None,
        };
        *seen.get_mut(number)? = true;
        *rules.get_mut(number)? = Rule { operator: test.operator, first, second };
        at = rest;
    }
    number_of(at)?;
    Some(Chain { rules, field_row: field_row.map(str::to_owned) })
}

/// A text as a comparison and a search take it: in quotes, a truth in capitals as the calculation writes it.
pub(super) fn words(text: &str) -> String {
    let truth = text.eq_ignore_ascii_case("TRUE") || text.eq_ignore_ascii_case("FALSE");
    quoted(&if truth { text.to_ascii_uppercase() } else { text.to_owned() })
}

/// The test that `x` is a number.
pub(super) fn is_number(x: &str) -> String {
    format!("NOT(ISERRVALUE({x}+0))")
}

/// What the field must be for an order operator to hold: a number, or a date that is set.
fn field_guard(f: &str, side: Side) -> String {
    if side == Side::Date { format!("{f}>0") } else { is_number(f) }
}

/// The part of `f` that is compared with an operand: its day for a date operand.
fn compared(f: &str, day: bool) -> String {
    if day { format!("INT({f})") } else { f.to_owned() }
}

/// Whether `f` equals the operand `a`.
fn equals(f: &str, side: Side, a: &Arg) -> Option<String> {
    let words = a.words()?;
    if side == Side::Text {
        return Some(format!("STRSAME({f},{words})"));
    }
    Some(match a {
        Arg::Num(n) if side == Side::Dynamic => format!("IF({},{f}={n},STRSAME({f},{words}))", is_number(f)),
        Arg::Num(n) => format!("AND({},{f}={n})", field_guard(f, side)),
        Arg::Day(serial, _) => format!("AND({},INT({f})={})", field_guard(f, side), number_text(*serial)),
        Arg::Cell(refer) => format!("IF(AND({},{}),{f}={refer},STRSAME({f},{refer}))", is_number(f), is_number(refer)),
        Arg::Text(_) | Arg::Missing => format!("STRSAME({f},{words})"),
    })
}

/// The test of an order operator (`op` is `>`, `>=`, `<` or `<=`).
fn ordered(f: &str, side: Side, op: &str, a: &Arg) -> Option<String> {
    if side == Side::Text {
        return None;
    }
    let (number, day) = a.number()?;
    let mut tests = vec![field_guard(f, side)];
    if a.is_cell() {
        tests.push(is_number(&number));
    }
    tests.push(format!("{}{op}{number}", compared(f, day)));
    Some(format!("AND({})", tests.join(",")))
}

/// The test of between and not between.
fn between(f: &str, side: Side, rule: &PageRule) -> Option<String> {
    if side == Side::Text {
        return None;
    }
    let ((a, day), (b, _)) = (rule.first.number()?, rule.second.number()?);
    let mut tests = vec![field_guard(f, side)];
    for arg in [&rule.first, &rule.second] {
        if let Arg::Cell(refer) = arg {
            tests.push(is_number(refer));
        }
    }
    let lhs = compared(f, day);
    tests.push(if rule.operator == Operator::Between { format!("AND({lhs}>={a},{lhs}<={b})") } else { format!("OR({lhs}<{a},{lhs}>{b})") });
    Some(format!("AND({})", tests.join(",")))
}

/// The test of one used rule of a page member's formula over the field row `f`; `None` where the rule can hold nothing.
fn page_test(f: &str, side: Side, rule: &PageRule) -> Option<String> {
    let a = &rule.first;
    match rule.operator {
        Operator::NotUsed => None,
        Operator::Equals => equals(f, side, a),
        Operator::DoesNotEqual => equals(f, side, a).map(|test| format!("NOT({test})")),
        Operator::GreaterThan => ordered(f, side, ">", a),
        Operator::GreaterThanOrEqualTo => ordered(f, side, ">=", a),
        Operator::LessThan => ordered(f, side, "<", a),
        Operator::LessThanOrEqualTo => ordered(f, side, "<=", a),
        Operator::Between | Operator::NotBetween => between(f, side, rule),
        Operator::Contains => a.words().map(|words| format!("NOT(ISERRVALUE(FIND({words},{f})))")),
        Operator::DoesNotContain => a.words().map(|words| format!("ISERRVALUE(FIND({words},{f}))")),
    }
}

/// The formula of `msvCalloutIconNumber` of a page's member: an IF for each rule that can hold, in the order given, the innermost else -1.
pub(super) fn page_formula(field: &str, side: Side, rules: &[PageRule]) -> String {
    let mut text = "-1".to_owned();
    for rule in rules.iter().rev() {
        if let Some(test) = page_test(field, side, rule) {
            text = format!("IF({test},{},{text})", rule.value);
        }
    }
    text
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/icon_rule/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/data_graphic/icon_rule/kani_proofs.rs"]
mod kani_proofs;
