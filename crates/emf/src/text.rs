//! Letters as EMF text where a GDI font can say them, else outlines.
//!
//! **When a run is text**: its letters and glyphs are one for one in reading order and are the face's own, its colour is opaque, it is neither stretched, mirrored
//! nor slanted, it has no made-up bold or slant, every glyph stands on one baseline and its em is at least a twip. GDI text in `GM_COMPATIBLE` mode can turn but
//! not mirror, slant or stretch, so any other run answers `false` and the walk draws its outlines.
//! **Where the letters go**: each advance comes from the rounded places of the glyphs, not from rounded steps, so that a paster that draws another face keeps every
//! letter where DiaCraft laid it; a control character splits the run, and each piece is its own record.
//! **A run above 12 pt** is in units of a whole number d of twips between two `EMR_SETVIEWPORTEXTEX`, because the reference app's Ungroup reads no font
//! height above 240 logical units. **The box of each text record** (`Bounds`) is the piece's own cell in device pixels, whatever d is, because that
//! Ungroup places the text by it.

mod piece;
mod written;

pub(crate) use written::Written;

use diacraft_color::Rgba;
use diacraft_render::{GenericFamily, TextRun, generic_family};
use kurbo::{Affine, Point};

use crate::limits::{MAX_TEXT_UNITS, MAX_TWIPS};
use crate::num::{TextCell, advances, color_ref, round_within, text_units};
use crate::records::{Out, ty};
use crate::target::EmfTarget;
use piece::Piece;

/// The most UTF-16 units of a face's family name a `LogFont` holds, its NUL aside.
const MAX_FAMILY_UNITS: usize = 31;
/// `DesignVector`'s signature (MS-EMF §2.2.3).
const DESIGN_VECTOR: u32 = 0x0800_7664;
/// `PitchAndFamily` for a monospace, a serif and any other face (MS-WMF §2.2.2.14).
const MODERN_FIXED: u8 = 0x31;
const ROMAN_VARIABLE: u8 = 0x12;
const SWISS_VARIABLE: u8 = 0x22;
/// `EmrText`'s offset to the string, from the record's start (MS-EMF §2.3.5.8, §2.2.5).
const OFF_STRING: usize = 76;

/// A font the writer makes: what its `LogFont` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FontKey {
    height: i32,
    escapement: i32,
    weight: i32,
    italic: bool,
    pitch: u8,
    family: Vec<u16>,
}

/// A glyph checked for text: its character, and its place along the baseline from the first glyph, in twips.
struct Letter {
    c: char,
    origin: Point,
    along: f64,
    advance: f64,
}

/// `PitchAndFamily` of the face named `family`: the generic family a paster falls back on.
fn pitch_and_family(family: &str) -> u8 {
    match generic_family(family) {
        GenericFamily::Monospace => MODERN_FIXED,
        GenericFamily::Serif => ROMAN_VARIABLE,
        GenericFamily::SansSerif => SWISS_VARIABLE,
    }
}

/// `EMR_EXTCREATEFONTINDIRECTW` of `key` in `slot`, in its `LogFontExDv` form: 368 bytes.
pub(crate) fn write_font(out: &mut Out, slot: u32, key: &FontKey) {
    let Some(mut r) = out.rec(ty::EXTCREATEFONTINDIRECTW, 4 + 92 + 256 + 8) else {
        return;
    };
    r.u32(slot);
    r.i32(key.height).i32(0).i32(key.escapement).i32(key.escapement).i32(key.weight);
    // Italic, underline, strike-out, DEFAULT_CHARSET, and the default precisions and quality.
    r.bytes(&[u8::from(key.italic), 0, 0, 1, 0, 0, 0, key.pitch]);
    for i in 0..32 {
        r.u16(key.family.get(i).copied().unwrap_or(0));
    }
    // The full name, the style and the script, all empty.
    r.zeros(256);
    r.u32(DESIGN_VECTOR).u32(0);
}

