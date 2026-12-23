//! The format picture language: a value through a picture, as text.
//!
//! A picture is read in four steps: the casting prefix `<src,dst>` is cut off, the tokens `esc(n)` and `{<n>}` are replaced by the
//! pictures, the family is decided (string, numeric, date or literal), and the value is printed by that family's rules.
//! Every loop is over the picture or over a number's sixteen digits, and a picture is capped, so no input costs more than its length.

mod cast;
mod dec;
mod locale;
mod printer;
mod text_picture;

pub(crate) use cast::Cast;
pub(crate) use dec::{PictureFailure, Subject, date_string, format, lower_char, parse_cast_unit, to_lower, to_upper};
pub(crate) use locale::Locale;
use printer::Printer;

use diacraft_units::Unit;

/// The unit a cast shows in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dst {
    /// The value's own unit.
    Own,
    /// This unit.
    Unit(Unit),
}

/// A piece of a picture as scanned: text that is not a token, or one character to be read as a token.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Tok {
    Lit(String),
    Ch(char),
}

/// A numeric picture's pieces.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Lit(String),
    Space,
    Int(char),
    Dec(char),
    Point,
    Group,
    /// `E+`, `e-` and the like with the placeholders after it.
    Exp {
        letter: char,
        plus: bool,
        width: usize,
    },
    Label {
        upper: bool,
        n: usize,
    },
}

/// What the printed digits of a number need: the placeholders as the picture holds them.
struct Holes {
    /// The whole part's placeholders, left to right.
    int: Vec<char>,
    /// The fraction's.
    dec: Vec<char>,
    grouped: bool,
}

/// Asked with the bytes of a text before a picture builds it: `false` where the reader takes none that long, or cannot pay for it.
pub(crate) type May<'m> = &'m mut dyn FnMut(usize) -> bool;

/// The table: the picture a field picture code stands for.
pub(crate) fn code_picture(code: u32) -> Option<&'static str> {
    Some(match code {
        0 => "0.####",
        1 => "0.#### u",
        2 => "0",
        3 => "0 u",
        4 => "0.0",
        5 => "0.0 u",
        6 => "0.00",
        7 => "0.00 u",
        8 => "0.000",
        9 => "0.000 u",
        10 => "<,FEET/INCH>0.000 u",
        11 => "<,rad>0.#### u",
        12 => "<,deg>0.# u",
        13 => "<,FEET/INCH># #/# u",
        14 => "<,FEET/INCH># #/## u",
        15 => "0 #/#",
        16 => "0 #/# u",
        17 => "0 #/##",
        18 => "0 #/## u",
        20 => "ddddd",
        21 => "dddddd",
        22 => "M/d/y",
        23 => "MM/dd/yy",
        24 => "MMM d, yyyy",
        25 => "MMMM d, yyyy",
        26 => "d/M/YY",
        27 => "dd/MM/yy",
        28 => "d MMM, yyyy",
        29 => "d MMMM, yyyy",
        30 => "T",
        31 => "h:mm",
        32 => "hh:mm",
        33 => "H:mm",
        34 => "HH:mm",
        35 => "h:mm tt",
        36 => "hh:mm tt",
        37 => "@",
        38 => "@-",
        39 => "@+",
        40..=81 | 200 | 217..=219 => "M/d/yyyy",
        201 => "dddd, MMMM dd, yyyy",
        202 => "MMMM d, yyyy",
        203 => "M/d/yy",
        204 => "yyyy-MM-dd",
        205 => "d-MMM-yy",
        206 => "M.d.yyyy",
        207 => "MMM. d, yy",
        208 => "D MMMM yyyy",
        209 => "MMMM yy",
        210 => "MMM-yy",
        211 => "M/d/yyyy h:mm am/pm",
        212 => "M/d/yyyy h:mm:ss am/pm",
        213 => "H:mm am/pm",
        214 => "H:m:ss am/pm",
        215 => "HH:mm",
        216 => "HH:mm:ss",
        _ => return None,
    })
}

/// What `FIELDPICTURE(code)` gives: `esc(n)` for 0 to 18, the table's picture for 20 to 81, `{<n>}` from 200.
pub(crate) fn field_picture(code: u32) -> String {
    match code {
        0..=19 => format!("esc({code})"),
        20..=81 => code_picture(code).unwrap_or("").to_owned(),
        200.. => format!("{{<{code}>}}"),
        // 82 to 199 name no picture.
        _ => String::new(),
    }
}

fn is_ch(t: &Tok, c: char) -> bool {
    matches!(t, Tok::Ch(x) if *x == c)
}

fn pieces(toks: &[Tok]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut after_point = false;
    let mut i = 0;
    while let Some(t) = toks.get(i) {
        match t {
            Tok::Lit(s) => out.push(Piece::Lit(s.clone())),
            Tok::Ch(' ') => out.push(Piece::Space),
            Tok::Ch(c @ ('#' | '0')) => out.push(if after_point { Piece::Dec(*c) } else { Piece::Int(*c) }),
            Tok::Ch('.') => {
                if after_point {
                    // The later marks are dropped.
                } else {
                    after_point = true;
                    out.push(Piece::Point);
                }
            }
            Tok::Ch(',') => out.push(Piece::Group),
            Tok::Ch(letter @ ('E' | 'e'))
                if toks.get(i + 1).is_some_and(|n| is_ch(n, '+') || is_ch(n, '-'))
                    && toks.get(i + 2).is_some_and(|n| is_ch(n, '#') || is_ch(n, '0')) =>
            {
                let plus = toks.get(i + 1).is_some_and(|n| is_ch(n, '+'));
                let mut width = 0;
                let mut j = i + 2;
                while let Some(Tok::Ch(c @ ('#' | '0'))) = toks.get(j) {
                    if *c == '0' {
                        width += 1;
                    }
                    j += 1;
                }
                out.push(Piece::Exp { letter: *letter, plus, width });
                i = j;
                continue;
            }
            Tok::Ch(c @ ('u' | 'U')) => {
                let mut n = 1;
                while n < 3 && toks.get(i + n).is_some_and(|t| is_ch(t, *c)) {
                    n += 1;
                }
                out.push(Piece::Label { upper: *c == 'U', n });
                i += n;
                continue;
            }
            Tok::Ch(c) => out.push(Piece::Lit(c.to_string())),
        }
        i += 1;
    }
    out
}

fn holes(pieces: &[Piece]) -> Holes {
    let mut h = Holes { int: Vec::new(), dec: Vec::new(), grouped: false };
    let mut seen_int = false;
    for p in pieces {
        match p {
            Piece::Exp { .. } => break,
            Piece::Int(c) => {
                h.int.push(*c);
                seen_int = true;
            }
            Piece::Dec(c) => h.dec.push(*c),
            Piece::Group if seen_int => h.grouped = true,
            _ => {}
        }
    }
    h
}

fn short(name: &str) -> String {
    name.chars().take(3).collect()
}
