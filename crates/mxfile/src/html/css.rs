//! What a label's attributes say: the `style` attribute's seven properties, the colours, the sizes of `font`, and a link's address (S-R25).
//!
//! **Only what the table of S-R25 names is read.** In a `style` attribute that is `font-family`, `font-size` (px, pt, and em of the label's size), `color`, `font-weight` (bold at
//! 600 and above, or `bold`), `font-style` (`italic`), `text-decoration` (`underline`, `line-through`) and `text-align` (on a block); every other property is skipped, and a value
//! that is not understood changes nothing. Nothing is evaluated and nothing is fetched: a `url(...)` or an `expression(...)` is a value no property here takes.
//!
//! **Linear.** A `style` is walked once, a piece at a time, and its pieces are read in the length they have: no piece is looked at twice. The label reader charges the bytes of a
//! style before it calls [`apply`].

use std::sync::Arc;

use crate::read::decode::keep_char;
use crate::style::colour::{Spec, parse as parse_colour};

use super::{Align, Link, Rgb, RunFmt};

/// The longest a family name is kept, in characters: a font name is short, and a run's format is compared as often as its text changes.
pub(super) const MAX_FAMILY_CHARS: usize = 128;

/// The longest address of a link that is kept, in bytes: 32 KiB. **A choice of ours**: the address becomes a cell of the model, and a real link is a few hundred bytes.
pub(super) const MAX_LINK_BYTES: usize = 32 * 1024;

/// The sizes in px that `font size` 1 to 7 stand for: HTML maps them to the keywords `x-small` to `xxx-large`, and CSS scales those by 3/4, 8/9, 1, 6/5, 3/2, 2 and 3 of
/// `medium`, which a browser takes as 16 px (S-R25; 14.2 is 14.22 as the specification states it).
const HTML_SIZES: [f64; 7] = [12.0, 14.2, 16.0, 19.2, 24.0, 32.0, 48.0];

/// What a label's `style` attribute is read against.
pub(super) struct Ctx {
    /// The label's own font size, for `em`.
    pub(super) base_px: f64,
    /// The largest size a run is given.
    pub(super) max_px: f64,
    /// Whether the element is a block, whose `text-align` is the paragraph's.
    pub(super) block: bool,
}

/// The size in px of `font size` `size`: 12, 14.2, 16, 19.2, 24, 32 and 48 for 1 to 7, and the nearest end for a size outside them (HTML clamps a legacy size to 1 to 7).
pub(crate) fn html_font_px(size: i32) -> f64 {
    let index = usize::try_from(size.clamp(1, 7).saturating_sub(1)).unwrap_or(0);
    HTML_SIZES.get(index).copied().unwrap_or(16.0)
}

/// The number a `font size` attribute gives, by HTML's rules for a legacy font size: white space at the start is skipped; a leading `+` or `-` makes the number relative to 3; the
/// digits that follow are the number and anything after them is ignored; no digit is no size (`None`). The result is not clamped (that is [`html_font_px`]'s).
pub(crate) fn legacy_font_size(value: &str) -> Option<i32> {
    let text = value.trim_start_matches([' ', '\t', '\n', '\x0C', '\r']);
    let (sign, digits) = match text.as_bytes().first() {
        Some(b'+') => (1_i64, text.get(1..)?),
        Some(b'-') => (-1_i64, text.get(1..)?),
        _ => (0_i64, text),
    };
    let end = digits.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(digits.len());
    let n = digits.get(..end).filter(|d| !d.is_empty())?;
    let number = n.bytes().fold(0_i64, |acc, b| acc.saturating_mul(10).saturating_add(i64::from(b - b'0')).min(1_000_000));
    let size = if sign == 0 { number } else { 3_i64.saturating_add(sign.saturating_mul(number)) };
    i32::try_from(size).ok()
}

/// The first family of a `font-family` list or of a `face`: the name up to the first comma outside quotes, quotes removed, at most [`MAX_FAMILY_CHARS`] characters; `None` when
/// there is none.
pub(crate) fn first_family(value: &str) -> Option<Arc<str>> {
    let text = value.trim();
    let name = match text.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let inner = text.get(1..)?;
            inner.split(quote).next()?
        }
        _ => text.split(',').next()?,
    };
    // A name is kept with no character that XML cannot hold, so that what the model is given as a font is written in any file.
    let name: String = name.trim().chars().filter(|c| keep_char(*c)).take(MAX_FAMILY_CHARS).collect();
    if name.is_empty() {
        return None;
    }
    Some(Arc::from(name))
}

/// The value without a trailing `!important`.
fn plain_value(value: &str) -> &str {
    let v = value.trim();
    match v.rfind('!') {
        Some(at) if v.get(at.saturating_add(1)..).is_some_and(|rest| rest.trim().eq_ignore_ascii_case("important")) => {
            v.get(..at).unwrap_or(v).trim_end()
        }
        _ => v,
    }
}

/// A CSS length as px: `12px`, `9pt` (4/3 px each) or `1.5em` (of `base_px`); a unit this reader does not take, a number that is not one and a size that is not above 0 give
/// `None`. The result is at most `max_px`.
pub(super) fn length_px(value: &str, base_px: f64, max_px: f64) -> Option<f64> {
    let v = value.trim();
    let split = v.bytes().position(|b| !(b.is_ascii_digit() || b == b'.' || b == b'+')).unwrap_or(v.len());
    let number: f64 = v.get(..split)?.parse().ok()?;
    let factor = match v.get(split..)?.to_ascii_lowercase().as_str() {
        "px" => 1.0,
        "pt" => 4.0 / 3.0,
        "em" => base_px,
        _ => return None,
    };
    let px = number * factor;
    (px.is_finite() && px > 0.0).then(|| px.min(max_px))
}

