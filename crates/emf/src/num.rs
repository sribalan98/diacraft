//! Small number rules the whole writer shares: rounding, colours, sizes. Integer and one-float functions, each a candidate for a Kani proof.

use diacraft_color::Rgba;

use crate::limits::{MAX_LOW_TWIPS_PER_UNIT, MAX_TEXT_HEIGHT, TWIPS_PER_PIXEL};

/// The cell of one text record, in what the record and its font hold: the record's `Bounds` is [`TextCell::bounds`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextCell {
    /// The reference point, in the run's units.
    pub(crate) at: [i32; 2],
    /// The sum of the piece's advances, in the run's units: the cell's length along the baseline.
    pub(crate) length: i64,
    /// The twips to a unit of the run, `d`: 1 up to 12 pt.
    pub(crate) unit: i32,
    /// The font's height in the run's units, either sign: its size is the em.
    pub(crate) height: i32,
    /// The baseline's angle, the font's `Escapement`: tenths of a degree, counterclockwise as seen.
    pub(crate) escapement: i32,
    /// The face's ascent above the baseline and descent below it, as shares of the em (`Face::ascent_share`, `Face::descent_share`).
    pub(crate) ascent: f64,
    pub(crate) descent: f64,
}

impl TextCell {
    /// The box of the cell in device pixels, 15 twips each: the four corners P + s b + t v, P the reference point in twips, s
    /// from 0 to the length and t from the ascent to minus the descent (both times the em in twips), b along the baseline and v towards the
    /// letters' tops, y down. Left and top are the floor of the corners' least x and y, right and bottom the ceiling of their greatest; a
    /// corner within 10⁻⁹ of a whole pixel counts as on it. Not clamped to the picture. A share whose product with the em is not a finite number
    /// counts as 0, and an edge past `i32` stops at it.
    #[expect(clippy::cast_precision_loss, reason = "a piece's advance sum is far below 2^53")]
    pub(crate) fn bounds(self) -> [i32; 4] {
        let d = f64::from(self.unit);
        let em = f64::from(self.height.unsigned_abs()) * d;
        let share = |s: f64| {
            let scaled = s * em;
            if scaled.is_finite() { scaled } else { 0.0 }
        };
        let (up, down) = (share(self.ascent), share(self.descent));
        let along = self.length as f64 * d;
        let at = [f64::from(self.at[0]) * d, f64::from(self.at[1]) * d];
        let (sin, cos) = (f64::from(self.escapement) * std::f64::consts::PI / 1800.0).sin_cos();
        let px = f64::from(TWIPS_PER_PIXEL);
        let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for s in [0.0, along] {
            for t in [up, -down] {
                // Along the baseline b = (cos, -sin), towards the tops v = (-sin, -cos).
                let (x, y) = ((at[0] + s * cos - t * sin) / px, (at[1] - s * sin - t * cos) / px);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
        [pixel_edge(x0, f64::floor), pixel_edge(y0, f64::floor), pixel_edge(x1, f64::ceil), pixel_edge(y1, f64::ceil)]
    }
}

/// `v` rounded half away from zero to a whole number, or `None` when it is not finite or lies past `limit` either way. Never wraps.
#[expect(clippy::cast_possible_truncation, reason = "the rounded value is finite and its magnitude is checked to be at most i32::MAX")]
pub(crate) fn round_within(v: f64, limit: f64) -> Option<i32> {
    if !v.is_finite() {
        return None;
    }
    // `f64::round` rounds half away from zero, as every rounding of the spec does.
    let r = v.round();
    if r.abs() > limit || r.abs() > f64::from(i32::MAX) {
        return None;
    }
    Some(r as i32)
}

/// A `ColorRef` (MS-WMF §2.2.2.8): the bytes red, green, blue and 0, as a little-endian `u32`.
pub(crate) fn color_ref(c: Rgba) -> u32 {
    u32::from(c.r) | (u32::from(c.g) << 8) | (u32::from(c.b) << 16)
}

/// One channel of a colour of alpha `a` laid over an opaque channel `under` (source over destination): (a × c + (255 − a) × under) / 255,
/// rounded to the nearest whole number. A sum over 255 never ends in a half, so no rounding rule is needed for ties.
pub(crate) fn over_channel(c: u8, a: u8, under: u8) -> u8 {
    let (c, a, d) = (u32::from(c), u32::from(a), u32::from(under));
    // At most 255 × 255, so nothing wraps; the result is at most 255.
    let sum = a * c + (255 - a) * d;
    u8::try_from((2 * sum + 255) / 510).unwrap_or(u8::MAX)
}

/// `c` laid over the opaque colour `under`: an opaque colour, each channel by [`over_channel`] (as amended).
pub(crate) fn over(c: Rgba, under: Rgba) -> Rgba {
    Rgba { r: over_channel(c.r, c.a, under.r), g: over_channel(c.g, c.a, under.g), b: over_channel(c.b, c.a, under.b), a: 255 }
}

/// `n` bytes rounded up to a whole number of 4-byte words, or `None` past `u32`.
pub(crate) fn padded(n: usize) -> Option<usize> {
    let p = n.checked_add(3)? & !3usize;
    u32::try_from(p).ok()?;
    Some(p)
}

/// The frame's edge in hundredths of a millimetre for `pixels` at 96 to the inch: round(pixels × 2540 / 96), half away from zero.
pub(crate) fn frame_edge(pixels: u32) -> i32 {
    let hundredths = (u64::from(pixels) * 2540 + 48) / 96;
    i32::try_from(hundredths).unwrap_or(i32::MAX)
}

/// The slot of the next object of a kind whose slots are `first` and `first + 1`: the other of the one in use, else `first`.
pub(crate) fn next_slot(first: u32, current: Option<u32>) -> u32 {
    match current {
        Some(s) if s == first => first.saturating_add(1),
        _ => first,
    }
}

/// The units of a run of text whose em is `em` whole twips: the twips to a unit, `d`, and the height of the run's font in those
/// units, `h`.
///
/// Up to [`MAX_TEXT_HEIGHT`] twips (12 pt) `d` is 1 and `h` is `em`, and so it is past [`MAX_LOW_TWIPS_PER_UNIT`] times that (1,200 pt), where
/// the run keeps twips as a run of 12 pt does. Between, `d` is the smallest whole number from `low`, `em` over 240 rounded up, to 2 × `low` + 2
/// that divides `em`, so that `h` × `d` is `em` and the size is exact, or `low` when none does. `h` is `em` / `d` rounded half away from zero and
/// is never above 240.
pub(crate) fn text_units(em: i32) -> (i32, i32) {
    if em <= MAX_TEXT_HEIGHT || em > MAX_TEXT_HEIGHT * MAX_LOW_TWIPS_PER_UNIT {
        return (1, em);
    }
    let low = (em - 1) / MAX_TEXT_HEIGHT + 1;
    // `em` is past 240, so `low` is at least 2 and no divisor is 0.
    let d = (low..=2 * low + 2).find(|d| em % d == 0).unwrap_or(low);
    // Halves up, and `em` and `d` are positive; `em` is at most 24,000, so nothing wraps.
    (d, (2 * em + d) / (2 * d))
}

/// `v` pixels taken to a whole pixel by `to` (the floor or the ceiling), `v` counting as whole within 10⁻⁹ of a whole number, and within
/// `i32`; 0 for a value that is not a number.
#[expect(clippy::cast_possible_truncation, reason = "the value is clamped to i32::MIN to i32::MAX")]
fn pixel_edge(v: f64, to: fn(f64) -> f64) -> i32 {
    let near = v.round();
    let v = if (v - near).abs() <= 1.0e-9 { near } else { v };
    let e = to(v);
    if e.is_nan() {
        return 0;
    }
    // `as` saturates at the ends of `i32`, and the clamp says so.
    e.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

/// The advances of text from places along the baseline: `places` are the rounded places of each glyph from the first, `end` the
/// rounded end of the last. The advance of each is the next one's place less its own, and of the last the end less its place: rounding the
/// places, not the steps, keeps the error from adding up.
pub(crate) fn advances(places: &[i32], end: i32) -> Vec<i32> {
    let mut out = Vec::with_capacity(places.len());
    for (i, at) in places.iter().enumerate() {
        let next = places.get(i + 1).copied().unwrap_or(end);
        out.push(next.saturating_sub(*at));
    }
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/num/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/emf/src/num/kani_proofs.rs"]
mod kani_proofs;
