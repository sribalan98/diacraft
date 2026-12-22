//! The reader of a number field's entry: numbers with units, summed, in the field's own unit by default.

use super::{Field, Token};
use diacraft_units::{Unit, parse_unit};

/// The deepest parentheses nest.
const MAX_DEPTH: usize = 16;

/// A value of the arithmetic: a number in the base unit (inches, degrees) and its dimension (1 for a length or an angle, 0 for a plain number).
#[derive(Clone, Copy, Debug)]
pub(super) struct Value {
    pub(super) number: f64,
    pub(super) dimension: u8,
}

pub(super) struct Parser<'a> {
    pub(super) tokens: &'a [Token],
    pub(super) at: usize,
    pub(super) field: Field,
    /// The factor of the field's own unit to the base unit: what a plain number in a sum means.
    pub(super) default: f64,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    pub(super) fn expression(&mut self, depth: usize) -> Result<Value, String> {
        let mut left = self.term(depth)?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Token::Plus | Token::Minus => {
                    self.at += 1;
                    let right = self.term(depth)?;
                    left = self.sum(left, right, op == Token::Minus);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    /// A sum or a difference: a length and a plain number meet in the field's unit.
    fn sum(&self, left: Value, right: Value, minus: bool) -> Value {
        let in_base = |v: Value| if v.dimension == 0 && (left.dimension == 1 || right.dimension == 1) { v.number * self.default } else { v.number };
        let (a, b) = (in_base(left), in_base(right));
        let dimension = left.dimension.max(right.dimension);
        Value { number: if minus { a - b } else { a + b }, dimension }
    }

    fn term(&mut self, depth: usize) -> Result<Value, String> {
        let mut left = self.factor(depth)?;
        while let Some(op) = self.peek().cloned() {
            match op {
                Token::Star | Token::Slash => {
                    self.at += 1;
                    let right = self.factor(depth)?;
                    left = self.product(left, right, op == Token::Slash)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn product(&self, left: Value, right: Value, divide: bool) -> Result<Value, String> {
        let words = self.field.dim.words();
        if divide {
            if right.number == 0.0 {
                return Err("A value cannot be divided by nothing.".to_owned());
            }
            return match (left.dimension, right.dimension) {
                (l, 0) => Ok(Value { number: left.number / right.number, dimension: l }),
                (1, 1) => Ok(Value { number: left.number / right.number, dimension: 0 }),
                _ => Err(format!("A plain number cannot be divided by {words}.")),
            };
        }
        match (left.dimension, right.dimension) {
            (1, 1) => Err(format!("{} cannot be multiplied by {words}.", capital(words))),
            (l, r) => Ok(Value { number: left.number * right.number, dimension: l.max(r) }),
        }
    }

    fn factor(&mut self, depth: usize) -> Result<Value, String> {
        match self.peek() {
            Some(Token::Minus) => {
                self.at += 1;
                let v = self.factor(depth)?;
                Ok(Value { number: -v.number, ..v })
            }
            Some(Token::Plus) => {
                self.at += 1;
                self.factor(depth)
            }
            _ => self.primary(depth),
        }
    }

    fn primary(&mut self, depth: usize) -> Result<Value, String> {
        match self.peek().cloned() {
            Some(Token::Open) => {
                if depth >= MAX_DEPTH {
                    return Err("The parentheses go too deep.".to_owned());
                }
                self.at += 1;
                let v = self.expression(depth + 1)?;
                match self.peek() {
                    Some(Token::Close) => {
                        self.at += 1;
                        Ok(v)
                    }
                    _ => Err("A parenthesis is not closed.".to_owned()),
                }
            }
            Some(Token::Number(_)) => self.quantity(),
            Some(Token::Word(w)) => Err(format!("`{w}` has no number before it.")),
            Some(Token::Close) => Err("A parenthesis is closed that was not opened.".to_owned()),
            Some(_) | None => Err("A value is missing.".to_owned()),
        }
    }

    /// A number, its unit if it has one, and the numbers and units that follow (`1 ft. 5 in.`), which are added.
    fn quantity(&mut self) -> Result<Value, String> {
        let Some(Token::Number(n)) = self.peek().cloned() else { return Err("A value is missing.".to_owned()) };
        self.at += 1;
        let Some(Token::Word(word)) = self.peek().cloned() else { return Ok(Value { number: n, dimension: 0 }) };
        self.at += 1;
        let not_unit = |w: &str| format!("`{w}` is not a unit of {}.", self.field.dim.words());
        let factor = unit_factor(&word, self.field).ok_or_else(|| not_unit(&word))?;
        let mut total = n * factor;
        // More of the same: `5 in.` after `1 ft.`.
        while let (Some(Token::Number(m)), Some(Token::Word(w))) = (self.peek().cloned(), self.tokens.get(self.at + 1).cloned()) {
            let f = unit_factor(&w, self.field).ok_or_else(|| not_unit(&w))?;
            total += m * f;
            self.at += 2;
        }
        Ok(Value { number: total, dimension: 1 })
    }
}

/// The unit a word names for a field, as a factor to the base unit (inches, degrees, or days read as inches).
fn unit_factor(word: &str, field: Field) -> Option<f64> {
    let long = match word {
        "inch" | "inches" => "in",
        "foot" | "feet" => "ft",
        "yard" | "yards" => "yd",
        "mile" | "miles" => "mi",
        "millimetre" | "millimetres" | "millimeter" | "millimeters" => "mm",
        "centimetre" | "centimetres" | "centimeter" | "centimeters" => "cm",
        "metre" | "metres" | "meter" | "meters" => "m",
        "kilometre" | "kilometres" | "kilometer" | "kilometers" => "km",
        "point" | "points" => "pt",
        "pica" | "picas" => "p",
        "cicero" | "ciceros" => "c",
        "didot" | "didots" => "d",
        "week" | "weeks" => "ew",
        "day" | "days" => "ed",
        "hour" | "hours" => "eh",
        "minute" | "minutes" => "em",
        "second" | "seconds" => "es",
        "degree" | "degrees" => "deg",
        "radian" | "radians" => "rad",
        other => other,
    };
    let unit = parse_unit(long)?;
    let implicit = matches!(unit, Unit::DrawingDefault | Unit::PageDefault | Unit::TypeDefault | Unit::AngleDefault | Unit::DurationDefault);
    (field.takes(unit) && !implicit).then(|| unit.to_internal(1.0)).filter(|f| f.is_finite() && *f > 0.0)
}

fn capital(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/units/lengths/parser/tests.rs"]
mod tests;
