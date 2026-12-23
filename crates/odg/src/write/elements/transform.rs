//! `draw:transform` as the writer edits it (the transform rows): the terms of a list found
//! with where they lie in its text, so that a move changes the last translation and keeps every other term as written, and the list of a
//! shape that is turned or resized is written whole in LibreOffice's form, `rotate (<a>) translate (<x> <y>)`.
//!
//! **The grammar is the reader's** (`read::shapes::parse_transform`): terms separated by white space or commas, each a name of letters, a
//! parenthesis, arguments separated by white space or commas, and a parenthesis; the names `rotate`, `translate`, `scale`, `skewX`, `skewY`
//! and `matrix` with one, one or two, one or two, one, one and six arguments; angles and scales plain numbers, a translation's coordinates
//! lengths with a unit or plain numbers of hundredths of a millimetre, as LibreOffice reads them (`read::units::translation`),
//! and a move writes a plain number back as one; and at most 64 terms. A list the reader cannot read is read by it as no transform at all, and is not read here either ([`parse_terms`] gives
//! `None`), so a shape whose list is unreadable is edited by its `svg:x` and `svg:y`, as the reader reads it.

use crate::read::Affine;
use crate::read::values::units::{self, LenUnit};
use crate::write::markup::lengths::length_text;

/// The most terms a list may hold and be read (the reader's `MOST_TERMS`).
const MOST_TERMS: usize = 64;

/// One term: its name, and each argument, as `(start, end)` in the list's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Term {
    pub name: String,
    pub args: Vec<(usize, usize)>,
    /// From the name's first letter to after the closing parenthesis.
    pub whole: (usize, usize),
}

/// The terms of `text`, or `None` when the reader reads no list of it.
pub(crate) fn parse_terms(text: &str) -> Option<Vec<Term>> {
    let mut terms = Vec::new();
    let mut at = 0usize;
    loop {
        let skip = text.get(at..)?.len() - text.get(at..)?.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',').len();
        at += skip;
        let rest = text.get(at..)?;
        if rest.is_empty() {
            break;
        }
        if terms.len() >= MOST_TERMS {
            return None;
        }
        let name_len = rest.find(|c: char| !c.is_ascii_alphabetic())?;
        let name = rest.get(..name_len)?;
        let after_name = rest.get(name_len..)?;
        let spaces = after_name.len() - after_name.trim_start().len();
        let open = after_name.get(spaces..)?.strip_prefix('(')?;
        let inside_from = at + name_len + spaces + 1;
        let close = open.find(')')?;
        let inside = open.get(..close)?;
        let mut args = Vec::new();
        let mut piece_from: Option<usize> = None;
        for (i, c) in inside.char_indices() {
            let separator = c.is_ascii_whitespace() || c == ',';
            match (separator, piece_from) {
                (false, None) => piece_from = Some(i),
                (true, Some(from)) => {
                    args.push((inside_from + from, inside_from + i));
                    piece_from = None;
                }
                _ => {}
            }
        }
        if let Some(from) = piece_from {
            args.push((inside_from + from, inside_from + inside.len()));
        }
        let whole_end = inside_from + close + 1;
        let term = Term { name: name.to_owned(), args, whole: (at, whole_end) };
        if !valid(text, &term) {
            return None;
        }
        at = whole_end;
        terms.push(term);
    }
    // The reader also refuses a list whose composed map is not finite (a product that overflows).
    finite(text, &terms).then_some(terms)
}

/// Whether the terms compose to a map of finite numbers, by the arithmetic the reader composes them with.
fn finite(text: &str, terms: &[Term]) -> bool {
    let mut map = Affine::IDENTITY;
    for term in terms {
        let num = |i: usize| term.args.get(i).and_then(|&(a, b)| text.get(a..b)).and_then(units::number_any).unwrap_or(0.0);
        let len = |i: usize| term.args.get(i).and_then(|&(a, b)| text.get(a..b)).and_then(units::translation).map_or(0.0, |(inches, _)| inches);
        let step = match (term.name.as_str(), term.args.len()) {
            ("rotate", _) => {
                let (s, c) = num(0).sin_cos();
                Affine { a: c, b: -s, c: s, d: c, e: 0.0, f: 0.0 }
            }
            ("translate", _) => Affine { e: len(0), f: len(1), ..Affine::IDENTITY },
            ("scale", 1) => Affine { a: num(0), d: num(0), ..Affine::IDENTITY },
            ("scale", _) => Affine { a: num(0), d: num(1), ..Affine::IDENTITY },
            ("matrix", _) => Affine { a: num(0), b: num(1), c: num(2), d: num(3), e: len(4), f: len(5) },
            _ => Affine::IDENTITY,
        };
        map = map.then(&step);
    }
    [map.a, map.b, map.c, map.d, map.e, map.f].iter().all(|n| n.is_finite())
}

