//! The picture formats and the sixteen-digit decimal form a number is rounded in.

use diacraft_units::{Quantity, Unit, parse_unit};
use jiff::civil::{DateTime, Weekday};

use crate::eval::values::store::serial_to_datetime;
use crate::eval::values::value::CellError;

use super::{Cast, Dst, Holes, Locale, May, Piece, Printer, Tok, code_picture, holes, is_ch, pieces, short, text_picture::string_picture};

/// The longest picture worked. A project rule: a picture is a few tokens, and a file cannot make one cost more than this.
const MAX_PICTURE_CHARS: usize = 4096;
/// The most digits a fraction's denominator may have (MS-VSDX allows five).
const MAX_DENOMINATOR_DIGITS: usize = 5;
/// The significant digits a number is read with, as `V` prints them: rounding is judged on this form.
const SIGNIFICANT_DIGITS: usize = 16;
/// From here up every double is a whole number, and the largest of them do not fit a `u64`.
const ALL_WHOLE_FROM: f64 = 9_007_199_254_740_992.0;

pub(super) const BAD: PictureFailure = PictureFailure::Error(CellError::Value);

// ---------------------------------------------------------------------------------------------------------------------------------
// Dates.

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// What a picture is applied to.
#[derive(Clone, Debug)]
pub(crate) enum Subject {
    /// A number, with its unit.
    Number(Quantity),
    /// A date or duration, by its serial.
    Date(f64),
    /// A string.
    Text(String),
}

/// Why a picture gave no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PictureFailure {
    Error(CellError),
    /// A feature this evaluator does not have (a compound unit cast): the saved value stands.
    Unsupported,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Family {
    Text,
    Numeric,
    Date,
    Literal,
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Numbers: the sixteen-digit decimal form that rounding is judged on.

/// A non-negative number as up to sixteen decimal digits: the value is `0.d1d2d3... * 10^pow`. Zero has no digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Dec {
    digits: Vec<u8>,
    pow: i32,
}

/// Where a fraction picture's prefix ends and its denominator runs, with the denominator kind it asks for.
struct FractionShape {
    prefix_end: usize,
    den_end: usize,
    has_whole: bool,
    fixed: Option<u64>,
    simplify: bool,
    max_den: u64,
}

impl Dec {
    fn of(x: f64) -> Dec {
        let x = x.abs();
        if x == 0.0 || !x.is_finite() {
            return Dec { digits: Vec::new(), pow: 0 };
        }
        let s = format!("{:.*e}", SIGNIFICANT_DIGITS - 1, x);
        let (mantissa, exp) = s.split_once('e').unwrap_or((&s, "0"));
        let e: i32 = exp.parse().unwrap_or(0);
        let mut digits: Vec<u8> = mantissa.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect();
        while digits.last() == Some(&0) {
            digits.pop();
        }
        Dec { digits, pow: e + 1 }
    }
    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }
    fn digit(&self, i: i32) -> u8 {
        usize::try_from(i).ok().and_then(|i| self.digits.get(i)).copied().unwrap_or(0)
    }
    /// Rounded half away from zero to `places` places after the point (a negative count rounds to tens and beyond).
    #[expect(clippy::cast_sign_loss, reason = "the kept digit count is non-negative")]
    fn round(&self, places: i32) -> Dec {
        let keep = self.pow.saturating_add(places);
        if keep < 0 {
            return Dec { digits: Vec::new(), pow: 0 };
        }
        let keep = keep as usize;
        let mut d: Vec<u8> = self.digits.iter().copied().take(keep).collect();
        let mut pow = self.pow;
        if self.digits.get(keep).is_some_and(|n| *n >= 5) {
            let mut i = d.len();
            let mut carry = true;
            while carry && i > 0 {
                i -= 1;
                if d[i] == 9 {
                    d[i] = 0;
                } else {
                    d[i] += 1;
                    carry = false;
                }
            }
            if carry {
                d.insert(0, 1);
                pow += 1;
            }
        }
        while d.last() == Some(&0) {
            d.pop();
        }
        if d.is_empty() { Dec { digits: d, pow: 0 } } else { Dec { digits: d, pow } }
    }
    /// The whole part's digits, with no leading zero; empty for a value below 1.
    fn int_digits(&self) -> String {
        (0..self.pow.max(0)).map(|i| char::from(b'0' + self.digit(i))).collect()
    }
    /// The first `places` digits after the point.
    #[expect(clippy::cast_possible_truncation, reason = "a picture holds at most 4096 characters")]
    fn dec_digits(&self, places: usize) -> Vec<u8> {
        (0..places as i32).map(|j| self.digit(self.pow + j)).collect()
    }
}