/// Whether a `font-weight` is bold: `bold` and `bolder`, or a number of 600 and above; `normal`, `lighter` and a number below 600 are not; anything else is no answer.
fn weight_is_bold(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "bold" | "bolder" => Some(true),
        "normal" | "lighter" => Some(false),
        other => other.parse::<f64>().ok().filter(|w| w.is_finite()).map(|w| w >= 600.0),
    }
}

/// What a `text-align` says, for a block.
fn align_of(value: &str) -> Option<Align> {
    match value.to_ascii_lowercase().as_str() {
        "left" | "start" => Some(Align::Left),
        "center" => Some(Align::Center),
        "right" | "end" => Some(Align::Right),
        _ => None,
    }
}

/// Applies the declarations of `style` to `fmt` and, for a block, `align`: the seven properties of S-R25, in order (a later declaration of one wins), and nothing else.
pub(super) fn apply(style: &str, ctx: &Ctx, fmt: &mut RunFmt, align: &mut Option<Align>) {
    for piece in style.split(';') {
        let Some((name, value)) = piece.split_once(':') else { continue };
        let value = plain_value(value);
        if value.is_empty() {
            continue;
        }
        declare(name.trim(), value, ctx, fmt, align);
    }
}

/// One declaration.
fn declare(name: &str, value: &str, ctx: &Ctx, fmt: &mut RunFmt, align: &mut Option<Align>) {
    let is = |wanted: &str| name.eq_ignore_ascii_case(wanted);
    if is("font-family") {
        if let Some(family) = first_family(value) {
            fmt.family = Some(family);
        }
    } else if is("font-size") {
        fmt.size_px = length_px(value, ctx.base_px, ctx.max_px).or(fmt.size_px);
    } else if is("color") {
        fmt.color = colour(value).or(fmt.color);
    } else if is("font-weight") {
        fmt.bold = weight_is_bold(value).or(fmt.bold);
    } else if is("font-style") {
        fmt.italic = italic_of(value).or(fmt.italic);
    } else if is("text-decoration") || is("text-decoration-line") {
        decorate(value, fmt);
    } else if is("text-align") && ctx.block {
        *align = align_of(value).or(*align);
    }
}

/// `italic` and `oblique` are italic and `normal` is not; anything else is no answer.
fn italic_of(value: &str) -> Option<bool> {
    let lower = value.to_ascii_lowercase();
    match lower.split_whitespace().next()? {
        "italic" | "oblique" => Some(true),
        "normal" => Some(false),
        _ => None,
    }
}

/// `underline` and `line-through` turn their decoration on; `none` turns nothing off (a decoration an ancestor draws is drawn through its children).
fn decorate(value: &str, fmt: &mut RunFmt) {
    for word in value.split_whitespace() {
        if word.eq_ignore_ascii_case("underline") {
            fmt.underline = Some(true);
        } else if word.eq_ignore_ascii_case("line-through") {
            fmt.strike = Some(true);
        }
    }
}

/// The colour a CSS value says, by the one parser a style's colours are read with (S-R17): every form it reads, and the first colour of `light-dark()`. The opacity is not read.
/// `transparent`, a keyword that names a colour by a cell (`default`, `inherit` and the rest) and anything else are no colour.
pub(super) fn colour(value: &str) -> Option<Rgb> {
    let v = value.trim();
    if v.eq_ignore_ascii_case("transparent") {
        return None;
    }
    match parse_colour(v)? {
        Spec::Colour(c) => Some(Rgb::new(c.r, c.g, c.b)),
        _ => None,
    }
}

/// The address of a link, as S-R25 keeps it: with the white space browsers ignore taken out (the ends, and tabs and line feeds inside, so that `java<tab>script:` is what it is),
/// an `http:`, `https:` or `mailto:` address, or `data:page/id,` and a page's id. `None` for any other scheme, for no scheme, and for an address past [`MAX_LINK_BYTES`].
pub(crate) fn link_of(href: &str) -> Option<Link> {
    if href.len() > MAX_LINK_BYTES.saturating_mul(2) {
        return None;
    }
    let cleaned: String = href.trim_matches(|c: char| c <= ' ').chars().filter(|c| !matches!(c, '\t' | '\n' | '\r') && keep_char(*c)).collect();
    if cleaned.len() > MAX_LINK_BYTES {
        return None;
    }
    let scheme_end = cleaned.find(':')?;
    let scheme = cleaned.get(..scheme_end)?.to_ascii_lowercase();
    match scheme.as_str() {
        "http" | "https" | "mailto" => Some(Link::Url(cleaned)),
        "data" => {
            let rest = cleaned.get(scheme_end.saturating_add(1)..)?;
            let id = rest.get(..8).filter(|p| p.eq_ignore_ascii_case("page/id,")).and_then(|_| rest.get(8..))?;
            (!id.is_empty()).then(|| Link::Page(id.to_owned()))
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/html/css/tests.rs"]
mod tests;