/// Whether the reader reads the term: a known name with its number of arguments, each a number or a length as it asks.
fn valid(text: &str, term: &Term) -> bool {
    let arg = |i: usize| term.args.get(i).and_then(|&(a, b)| text.get(a..b));
    let number = |i: usize| arg(i).is_some_and(|a| units::number_any(a).is_some());
    // A translation's coordinate: a length, or a plain number in hundredths of a millimetre, as the reader reads one (`units::translation`).
    let length = |i: usize| arg(i).is_some_and(|a| units::translation(a).is_some());
    match (term.name.as_str(), term.args.len()) {
        ("rotate" | "skewX" | "skewY", 1) => number(0),
        ("translate", 1) => length(0),
        ("translate", 2) => length(0) && length(1),
        ("scale", 1) => number(0),
        ("scale", 2) => number(0) && number(1),
        ("matrix", 6) => (0..4).all(number) && length(4) && length(5),
        _ => false,
    }
}

/// The list with its last translation moved by (`dx`, `dy`) inches, each coordinate in the unit it is written in, and every other byte of
/// the text as it was (`skewX (0.2) rotate (0.3) translate (5cm 4cm)` moved 1 cm right is `... translate (6cm 4cm)`); where the last
/// term is no translation, one is added after it, in `page` (the unit of the page's `fo:page-width`). `None` when a coordinate cannot be
/// written, and for text that is not a list.
pub(crate) fn translated(text: &str, dx: f64, dy: f64, page: LenUnit) -> Option<String> {
    let terms = parse_terms(text)?;
    let Some(last) = terms.last() else {
        return added(text, dx, dy, page);
    };
    // A translation is the term `translate` (its x and y) or a `matrix` (its e and f).
    let (x_at, y_at) = match (last.name.as_str(), last.args.len()) {
        ("translate", 1 | 2) => (0, 1),
        ("matrix", 6) => (4, 5),
        _ => return added(text, dx, dy, page),
    };
    let arg = |i: usize| last.args.get(i).and_then(|&(a, b)| Some((a, b, units::translation(text.get(a..b)?)?)));
    let (xa, xb, (x, x_unit)) = arg(x_at)?;
    let new_x = coordinate_text(x + dx, x_unit)?;
    // `translate (tx)` has no ty: it is 0 in the unit of tx, and moving it adds one.
    match arg(y_at) {
        Some((ya, yb, (y, y_unit))) => {
            let new_y = coordinate_text(y + dy, y_unit)?;
            let mut out = String::with_capacity(text.len() + 8);
            out.push_str(text.get(..xa)?);
            out.push_str(&new_x);
            out.push_str(text.get(xb..ya)?);
            out.push_str(&new_y);
            out.push_str(text.get(yb..)?);
            Some(out)
        }
        None => {
            let new_y = coordinate_text(dy, x_unit)?;
            let mut out = String::with_capacity(text.len() + 8);
            out.push_str(text.get(..xa)?);
            out.push_str(&new_x);
            out.push(' ');
            out.push_str(&new_y);
            out.push_str(text.get(xb..)?);
            Some(out)
        }
    }
}

/// A translation's coordinate written in the form it was read in: a length in its unit, or, for a plain number (hundredths of a millimetre, `units::translation`), a plain
/// number again, so that a move keeps the file's spelling.
fn coordinate_text(inches: f64, unit: Option<LenUnit>) -> Option<String> {
    match unit {
        Some(unit) => length_text(inches, unit),
        // The number of hundredths of a millimetre is the length of `inches` hundred times over in millimetres; the suffix is left off.
        None => length_text(inches * 100.0, LenUnit::Mm)?.strip_suffix("mm").map(str::to_owned),
    }
}

/// `text` with ` translate (<dx> <dy>)` after it.
fn added(text: &str, dx: f64, dy: f64, page: LenUnit) -> Option<String> {
    let (x, y) = (length_text(dx, page)?, length_text(dy, page)?);
    let sep = if text.trim().is_empty() { "" } else { " " };
    Some(format!("{}{sep}translate ({x} {y})", text.trim_end()))
}

