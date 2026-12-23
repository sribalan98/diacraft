//! The text a value prints as through a format picture: its locale, its unit, its sign and the holes the picture fills.

use diacraft_units::Unit;

use super::{Holes, Locale, Piece};

pub(super) struct Printer<'a> {
    pub(super) locale: Locale,
    pub(super) unit: Option<Unit>,
    pub(super) negative: bool,
    pub(super) out: String,
    pub(super) holes: &'a Holes,
}

impl Printer<'_> {
    fn sign(&mut self) {
        if self.negative {
            self.out.push('-');
            self.negative = false;
        }
    }

    /// The sign and the whole part, once.
    fn whole(&mut self, int: &str, int_done: &mut bool) {
        if !*int_done {
            *int_done = true;
            self.sign();
            let text = if self.holes.grouped { group_digits(int, self.locale.group) } else { int.to_owned() };
            self.out.push_str(&text);
        }
    }

    /// The pieces in order, with `int` and `dec` as the digits to print.
    pub(super) fn run(&mut self, pieces: &[Piece], int: &str, dec: &str, int_done: &mut bool, point_done: &mut bool) {
        for p in pieces {
            match p {
                Piece::Lit(s) => self.out.push_str(s),
                Piece::Space => self.out.push(' '),
                Piece::Int(_) => self.whole(int, int_done),
                // Nothing prints for a group mark, for an exponent here or for a fraction placeholder, which has no mark of its own.
                Piece::Group | Piece::Dec(_) | Piece::Exp { .. } => {}
                Piece::Point => {
                    if !*point_done {
                        *point_done = true;
                        // A picture that starts at the point has no place for the whole part: all its digits print before the mark all the same.
                        if !int.is_empty() {
                            self.whole(int, int_done);
                        }
                        if !dec.is_empty() {
                            if !*int_done {
                                self.sign();
                            }
                            self.out.push(self.locale.decimal);
                        }
                    }
                }
                Piece::Label { upper, n } => self.label(*upper, *n),
            }
        }
    }

    fn label(&mut self, upper: bool, n: usize) {
        match self.unit {
            Some(unit) => {
                let spaced = self.out.ends_with(' ');
                let text = label_text(unit, n, upper, spaced);
                self.out.push_str(&text);
            }
            // A bare number prints alone, and the spaces before the label go with it.
            None => {
                while self.out.ends_with(' ') {
                    self.out.pop();
                }
            }
        }
    }
}

/// A number's unit, short and long and universal names.
fn unit_names(unit: Unit) -> (String, String) {
    match unit {
        Unit::Inch | Unit::InchFine | Unit::DrawingDefault | Unit::PageDefault | Unit::TypeDefault => ("in".to_owned(), "inches".to_owned()),
        Unit::Foot => ("ft".to_owned(), "feet".to_owned()),
        Unit::Millimetre => ("mm".to_owned(), "millimeters".to_owned()),
        Unit::Centimetre => ("cm".to_owned(), "centimeters".to_owned()),
        Unit::Degree => ("deg".to_owned(), "degrees".to_owned()),
        Unit::Radian => ("rad".to_owned(), "radians".to_owned()),
        other => {
            // By pattern, the lower-case universal name and its English plural.
            let name = other.suffix().unwrap_or_else(|| other.code()).to_ascii_lowercase();
            let long = format!("{name}s");
            (name, long)
        }
    }
}

fn is_metric(unit: Unit) -> bool {
    matches!(unit, Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre)
}

fn label_text(unit: Unit, n: usize, upper: bool, spaced: bool) -> String {
    let (short, long) = unit_names(unit);
    let s = match n {
        1 => {
            // A metric unit has no point when no space comes before its label.
            if is_metric(unit) && !spaced { short } else { format!("{short}.") }
        }
        2 => long,
        _ => short,
    };
    if upper { s.to_ascii_uppercase() } else { s }
}

fn group_digits(digits: &str, mark: char) -> String {
    let n = digits.len();
    let mut out = String::with_capacity(n + n / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (n - i).is_multiple_of(3) {
            out.push(mark);
        }
        out.push(c);
    }
    out
}