/// Draws `w` again in `color`: its font, the colour and its records, as it was first written.
///
/// A run in units above a twip is drawn between the map of its units and the map back to twips, with a font made after the one and
/// let go before the other: the same `LogFont` can mean two sizes under two maps (14 pt and 28 pt are both 140 units high), so no font is carried
/// across a change of the map. A run of control characters alone has no pieces and writes nothing, the map among it.
pub(crate) fn redraw(t: &mut EmfTarget, w: &Written, color: Rgba) {
    if w.pieces.is_empty() {
        return;
    }
    let scaled = w.unit > 1;
    if scaled {
        t.release_font();
        t.set_text_units(w.unit.unsigned_abs());
    }
    for piece in &w.pieces {
        t.select_font(w.key.clone());
        t.set_text_color(color_ref(color));
        write_text(t, piece, w.unit);
    }
    if scaled {
        t.release_font();
        t.set_text_units(1);
    }
}

/// The run's letters, or `None` when it is not one glyph to a letter in reading order, in the face's own glyphs, on one baseline.
fn letters(run: &TextRun<'_>, len: f64) -> Option<Vec<Letter>> {
    let first = run.glyphs.first()?;
    let mut out = Vec::with_capacity(run.glyphs.len());
    let mut previous_end = 0usize;
    for (i, g) in run.glyphs.iter().enumerate() {
        if g.chars.end.checked_sub(g.chars.start) != Some(1) || (i > 0 && g.chars.start < previous_end) {
            return None;
        }
        previous_end = g.chars.end;
        let text = run.source.slice(&g.chars)?;
        let mut chars = text.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return None;
        };
        if !(g.x.is_finite() && g.y.is_finite() && g.advance.is_finite()) {
            return None;
        }
        if !c.is_control() && (g.gid == 0 || run.face.glyph_for(c) != g.gid) {
            return None;
        }
        if ((g.y - first.y) * len).abs() > 0.5 {
            return None;
        }
        out.push(Letter { c, origin: Point::new(g.x, g.y), along: (g.x - first.x) * len, advance: g.advance * len });
    }
    Some(out)
}

/// The pieces of the run between its control characters, each at most [`MAX_TEXT_UNITS`] units: `to_twips` takes the block's frame to twips,
/// and `unit` is the twips to a unit of the run. Every place is rounded once, from the unrounded twips, and none lies past
/// [`MAX_TWIPS`] in twips.
fn pieces(letters: &[Letter], to_twips: Affine, unit: i32) -> Option<Vec<Piece>> {
    let unit = f64::from(unit);
    let in_units = |twips: f64| round_within(twips / unit, MAX_TWIPS / unit);
    let mut out = Vec::new();
    let mut group: Vec<&Letter> = Vec::new();
    let mut units = 0usize;
    let close = |group: &mut Vec<&Letter>, out: &mut Vec<Piece>| -> Option<()> {
        let Some(head) = group.first() else {
            return Some(());
        };
        let at = to_twips * head.origin;
        let at = [in_units(at.x)?, in_units(at.y)?];
        let mut places = Vec::with_capacity(group.len());
        for l in group.iter() {
            places.push(in_units(l.along - head.along)?);
        }
        let tail = group.last()?;
        let end = in_units(tail.along - head.along + tail.advance)?;
        let steps = advances(&places, end);
        let mut piece = Piece { at, units: Vec::new(), advances: Vec::new(), bounds: [0; 4] };
        for (l, a) in group.iter().zip(steps) {
            let mut buf = [0u16; 2];
            for (k, u) in l.c.encode_utf16(&mut buf).iter().enumerate() {
                piece.units.push(*u);
                // A pair's first unit takes the advance and its second none (the reader adds them).
                piece.advances.push(if k == 0 { a } else { 0 });
            }
        }
        out.push(piece);
        group.clear();
        Some(())
    };
    for l in letters {
        if l.c.is_control() {
            close(&mut group, &mut out)?;
            units = 0;
            continue;
        }
        let n = l.c.len_utf16();
        if units + n > MAX_TEXT_UNITS {
            close(&mut group, &mut out)?;
            units = 0;
        }
        group.push(l);
        units += n;
    }
    close(&mut group, &mut out)?;
    Some(out)
}

