//! Colours: `#rrggbb` and its kin, hue, saturation and value, and names in a colour scheme.

use diacraft_color::{Rgba, css_named, hex_digit, x11_named};

use crate::value::leading_number;

/// The longest colour that is looked at, in bytes: a name or numbers with room to spare.
const MAX_COLOUR_BYTES: usize = 256;

/// What a colour value paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    /// `transparent` and the names like it: nothing is drawn.
    Nothing,
    Colour(Rgba),
}

/// The list a colour name is looked up in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scheme {
    X11,
    Svg,
    /// A scheme DiaCraft holds no table of.
    Other,
}

impl Scheme {
    /// The scheme a `colorscheme` names; unset, it is X11.
    pub(crate) fn of(name: Option<&str>) -> Scheme {
        match name.map(str::trim) {
            None | Some("") => Scheme::X11,
            Some(name) if name.eq_ignore_ascii_case("x11") => Scheme::X11,
            Some(name) if name.eq_ignore_ascii_case("svg") => Scheme::Svg,
            Some(_) => Scheme::Other,
        }
    }

    fn look_up(self, name: &str) -> Option<Paint> {
        if name.eq_ignore_ascii_case("transparent") {
            return Some(Paint::Nothing);
        }
        let rgb = match self {
            Scheme::X11 if ["none", "invis"].iter().any(|word| name.eq_ignore_ascii_case(word)) => return Some(Paint::Nothing),
            Scheme::X11 => x11_named(name),
            // The SVG scheme is the CSS names but the one CSS added after it.
            Scheme::Svg => css_named(name).filter(|_| !name.eq_ignore_ascii_case("rebeccapurple")),
            Scheme::Other => None,
        };
        rgb.map(|[r, g, b]| Paint::Colour(Rgba::rgb(r, g, b)))
    }
}

/// The first colour of `text`, and whether the text is a list of colours, of which only that one is used. `None` when it is no colour.
pub(crate) fn read(text: &str, scheme: Scheme) -> Option<(Paint, bool)> {
    let first = text.split([':', ';']).next().unwrap_or(text);
    Some((single(first, scheme)?, first.len() < text.len()))
}

fn single(text: &str, scheme: Scheme) -> Option<Paint> {
    let text = text.trim();
    if text.len() > MAX_COLOUR_BYTES {
        return None;
    }
    if let Some(digits) = text.strip_prefix('#') {
        return hex(digits.as_bytes()).map(Paint::Colour);
    }
    if let Some(path) = text.strip_prefix('/') {
        return match path.split_once('/') {
            Some(("", name)) => scheme.look_up(name),
            Some((named, name)) => Scheme::of(Some(named)).look_up(name),
            None => Scheme::X11.look_up(path),
        };
    }
    if text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '+' | '-'))
        && let Some(colour) = hue(text)
    {
        return Some(Paint::Colour(colour));
    }
    scheme.look_up(text)
}

/// The digits of `#rgb`, or of `#rrggbb` and `#rrggbbaa`, whose pairs may have white space between them.
pub(crate) fn hex(digits: &[u8]) -> Option<Rgba> {
    if let [r, g, b] = digits {
        let double = |byte: &u8| hex_digit(*byte).map(|digit| digit * 17);
        return Some(Rgba::rgb(double(r)?, double(g)?, double(b)?));
    }
    let mut channels = [0, 0, 0, 255];
    let mut found = 0_usize;
    let mut rest = digits.trim_ascii();
    while let [high, low, after @ ..] = rest {
        *channels.get_mut(found)? = hex_digit(*high)? << 4 | hex_digit(*low)?;
        found += 1;
        rest = after.trim_ascii_start();
    }
    let [r, g, b, a] = channels;
    (rest.is_empty() && found >= 3).then_some(Rgba::rgba(r, g, b, a))
}

/// Hue, saturation and value, with an opacity or without: numbers from 0 to 1 with commas or white space between them.
fn hue(text: &str) -> Option<Rgba> {
    let mut parts = [0.0, 0.0, 0.0, 1.0];
    let mut found = 0_usize;
    let mut rest = text;
    while !rest.is_empty() {
        let (value, after) = leading_number(rest)?;
        let separated = after.trim_start_matches(|c: char| c == ',' || c.is_ascii_whitespace());
        if !(0.0..=1.0).contains(&value) || (separated.len() == after.len() && !after.is_empty()) {
            return None;
        }
        *parts.get_mut(found)? = value;
        found += 1;
        rest = separated;
    }
    let [h, s, v, a] = parts;
    (found >= 3).then(|| {
        let [r, g, b] = hsv_to_rgb(h, s, v);
        Rgba::rgba(r, g, b, channel(a))
    })
}

/// A share from 0 to 1 as a byte, halves up.
fn channel(share: f64) -> u8 {
    (share * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
}

/// The colour of hue `h`, saturation `s` and value `v`, each from 0 to 1.
pub(crate) fn hsv_to_rgb(h: f64, s: f64, v: f64) -> [u8; 3] {
    let sixths = h * 6.0;
    let sector = sixths.floor();
    let into = sixths - sector;
    let (low, falling, rising) = (v * (1.0 - s), v * (1.0 - s * into), v * (1.0 - s * (1.0 - into)));
    let (r, g, b) = match sector as u8 {
        1 => (falling, v, low),
        2 => (low, v, rising),
        3 => (low, falling, v),
        4 => (rising, low, v),
        5 => (v, low, falling),
        // A whole turn is the hue it started from.
        _ => (v, rising, low),
    };
    [channel(r), channel(g), channel(b)]
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/colour/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/dot/src/colour/kani_proofs.rs"]
mod kani_proofs;