/// A unit given as a string in a cast: `None` for the empty string, `$` and `NOCAST` (no cast), and an error for a name no unit has. A
/// compound unit (`FEET/INCH`) is not supported.
pub(crate) fn parse_cast_unit(text: &str) -> Result<Option<Unit>, PictureFailure> {
    let t = text.trim();
    if t.is_empty() || t == "$" || t.eq_ignore_ascii_case("NOCAST") {
        return Ok(None);
    }
    match parse_unit(t) {
        Some(Unit::FeetInches | Unit::CiceroDidot | Unit::PicaPoints | Unit::DegreesMinutesSeconds) => Err(PictureFailure::Unsupported),
        Some(u) => Ok(Some(u)),
        None => Err(BAD),
    }
}

/// Scans a picture: `\` and a character, and `"text"` and `'text'`, are literal text; an unclosed quote runs to the end.
fn scan(picture: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut chars = picture.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                if let Some(next) = chars.next() {
                    out.push(Tok::Lit(next.to_string()));
                }
            }
            '"' | '\'' => {
                let mut text = String::new();
                for q in chars.by_ref() {
                    if q == c {
                        break;
                    }
                    text.push(q);
                }
                out.push(Tok::Lit(text));
            }
            other => out.push(Tok::Ch(other)),
        }
    }
    out
}

fn family(toks: &[Tok]) -> Family {
    let has = |f: &dyn Fn(char) -> bool| toks.iter().any(|t| matches!(t, Tok::Ch(c) if f(*c)));
    if has(&|c| c == '@') {
        Family::Text
    } else if has(&|c| c == '#' || c == '0') {
        Family::Numeric
    } else if has(&|c| "cdeghmnstwy".contains(c.to_ascii_lowercase())) {
        Family::Date
    } else {
        Family::Literal
    }
}

/// Cuts a `<src,dst>` prefix off a picture: the two strings, and the rest. `None` when there is no prefix; an error when it is not closed.
fn split_prefix(picture: &str) -> Result<Option<(String, String, &str)>, PictureFailure> {
    let Some(rest) = picture.strip_prefix('<') else { return Ok(None) };
    let Some(end) = rest.find('>') else { return Err(BAD) };
    let (inside, after) = (rest.get(..end).ok_or(BAD)?, rest.get(end + 1..).ok_or(BAD)?);
    let (src, dst) = inside.split_once(',').unwrap_or((inside, ""));
    Ok(Some((src.trim().to_owned(), dst.trim().to_owned(), after)))
}