/// The list as LibreOffice writes one for a turned shape: `rotate (<angle>) translate (<x> <y>)`, the angle in radians
/// as the shortest decimal that is the number, the place in `unit`.
pub(crate) fn turned(angle: f64, x: f64, y: f64, unit: LenUnit) -> Option<String> {
    if !angle.is_finite() {
        return None;
    }
    Some(format!("rotate ({angle}) translate ({} {})", length_text(x, unit)?, length_text(y, unit)?))
}

/// The list of a turned shape that is flipped as well: `scale (1 -1) rotate (<angle>) translate (<x> <y>)`. The reader gives the frame the turn `angle` and the flip `FlipY`
/// (the map's determinant is -1, [`crate::read::frame_read`]): the shape is flipped in its own frame and then turned, as the model has it (`own::local_to_parent`).
pub(crate) fn turned_flipped(angle: f64, x: f64, y: f64, unit: LenUnit) -> Option<String> {
    if !angle.is_finite() {
        return None;
    }
    Some(format!("scale (1 -1) rotate ({angle}) translate ({} {})", length_text(x, unit)?, length_text(y, unit)?))
}

/// **The list that places a 2-D frame** of size `size` whose centre is at `centre` (inches, y down the page), turned by `angle`, and flipped in its own frame first when `flipped`: [`turned`] or
/// [`turned_flipped`] with the frame's top-left corner taken through the flip and the turn, as the reader's map takes (0, 0) of the frame.
pub(crate) fn placing(angle: f64, centre: (f64, f64), (w, h): (f64, f64), flipped: bool, unit: LenUnit) -> Option<String> {
    let (s, c) = angle.sin_cos();
    if flipped {
        // The centre, (w/2, h/2) of the frame, goes through the flip and the turn.
        let (hx, hy) = (w / 2.0 * c - h / 2.0 * s, -w / 2.0 * s - h / 2.0 * c);
        turned_flipped(angle, centre.0 - hx, centre.1 - hy, unit)
    } else {
        // The centre less the turned half diagonal.
        let (hx, hy) = (w / 2.0 * c + h / 2.0 * s, -w / 2.0 * s + h / 2.0 * c);
        turned(angle, centre.0 - hx, centre.1 - hy, unit)
    }
}

/// Whether the linear part of the list (the product of its terms') has a negative determinant: the list flips the shape, by a `scale` with one negative
/// factor or a `matrix` that mirrors, an even number of them undoing each other. The reader reads such a flip as `FlipY`, and a list written anew would lose it.
pub(crate) fn flips_the_frame(text: &str, terms: &[Term]) -> bool {
    let negative = |v: f64| v < 0.0;
    let mut flipped = false;
    for term in terms {
        let num = |i: usize| term.args.get(i).and_then(|&(a, b)| text.get(a..b)).and_then(units::number_any).unwrap_or(0.0);
        // One factor scales both axes alike, which never flips; a turn, a shear and a translation have determinant 1.
        flipped ^= match (term.name.as_str(), term.args.len()) {
            ("scale", 2) => negative(num(0) * num(1)),
            ("matrix", 6) => negative(num(0) * num(3) - num(1) * num(2)),
            _ => false,
        };
    }
    flipped
}

/// Whether a list of terms shears or scales a shape beyond what `rotate` and `translate` say (`skewX`, `skewY`, `scale`, `matrix`): what a
/// regeneration of the list drops, with one note.
pub(crate) fn has_more_than_a_turn(terms: &[Term]) -> bool {
    terms.iter().any(|t| !matches!(t.name.as_str(), "rotate" | "translate"))
}

/// [`has_more_than_a_turn`] for a list written again with the flip it holds: a `scale` of factors 1 and -1 is that flip, and nothing is dropped.
pub(crate) fn has_more_than_a_turn_and_mirrors(text: &str, terms: &[Term]) -> bool {
    let unit = |&(a, b): &(usize, usize)| text.get(a..b).and_then(units::number_any).is_some_and(|v| (v.abs() - 1.0).abs() <= 1e-9);
    terms.iter().any(|t| match t.name.as_str() {
        "rotate" | "translate" => false,
        "scale" => !t.args.iter().all(unit),
        _ => true,
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/transform/tests.rs"]
mod tests;
