//! Room, glyph lookup, placement and painting of a metafile's text items.

use std::collections::HashMap;
use std::time::Duration;

use diacraft_fonts::{Face, FontStyle};
use diacraft_metafile as mf;
use kurbo::{Affine, BezPath, Point};

use crate::frames::limits::WORK_PER_GLYPH;
use crate::painting::target::Target;

use super::{Drawing, EMBOLDEN, Frame, MAX_GLYPHS_PER_PICTURE, TextInk, rgba};

impl<T: Target> Frame<'_, '_, '_, T> {
    pub(super) fn text_room(&mut self, t: &mf::TextItem, drawing: &mut Drawing, who: &dyn Fn() -> String) -> Option<(Face, bool, bool, Vec<char>)> {
        if self.limits.text_time.is_some_and(|limit| self.text_time > limit) {
            drawing.report.note(mf::Detail::CapReached, || "the time for text ran out".to_owned());
            return None;
        }
        let symbol_missing = t.font.symbol && !self.fonts.has_family(&t.font.family);
        if symbol_missing {
            drawing.report.note(mf::Detail::FontMissing, || format!("a symbol font, {}", t.font.family));
            return None;
        }
        let resolved = self.fonts.resolve(&t.font.family, FontStyle { bold: t.font.bold, italic: t.font.italic });
        let face = resolved.face.clone();
        if face.is_null() {
            return None;
        }
        let chars: Vec<char> = t.text.chars().collect();
        if drawing.glyphs.saturating_add(chars.len()) > MAX_GLYPHS_PER_PICTURE {
            drawing.report.note(mf::Detail::CapReached, || "the glyphs of a metafile picture".to_owned());
            return None;
        }
        // The characters of a frame are counted for every picture on it, as the text of shapes is.
        if self.text_chars.saturating_add(chars.len()) > self.limits.max_text_chars {
            drawing.report.note(mf::Detail::CapReached, || "the characters of text a frame lays out".to_owned());
            return None;
        }
        // The glyphs are work, counted before they are painted.
        if !self.charge((chars.len() as u64).saturating_mul(WORK_PER_GLYPH), who) {
            return None;
        }
        self.text_chars += chars.len();
        drawing.glyphs += chars.len();
        Some((face, resolved.synthetic_italic, resolved.synthetic_bold, chars))
    }

    pub(super) fn glyphs_of(
        &mut self,
        face: &Face,
        symbol: bool,
        chars: &[char],
        started: Duration,
        drawing: &mut Drawing,
    ) -> Vec<Option<(Face, u32)>> {
        let mut found: HashMap<char, Option<(Face, u32)>> = HashMap::new();
        // Finding a face for letters the family lacks searches the database: the clock is looked at as it goes, and what is not found in time
        // is not drawn.
        let mut glyphs: Vec<Option<(Face, u32)>> = Vec::with_capacity(chars.len());
        let mut out_of_time = false;
        for (i, c) in chars.iter().enumerate() {
            if !out_of_time
                && i % 256 == 255
                && self.limits.text_time.is_some_and(|limit| self.text_time.saturating_add(self.clock.since(started)) > limit)
            {
                out_of_time = true;
                drawing.report.note(mf::Detail::CapReached, || "the time for text ran out while letters were looked for".to_owned());
            }
            glyphs.push(if c.is_control() || out_of_time { None } else { self.meta_glyph(face, *c, symbol, &mut found) });
        }
        glyphs
    }

    pub(super) fn paint_glyphs(&mut self, ink: &TextInk<'_>, drawing: &mut Drawing) {
        if let Some(bg) = ink.t.background {
            self.meta_fill(&band(ink, -ink.descent, ink.ascent), rgba(bg), drawing);
        }
        let mut combined = BezPath::new();
        for ((g, o), _) in ink.glyphs.iter().zip(ink.origins.iter()).zip(ink.chars.iter()) {
            let Some((gface, gid)) = g else { continue };
            let Some(outline) = self.caches.outline(gface, *gid) else { continue };
            let gu = gface.units_per_em().max(1.0);
            let place = ink.to_paper * Affine::new([ink.right[0] / gu, ink.right[1] / gu, ink.up[0] / gu, ink.up[1] / gu, o[0], o[1]]);
            combined.extend((place * (*outline).clone()).elements().iter().copied());
        }
        if !combined.is_empty() {
            let embolden = ink.synthetic_bold;
            self.meta_fill(&combined, ink.color, drawing);
            if embolden {
                let width = ink.em * ink.to_paper.determinant().abs().sqrt() * EMBOLDEN;
                self.meta_outline(&combined, width, ink.color, drawing);
            }
        }
    }

    pub(super) fn paint_rules(&mut self, ink: &TextInk<'_>, drawing: &mut Drawing) {
        // Underline and strike-out are bands the face recommends, or a plain one.
        if ink.t.font.underline {
            let u = ink.face.underline().unwrap_or(diacraft_fonts::Stroke { top: -0.1, thickness: 0.05 });
            self.meta_fill(&band(ink, u.top - u.thickness, u.top), ink.color, drawing);
        }
        if ink.t.font.strike_out {
            let s = ink.face.strikeout().unwrap_or(diacraft_fonts::Stroke { top: 0.3, thickness: 0.05 });
            self.meta_fill(&band(ink, s.top - s.thickness, s.top), ink.color, drawing);
        }
    }
}

pub(super) fn origins_of(placement: &mf::Placement, right: [f64; 2], shares: &[f64]) -> Vec<[f64; 2]> {
    match placement {
        mf::Placement::Origins(o) => o.clone(),
        mf::Placement::Flow { origin, h_align } => {
            let total: f64 = shares.iter().sum();
            let k = match h_align {
                mf::HAlign::Left => 0.0,
                mf::HAlign::Center => 0.5,
                mf::HAlign::Right => 1.0,
            };
            let mut x = -total * k;
            shares
                .iter()
                .map(|a| {
                    let p = [origin[0] + right[0] * x, origin[1] + right[1] * x];
                    x += a;
                    p
                })
                .collect()
        }
    }
}

fn band(ink: &TextInk<'_>, lo: f64, hi: f64) -> BezPath {
    let at = |p: [f64; 2], k: f64| ink.to_paper * Point::new(p[0] + ink.up[0] * k, p[1] + ink.up[1] * k);
    let mut path = BezPath::new();
    path.move_to(at(ink.first, lo));
    path.line_to(at(ink.end, lo));
    path.line_to(at(ink.end, hi));
    path.line_to(at(ink.first, hi));
    path.close_path();
    path
}