/// Replaces `esc(n)` and `{<n>}` with the pictures. In `esc`, a code above 18 takes code 0; in `{<n>}`, a code that is
/// not in the table takes code 0 for a number, 200 for a date or duration, and gives nothing for a string.
fn expand(picture: &str, subject: &Subject) -> String {
    let chars: Vec<char> = picture.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut quote: Option<char> = None;
    while let Some(&c) = chars.get(i) {
        if let Some(q) = quote {
            out.push(c);
            if c == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        match c {
            '\\' => {
                out.push(c);
                if let Some(&n) = chars.get(i + 1) {
                    out.push(n);
                }
                i += 2;
            }
            '"' | '\'' => {
                quote = Some(c);
                out.push(c);
                i += 1;
            }
            'e' if chars.get(i..i + 4).is_some_and(|w| w == ['e', 's', 'c', '(']) => {
                if let Some((n, next)) = number_then(&chars, i + 4, ')') {
                    let code = if n > 18 { 0 } else { n };
                    out.push_str(code_picture(code).unwrap_or(""));
                    i = next;
                } else {
                    out.push(c);
                    i += 1;
                }
            }
            '{' if chars.get(i + 1) == Some(&'<') => {
                if let Some((n, next)) = number_then(&chars, i + 2, '>').and_then(|(n, at)| (chars.get(at) == Some(&'}')).then_some((n, at + 1))) {
                    let picture = code_picture(n).unwrap_or(match subject {
                        Subject::Number(_) => "0.####",
                        Subject::Date(_) => "M/d/yyyy",
                        Subject::Text(_) => "",
                    });
                    out.push_str(picture);
                    i = next;
                } else {
                    out.push(c);
                    i += 1;
                }
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

/// Digits at `at`, then `close`: the number, and the index after `close`.
fn number_then(chars: &[char], at: usize, close: char) -> Option<(u32, usize)> {
    let mut n: u32 = 0;
    let mut j = at;
    while let Some(d) = chars.get(j).and_then(|c| c.to_digit(10)) {
        n = n.saturating_mul(10).saturating_add(d);
        j += 1;
        if j - at > 9 {
            return None;
        }
    }
    (j > at && chars.get(j) == Some(&close)).then_some((n, j + 1))
}

/// The value through the picture.
pub(crate) fn format(subject: &Subject, picture: &str, cast: Cast, locale: Locale, may: May<'_>) -> Result<String, PictureFailure> {
    if picture.chars().count() > MAX_PICTURE_CHARS {
        return Err(BAD);
    }
    let mut cast = cast;
    // The prefix of the picture as written, then, after the tokens are replaced, that of what a token stood for (codes 10 to 14).
    let mut working = picture.to_owned();
    for pass in 0..2 {
        if let Some((src, dst, rest)) = split_prefix(&working)? {
            if let Some(u) = parse_cast_unit(&src)? {
                cast.src = Some(u);
            }
            if let Some(u) = parse_cast_unit(&dst)? {
                cast.dst = Dst::Unit(u);
            }
            working = rest.to_owned();
        }
        if pass == 0 {
            working = expand(&working, subject);
        }
    }
    // An Office date picture in `{{ }}` is read by the same date tokens.
    let trimmed = working.trim();
    if trimmed.len() >= 4 && trimmed.starts_with("{{") && trimmed.ends_with("}}") {
        working = trimmed.get(2..trimmed.len() - 2).unwrap_or(&working).to_owned();
    }
    if working.is_empty() {
        return Ok(String::new());
    }
    let toks = scan(&working);
    let fam = family(&toks);
    // A string picture can grow its text many times over, so it says its size before it builds (`string_picture`). The other pictures come to no more than
    // the picture and the digits of a number.
    let built = match (fam, subject) {
        (Family::Text, Subject::Text(s)) => return string_picture(s, &toks, may),
        (Family::Text, Subject::Number(q)) => return string_picture(&crate::eval::calls::convert::number_to_text(*q, locale), &toks, may),
        (Family::Text, Subject::Date(d)) => return string_picture(&date_string(*d).unwrap_or_default(), &toks, may),
        (Family::Literal, _) => literal(&toks),
        // A string under a numeric or date picture comes back unchanged.
        (Family::Numeric | Family::Date, Subject::Text(s)) => return may(s.len()).then(|| s.clone()).ok_or(BAD),
        (Family::Numeric, Subject::Number(q)) => numeric(*q, &toks, cast, locale)?,
        // A date under a numeric picture is the general date.
        (Family::Numeric, Subject::Date(d)) => date_picture(*d, &scan("c"))?,
        (Family::Date, Subject::Number(q)) => date_picture(q.stored, &toks)?,
        (Family::Date, Subject::Date(d)) => date_picture(*d, &toks)?,
    };
    may(built.len()).then_some(built).ok_or(BAD)
}

fn literal(toks: &[Tok]) -> String {
    toks.iter()
        .map(|t| match t {
            Tok::Lit(s) => s.clone(),
            Tok::Ch(c) => c.to_string(),
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Case.

/// A character in capitals, one for one: where Unicode maps it to several it stays, as do `µ` and `ſ`.
pub(crate) fn upper_char(c: char) -> char {
    if matches!(c, '\u{b5}' | '\u{17f}') {
        return c;
    }
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

/// A character in lower case, one for one: `İ` becomes `i`, and a letter that maps to several stays.
pub(crate) fn lower_char(c: char) -> char {
    if c == '\u{130}' {
        return 'i';
    }
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

pub(crate) fn to_upper(s: &str) -> String {
    s.chars().map(upper_char).collect()
}

pub(crate) fn to_lower(s: &str) -> String {
    s.chars().map(lower_char).collect()
}

/// Reads a quantity through a cast: the number to print and the unit it is in, or `None` for a bare number.
fn cast_number(q: Quantity, cast: Cast) -> Result<(f64, Option<Unit>), PictureFailure> {
    if q.unit == Unit::Unitless {
        let Some(src) = cast.src else { return Ok((q.stored, None)) };
        // A unit-free value is first read in `src`.
        let read = Quantity::from_shown(q.stored, src, src.natural_dim());
        return match cast.dst {
            Dst::Own => Ok((read.shown(), Some(src))),
            Dst::Unit(d) => read.convert(d).map(|c| (c.shown(), Some(d))).ok_or(BAD),
        };
    }
    match cast.dst {
        // `DL`, `DP` and `DT` are shown in the document's own unit (a page in metres prints metres), which
        // this crate does not look up: the picture is unsupported and the saved text stands, where it printed inches.
        Dst::Own if matches!(q.unit, Unit::DrawingDefault | Unit::PageDefault | Unit::TypeDefault) => Err(PictureFailure::Unsupported),
        Dst::Own => Ok((q.shown(), Some(q.unit))),
        Dst::Unit(d) => q.convert(d).map(|c| (c.shown(), Some(d))).ok_or(BAD),
    }
}

/// The fraction digits as the placeholders print them: trailing zeros under `#` drop.
fn dec_text(digits: &[u8], dec_holes: &[char]) -> String {
    let mut n = digits.len();
    while n > 0 && digits.get(n - 1) == Some(&0) && dec_holes.get(n - 1) == Some(&'#') {
        n -= 1;
    }
    digits.iter().take(n).map(|d| char::from(b'0' + d)).collect()
}

/// Prints the fraction digits after `run` has done the whole part: the fraction digits go right after the mark, so `run` is given the
/// text; this lays them in.
fn lay_fraction(pieces: &[Piece], printer: &mut Printer<'_>, int: &str, dec: &str) {
    // The digits of the fraction follow the mark as one run, whatever the placeholders: `run` writes the mark and this the digits.
    let mut int_done = false;
    let mut point_done = false;
    let mut before_dec = true;
    for p in pieces {
        match p {
            Piece::Dec(_) if before_dec => {
                before_dec = false;
                printer.out.push_str(dec);
            }
            Piece::Dec(_) => {}
            other => printer.run(std::slice::from_ref(other), int, dec, &mut int_done, &mut point_done),
        }
    }
}
/// A scientific mantissa and exponent for a value that does not fit a fixed picture: the digits, with the mark.
// The digit count is below 4096.
#[expect(clippy::cast_possible_truncation, reason = "the digit count is below 4096")]
fn fallback(d: &Dec, places: usize, large: bool, holes: &Holes) -> (String, i32) {
    // Small values keep `places` significant digits; large ones `places` decimals.
    let sig = if large { places + 1 } else { places };
    let r = d.round(sig as i32 - d.pow);
    let carried = r.pow > d.pow;
    let exp = r.pow - 1;
    let first = char::from(b'0' + r.digit(0));
    let tail_len = if carried && !large { places } else { sig.saturating_sub(1) };
    let tail: Vec<u8> = (1..=tail_len as i32).map(|i| r.digit(i)).collect();
    let tail_text = dec_text(&tail, &holes.dec);
    let mantissa = if tail_text.is_empty() && holes.dec.iter().all(|c| *c == '#') { first.to_string() } else { format!("{first}.{tail_text}") };
    (mantissa, exp)
}
#[expect(clippy::cast_possible_truncation, reason = "a picture holds at most 4096 characters")]
fn numeric(q: Quantity, toks: &[Tok], cast: Cast, locale: Locale) -> Result<String, PictureFailure> {
    let (x, unit) = cast_number(q, cast)?;
    if !x.is_finite() {
        return Ok(if x < 0.0 { "-1.#INF".to_owned() } else { "1.#INF".to_owned() });
    }
    let ps = pieces(toks);
    let h = holes(&ps);
    let lowercase_marks = toks.iter().any(|t| is_ch(t, 'u'));
    if toks.iter().any(|t| is_ch(t, '/')) {
        return fraction(x, unit, toks, locale);
    }
    let d = Dec::of(x);
    let negative = x < 0.0;
    let mut printer = Printer { locale, unit, negative, out: String::new(), holes: &h };
    // Scientific by the picture.
    if let Some(at) = ps.iter().position(|p| matches!(p, Piece::Exp { .. })) {
        let Some(Piece::Exp { letter, plus, width }) = ps.get(at).cloned() else { return Err(BAD) };
        let nint = h.int.len().max(1) as i32;
        let (digits, exp) = if d.is_zero() {
            (Dec { digits: Vec::new(), pow: 0 }, 0)
        } else {
            let shifted = Dec { digits: d.digits.clone(), pow: nint };
            let r = shifted.round(h.dec.len() as i32);
            if r.pow > nint { (Dec { digits: r.digits, pow: nint }, d.pow - nint + 1) } else { (r, d.pow - nint) }
        };
        let int_text = {
            let t = digits.int_digits();
            pad_int(t, &h.int)
        };
        let dec_digits = digits.dec_digits(h.dec.len());
        let dec = dec_text(&dec_digits, &h.dec);
        printer.negative = negative && !digits.is_zero();
        lay_fraction(&ps[..at], &mut printer, &int_text, &dec);
        let mut e = exp.unsigned_abs().to_string();
        while e.len() < width {
            e.insert(0, '0');
        }
        let sign = if exp < 0 {
            "-"
        } else if plus {
            "+"
        } else {
            ""
        };
        printer.out.push(letter);
        printer.out.push_str(sign);
        printer.out.push_str(&e);
        let (mut a, mut b) = (true, true);
        printer.run(&ps[at + 1..], "", "", &mut a, &mut b);
        return Ok(printer.out);
    }
    let places = h.dec.len();
    let rounded = d.round(places as i32);
    let too_large = x.abs() >= 1e15 && places > 0;
    if places > 0 && ((rounded.is_zero() && !d.is_zero()) || too_large) {
        let (mantissa, exp) = fallback(&d, places, too_large, &h);
        let letter = if lowercase_marks { 'e' } else { 'E' };
        let digit_like = |p: &Piece| matches!(p, Piece::Dec(_) | Piece::Int(_) | Piece::Point | Piece::Group);
        let first = ps.iter().position(digit_like).unwrap_or(0);
        let last = ps.iter().rposition(digit_like).map_or(0, |i| i + 1);
        let (mut a, mut b) = (true, true);
        printer.negative = false;
        printer.run(ps.get(..first).unwrap_or(&[]), "", "", &mut a, &mut b);
        if negative {
            printer.out.push('-');
        }
        printer.out.push_str(&format!("{mantissa}{letter}{exp}"));
        printer.run(ps.get(last..).unwrap_or(&[]), "", "", &mut a, &mut b);
        return Ok(printer.out);
    }
    let int_digits = rounded.int_digits();
    let int_text = pad_int(int_digits, &h.int);
    let dec_digits = rounded.dec_digits(places);
    let dec = dec_text(&dec_digits, &h.dec);
    // The sign shows only when something non-zero is printed (no negative zero).
    printer.negative = negative && !rounded.is_zero();
    lay_fraction(&ps, &mut printer, &int_text, &dec);
    Ok(printer.out)
}

/// The whole part padded by the `0` placeholders: a `0` prints a digit in its place.
fn pad_int(digits: String, holes: &[char]) -> String {
    let first_zero = holes.iter().position(|c| *c == '0');
    let min_len = first_zero.map_or(0, |i| holes.len() - i);
    let mut s = digits;
    while s.len() < min_len {
        s.insert(0, '0');
    }
    s
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Fractions.

fn gcd(a: u64, b: u64) -> u64 {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
/// The fraction `n/d` with `d <= max` nearest to `x`, a smaller denominator winning a tie: gaps are judged on the 15-digit form.
// The value is below 2^64 and denominators below 1e5.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "value below 2^64, denominators below 1e5")]
fn nearest(x: f64, max_den: u64) -> (u64, u64) {
    if max_den <= 1 {
        return (x.round() as u64, 1);
    }
    if x.is_nan() || x <= 0.0 {
        return (0, 1);
    }
    if x >= 18_446_744_073_709_551_616.0 {
        return (u64::MAX, 1);
    }
    if x < 0.5 / max_den as f64 {
        return (0, 1);
    }
    let whole = x.floor();
    let frac = x - whole;
    if frac == 0.0 {
        return (whole as u64, 1);
    }
    let Some((num, den)) = fractional_parts(frac) else { return (0, 1) };
    let ((lo_num, lo_den), (hi_num, hi_den)) = fractional_bounds(num, den, max_den);
    let k = whole as u128;
    let (lo_num, lo_den) = ((k * lo_den + lo_num) as u64, lo_den as u64);
    let (hi_num, hi_den) = ((k * hi_den + hi_num) as u64, hi_den as u64);
    let gap_lo = (x - lo_num as f64 / lo_den as f64).abs();
    let gap_hi = (x - hi_num as f64 / hi_den as f64).abs();
    if lo_den == hi_den {
        if gap_hi <= gap_lo { (hi_num, hi_den) } else { (lo_num, lo_den) }
    } else if lo_den < hi_den {
        if gap_hi < gap_lo - 1e-12 { (hi_num, hi_den) } else { (lo_num, lo_den) }
    } else if gap_lo < gap_hi - 1e-12 {
        (lo_num, lo_den)
    } else {
        (hi_num, hi_den)
    }
}

/// The exact fraction of the fractional part `f` in `(0, 1)`, reduced to an odd numerator over a power of two.
fn fractional_parts(f: f64) -> Option<(u128, u128)> {
    let bits = f.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let mantissa = bits & ((1u64 << 52) - 1);
    let (significand, exp) = if exponent == 0 { (mantissa, -1074) } else { (mantissa | (1u64 << 52), exponent - 1023 - 52) };
    let trailing = significand.trailing_zeros();
    let significand = significand >> trailing;
    let shift = -exp - trailing as i32;
    if !(0..128).contains(&shift) {
        return None;
    }
    Some((u128::from(significand), 1u128 << shift))
}

/// The closest fractions below and above `num/den` with denominators at most `max_den`, by an accelerated Stern-Brocot walk.
fn fractional_bounds(num: u128, den: u128, max_den: u64) -> ((u128, u128), (u128, u128)) {
    let max = u128::from(max_den);
    let (mut a, mut b, mut c, mut d) = (0u128, 1u128, 1u128, 1u128);
    while b + d <= max {
        let mediant_num = a + c;
        let mediant_den = b + d;
        let below = den * mediant_num;
        let above = num * mediant_den;
        if below == above {
            return ((mediant_num, mediant_den), (mediant_num, mediant_den));
        }
        if below < above {
            let left = num * b - den * a;
            let right = den * c - num * d;
            let steps = (left / right).max(1).min((max - b) / d);
            a += steps * c;
            b += steps * d;
            if num * b == den * a {
                return ((a, b), (a, b));
            }
        } else {
            let right = den * c - num * d;
            let left = num * b - den * a;
            let steps = ((right - 1) / left).max(1).min((max - d) / b);
            c += steps * a;
            d += steps * b;
        }
    }
    ((a, b), (c, d))
}

// Allows five denominator digits.
#[expect(clippy::cast_possible_truncation, reason = "a denominator has at most five digits")]
fn fraction_shape(toks: &[Tok]) -> Result<FractionShape, PictureFailure> {
    let Some(slash) = toks.iter().position(|t| is_ch(t, '/')) else { return Err(BAD) };
    let placeholder = |t: &Tok| matches!(t, Tok::Ch('#' | '0'));
    // The numerator's placeholders end at the slash; a space and more placeholders before them are the whole part.
    let mut num_start = slash;
    while num_start > 0 && toks.get(num_start - 1).is_some_and(placeholder) {
        num_start -= 1;
    }
    let mut whole_start = None;
    if num_start > 0 && toks.get(num_start - 1).is_some_and(|t| is_ch(t, ' ')) {
        let mut w = num_start - 1;
        while w > 0 && toks.get(w - 1).is_some_and(placeholder) {
            w -= 1;
        }
        if w < num_start - 1 {
            whole_start = Some(w);
        }
    }
    let prefix_end = whole_start.unwrap_or(num_start);
    // The denominator: `#`s then digits.
    let mut den_end = slash + 1;
    let mut hashes = 0;
    while toks.get(den_end).is_some_and(|t| is_ch(t, '#')) {
        hashes += 1;
        den_end += 1;
    }
    let mut den_digits = String::new();
    while let Some(Tok::Ch(c)) = toks.get(den_end) {
        if c.is_ascii_digit() {
            den_digits.push(*c);
            den_end += 1;
        } else {
            break;
        }
    }
    let fixed: Option<u64> = den_digits.parse().ok().filter(|n: &u64| *n > 0 && *n <= 1_000_000);
    let simplify = hashes > 0 && fixed.is_some();
    let max_den = if hashes > 0 && fixed.is_none() { 10u64.pow(hashes.min(MAX_DENOMINATOR_DIGITS) as u32) - 1 } else { 0 };
    Ok(FractionShape { prefix_end, den_end, has_whole: whole_start.is_some(), fixed, simplify, max_den })
}

/// The text of a value with no fraction, too large for a `u64`: the digits the plain picture prints, over 1 or over the fixed denominator.
#[expect(clippy::cast_precision_loss, reason = "the denominator is held to 1,000,000")]
fn large_fraction(abs: f64, shape: &FractionShape) -> String {
    if shape.has_whole {
        return Dec::of(abs).int_digits();
    }
    // A fixed denominator that is not simplified counts the value in that many parts.
    if let Some(den) = shape.fixed.filter(|_| !shape.simplify)
        && let Some(parts) = Some(abs * den as f64).filter(|parts| parts.is_finite())
    {
        return format!("{}/{den}", Dec::of(parts).int_digits());
    }
    format!("{}/1", Dec::of(abs).int_digits())
}

/// The fraction and, where the picture has one, the whole part of `abs`, and whether it is zero.
// Holds the denominator to 1,000,000.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "the denominator is held to 1,000,000")]
fn fraction_body(abs: f64, shape: &FractionShape) -> (String, bool) {
    if abs >= ALL_WHOLE_FROM {
        return (large_fraction(abs, shape), false);
    }
    let (whole, frac) = if shape.has_whole { (abs.trunc(), abs - abs.trunc()) } else { (0.0, abs) };
    let (mut n, mut d) = match shape.fixed {
        Some(den) => ((frac * den as f64).round() as u64, den),
        None => nearest(frac, shape.max_den.max(1)),
    };
    let mut whole_n = whole as u64;
    if shape.has_whole && n >= d {
        whole_n += n / d;
        n %= d;
    }
    if shape.simplify && n > 0 {
        let g = gcd(n, d);
        n /= g;
        d /= g;
    }
    let mut body = String::new();
    if shape.has_whole {
        match (whole_n, n) {
            (0, 0) => body.push('0'),
            (0, _) => body.push_str(&format!("{n}/{d}")),
            (w, 0) => body.push_str(&w.to_string()),
            (w, _) => body.push_str(&format!("{w} {n}/{d}")),
        }
    } else if n == 0 {
        body.push('0');
    } else {
        body.push_str(&format!("{n}/{d}"));
    }
    (body, whole_n + n == 0)
}

fn format_fraction(x: f64, unit: Option<Unit>, toks: &[Tok], locale: Locale, shape: &FractionShape) -> String {
    let magnitude = Dec::of(x);
    let abs = if magnitude.is_zero() { 0.0 } else { x.abs() };
    let (digits, zero) = fraction_body(abs, shape);
    let body = if x < 0.0 && !zero { format!("-{digits}") } else { digits };
    let ps_before = pieces(toks.get(..shape.prefix_end).unwrap_or(&[]));
    let ps_after = pieces(toks.get(shape.den_end..).unwrap_or(&[]));
    let holes_none = Holes { int: Vec::new(), dec: Vec::new(), grouped: false };
    let mut printer = Printer { locale, unit, negative: false, out: String::new(), holes: &holes_none };
    let (mut a, mut b) = (true, true);
    printer.run(&ps_before, "", "", &mut a, &mut b);
    printer.out.push_str(&body);
    printer.run(&ps_after, "", "", &mut a, &mut b);
    printer.out
}

fn fraction(x: f64, unit: Option<Unit>, toks: &[Tok], locale: Locale) -> Result<String, PictureFailure> {
    let shape = fraction_shape(toks)?;
    Ok(format_fraction(x, unit, toks, locale, &shape))
}

fn weekday_name(w: Weekday) -> &'static str {
    match w {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
    }
}

fn hour12(h: i8) -> i8 {
    match h % 12 {
        0 => 12,
        n => n,
    }
}

fn two(n: impl Into<i32>) -> String {
    format!("{:02}", n.into())
}

/// The name of the month, `""` for none (a month is 1 to 12).
fn month_name(dt: DateTime) -> &'static str {
    usize::from(dt.month().unsigned_abs()).checked_sub(1).and_then(|i| MONTHS.get(i)).copied().unwrap_or("")
}

// Rounds a valid serial's seconds.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a valid serial's seconds are rounded")]
fn date_picture(serial: f64, toks: &[Tok]) -> Result<String, PictureFailure> {
    let dt = serial_to_datetime(serial).ok_or(BAD)?;
    let total_seconds = (serial.abs() * 86_400.0).round() as u64;
    let mut out = String::new();
    // The largest unit of an elapsed token takes the whole amount.
    let elapsed_units: Vec<char> = (0..toks.len()).filter_map(|i| bracket_at(toks, i).map(|(l, _)| l)).collect();
    let largest = ['w', 'd', 'h', 'm', 's'].into_iter().find(|u| elapsed_units.contains(u));
    let mut i = 0;
    while let Some(t) = toks.get(i) {
        let consumed = match t {
            Tok::Ch('[') => date_elapsed(&mut out, toks, i, total_seconds, largest),
            Tok::Ch('d' | 'D' | 'w') => date_day_or_weekday(&mut out, dt, toks, i),
            Tok::Ch('M') => date_month(&mut out, dt, toks, i),
            Tok::Ch('y' | 'Y') => date_year(&mut out, dt, toks, i),
            Tok::Ch('h' | 'H' | 'm' | 's') => date_clock(&mut out, dt, toks, i),
            Tok::Ch('t') => date_am_pm(&mut out, dt, toks, i),
            Tok::Ch('a' | 'A') if am_pm_at(toks, i) => date_am_pm(&mut out, dt, toks, i),
            _ => date_literal(&mut out, dt, t),
        };
        i += consumed;
    }
    Ok(out)
}

fn run_of(toks: &[Tok], i: usize, c: char) -> usize {
    toks.iter().skip(i).take_while(|t| is_ch(t, c)).count()
}

fn date_elapsed(out: &mut String, toks: &[Tok], i: usize, total_seconds: u64, largest: Option<char>) -> usize {
    let Some((l, n)) = bracket_at(toks, i) else {
        out.push('[');
        return 1;
    };
    let value = match l {
        // Weeks are the largest unit there is, so they always take the whole amount.
        'w' => total_seconds / 604_800,
        'd' if largest == Some('d') => total_seconds / 86_400,
        'd' => (total_seconds % 604_800) / 86_400,
        'h' if largest == Some('h') => total_seconds / 3600,
        'h' => (total_seconds % 86_400) / 3600,
        'm' if largest == Some('m') => total_seconds / 60,
        'm' => (total_seconds % 3600) / 60,
        _ if largest == Some('s') => total_seconds,
        _ => total_seconds % 60,
    };
    out.push_str(&if n == 2 { format!("{value:02}") } else { value.to_string() });
    n + 2
}

fn date_day_or_weekday(out: &mut String, dt: DateTime, toks: &[Tok], i: usize) -> usize {
    if matches!(toks.get(i), Some(Tok::Ch('d' | 'D'))) {
        let n = toks.iter().skip(i).take_while(|t| matches!(t, Tok::Ch('d' | 'D'))).count();
        match n {
            1 => out.push_str(&dt.day().to_string()),
            2 => out.push_str(&two(dt.day())),
            3 => out.push_str(&short(weekday_name(dt.weekday()))),
            4 => out.push_str(weekday_name(dt.weekday())),
            5 => out.push_str(&format!("{}/{}/{}", dt.month(), dt.day(), dt.year())),
            _ => out.push_str(&long_date(dt)),
        }
        n
    } else {
        let n = run_of(toks, i, 'w');
        out.push_str(&if n >= 2 { weekday_name(dt.weekday()).to_owned() } else { short(weekday_name(dt.weekday())) });
        n
    }
}

fn date_month(out: &mut String, dt: DateTime, toks: &[Tok], i: usize) -> usize {
    let n = run_of(toks, i, 'M');
    let name = month_name(dt);
    out.push_str(&match n {
        1 => dt.month().to_string(),
        2 => two(dt.month()),
        3 => short(name),
        _ => name.to_owned(),
    });
    n
}

fn date_year(out: &mut String, dt: DateTime, toks: &[Tok], i: usize) -> usize {
    let n = toks.iter().skip(i).take_while(|t| matches!(t, Tok::Ch('y' | 'Y'))).count();
    let year = dt.year();
    out.push_str(&if n >= 3 { format!("{year}") } else { two(year.rem_euclid(100)) });
    n
}

fn date_clock(out: &mut String, dt: DateTime, toks: &[Tok], i: usize) -> usize {
    match toks.get(i) {
        Some(Tok::Ch('h')) => {
            let n = run_of(toks, i, 'h');
            out.push_str(&if n >= 2 { two(hour12(dt.hour())) } else { hour12(dt.hour()).to_string() });
            n
        }
        Some(Tok::Ch('H')) => {
            let n = run_of(toks, i, 'H');
            out.push_str(&if n >= 2 { two(dt.hour()) } else { dt.hour().to_string() });
            n
        }
        Some(Tok::Ch('m')) => {
            let n = run_of(toks, i, 'm');
            out.push_str(&if n >= 2 { two(dt.minute()) } else { dt.minute().to_string() });
            n
        }
        _ => {
            let n = run_of(toks, i, 's');
            out.push_str(&if n >= 2 { two(dt.second()) } else { dt.second().to_string() });
            n
        }
    }
}

fn date_am_pm(out: &mut String, dt: DateTime, toks: &[Tok], i: usize) -> usize {
    if matches!(toks.get(i), Some(Tok::Ch('t'))) {
        let n = run_of(toks, i, 't');
        let am = dt.hour() < 12;
        out.push_str(match (n >= 2, am) {
            (true, true) => "AM",
            (true, false) => "PM",
            (false, true) => "A",
            (false, false) => "P",
        });
        n
    } else {
        out.push_str(if dt.hour() < 12 { "AM" } else { "PM" });
        5
    }
}

fn date_literal(out: &mut String, dt: DateTime, t: &Tok) -> usize {
    match t {
        Tok::Lit(s) => out.push_str(s),
        Tok::Ch('c') => {
            out.push_str(&format!("{}/{}/{}", dt.month(), dt.day(), dt.year()));
            if dt.hour() != 0 || dt.minute() != 0 || dt.second() != 0 {
                out.push(' ');
                out.push_str(&time_part(dt));
            }
        }
        Tok::Ch('C') => {
            out.push_str(&long_date(dt));
            out.push(' ');
            out.push_str(&time_part(dt));
        }
        Tok::Ch('T') => out.push_str(&time_part(dt)),
        Tok::Ch(c) => out.push(*c),
    }
    1
}
/// `[h]`, `[mm]` and the like at `i`: the letter in lower case and how many times it is written (one or two).
fn bracket_at(toks: &[Tok], i: usize) -> Option<(char, usize)> {
    if !toks.get(i).is_some_and(|t| is_ch(t, '[')) {
        return None;
    }
    let Some(Tok::Ch(c)) = toks.get(i + 1) else { return None };
    let letter = c.to_ascii_lowercase();
    if !"wdhms".contains(letter) {
        return None;
    }
    let n = toks.iter().skip(i + 1).take_while(|t| matches!(t, Tok::Ch(x) if x.to_ascii_lowercase() == letter)).count();
    ((1..=2).contains(&n) && toks.get(i + 1 + n).is_some_and(|t| is_ch(t, ']'))).then_some((letter, n))
}
/// `am/pm` in any letter case, written as five tokens.
fn am_pm_at(toks: &[Tok], i: usize) -> bool {
    let word: String = toks.iter().skip(i).take(5).filter_map(|t| if let Tok::Ch(c) = t { Some(c.to_ascii_lowercase()) } else { None }).collect();
    word == "am/pm"
}
fn time_part(dt: DateTime) -> String {
    format!("{}:{:02}:{:02} {}", hour12(dt.hour()), dt.minute(), dt.second(), if dt.hour() < 12 { "AM" } else { "PM" })
}
/// The text of a date where it is joined to a text or shown by a string picture: the short date, a space and the time, for every language.
pub(crate) fn date_string(serial: f64) -> Option<String> {
    let dt = serial_to_datetime(serial)?;
    Some(format!("{}/{}/{} {}", dt.month(), dt.day(), dt.year(), time_part(dt)))
}
fn long_date(dt: DateTime) -> String {
    let month = month_name(dt);
    format!("{}, {month} {:02}, {}", weekday_name(dt.weekday()), dt.day(), dt.year())
}
#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/functions/picture/dec/tests.rs"]
mod tests;