/// Writes `run` as text and answers `true`, or answers `false` and writes nothing. `to_px` takes paper inches to twips.
#[expect(clippy::cast_possible_truncation, reason = "atan2's angle in tenths of a degree is within ±1800 when finite")]
pub(crate) fn write_run(t: &mut EmfTarget, run: &TextRun<'_>, to_px: Affine) -> bool {
    let face = run.face;
    let family: Vec<u16> = face.family().encode_utf16().collect();
    if face.is_null()
        || face.is_broken()
        || family.is_empty()
        || family.len() > MAX_FAMILY_UNITS
        || face.family().chars().any(char::is_control)
        || run.color.a != 255
        || !run.x_scale.is_finite()
        || (run.x_scale - 1.0).abs() > 1.0e-6
        // A made-up bold or slant (the renderer hands it over with the run) is no GDI font's to say: its outlines draw it.
        || !(run.embolden == 0.0 && run.slant == 0.0)
    {
        return false;
    }
    // The block's frame to twips: a turn and an even scale, with no mirror and no slant.
    let to_twips = to_px * run.to_paper;
    let [a, b, c, d, _, _] = to_twips.as_coeffs();
    let len = a.hypot(b);
    if !(len.is_finite() && len > 0.0) || (c - b).abs() > 1.0e-6 * len || (d + a).abs() > 1.0e-6 * len {
        return false;
    }
    let em = run.size * len;
    if !(em.is_finite() && em >= 1.0) {
        return false;
    }
    let Some(em) = round_within(em, MAX_TWIPS) else {
        return false;
    };
    let (unit, height) = text_units(em);
    let Some(letters) = letters(run, len) else {
        return false;
    };
    let Some(mut pieces) = pieces(&letters, to_twips, unit) else {
        return false;
    };
    // The baseline's angle in tenths of a degree, counterclockwise as seen, 0 to 3599.
    let tenths = ((-b).atan2(a).to_degrees() * 10.0).round();
    let escapement = if tenths.is_finite() { (tenths as i32).rem_euclid(3600) } else { 0 };
    // Each piece's cell in device pixels, from what its record and font will hold and the face's own line.
    let (ascent, descent) = (face.ascent_share(), face.descent_share());
    for p in &mut pieces {
        p.bounds = TextCell { at: p.at, length: p.length(), unit, height, escapement, ascent, descent }.bounds();
    }
    let weight = if face.weight() == 0 { 400 } else { i32::from(face.weight()) };
    let key = FontKey { height: -height, escapement, weight, italic: face.is_italic(), pitch: pitch_and_family(face.family()), family };
    let written = Written { key, pieces, unit, color: run.color };
    // In an EMF+ Dual file a run is GDI only, in a GetDC section, as the reference app writes its own text:
    // both kinds of player draw it once, and there is no EMF+ text.
    t.gdi_only();
    redraw(t, &written, run.color);
    let bbox = written.bbox();
    t.scene.text(written, bbox);
    true
}

/// `EMR_EXTTEXTOUTW` of one piece, in units of `unit` twips.
// Gives the string offset.
#[expect(clippy::cast_possible_truncation, reason = "OFF_STRING is a constant record offset that fits u32")]
fn write_text(t: &mut EmfTarget, piece: &Piece, unit: i32) {
    let n = piece.units.len();
    let string = (n * 2).next_multiple_of(4);
    // The reader keeps and reads each letter.
    if !t.out.charge_reader(n as u64, n as u64) {
        return;
    }
    let Some(mut r) = t.out.rec(ty::EXTTEXTOUTW, OFF_STRING - 8 + string + n * 4) else {
        return;
    };
    // The piece's own cell in device pixels, not the whole picture: the reference diagramming program's Ungroup reads it.
    let [left, top, right, bottom] = piece.bounds;
    r.i32(left).i32(top).i32(right).i32(bottom);
    // GM_COMPATIBLE, and hundredths of a millimetre to a unit on each axis: `unit` × 2540 / 1440, whose product is exact in `f32` for every unit.
    let scale = f32::from(u16::try_from(unit).unwrap_or(1)) * 2540.0 / 1440.0;
    r.u32(1).f32(scale).f32(scale);
    let count = u32::try_from(n).unwrap_or(0);
    r.i32(piece.at[0]).i32(piece.at[1]).u32(count).u32(OFF_STRING as u32).u32(0);
    r.i32(0).i32(0).i32(0).i32(0);
    r.u32(u32::try_from(OFF_STRING + string).unwrap_or(0));
    for u in &piece.units {
        r.u16(*u);
    }
    r.zeros(string - n * 2);
    for a in &piece.advances {
        r.i32(*a);
    }
    drop(r);
    t.painted = true;
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/text/tests.rs"]
mod tests;
