//! What sets runs: the faces, asked for when the first run is set, and the ink of the glyphs looked at.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use craft_geom::FillRule;
use diacraft_fonts::{Face, FontDb, FontStyle};
use diacraft_metafile as mf;
use diacraft_svg::shapes::Anchor;
use diacraft_text::{BlockFormat, CharFormat, Laid, ParaFormat, lay_out, style};
use kurbo::{Point, Rect, Shape as _, Vec2};

use super::super::clips::Region;
use super::super::notes::{Notes, Said};
use super::super::outline::colour;
use super::{Flags, Set, kept, letters};

/// How far a letter may be from where the font puts it, in ems, and still keep the font's own spacing.
const MOVED: f64 = 0.1;

/// What sets runs: the faces, asked for when the first run is set, and the ink of the glyphs looked at.
#[derive(Default)]
pub(in crate::draw::group::convert_group::metafile) struct Setter {
    fonts: OnceCell<Arc<FontDb>>,
    ink: HashMap<(u64, u32), Option<Rect>>,
}

impl Setter {
    /// The faces the drawing's text is measured in.
    fn fonts(&self) -> &FontDb {
        self.fonts.get_or_init(|| crate::measure::measure_fonts().unwrap_or_else(|| Arc::new(FontDb::bundled())))
    }

    /// Sets a run. `None` for one that shows nothing, and for one with no letters to give, which is counted.
    pub fn set(&self, t: &mf::TextItem, notes: &mut Notes) -> Option<Set> {
        if t.font.symbol {
            notes.add(Said::NoLetters);
            return None;
        }
        if blank(t) {
            return None;
        }
        let flags = Flags { bold: t.font.bold, italic: t.font.italic, underline: t.font.underline, strike: t.font.strike_out };
        let face = self.fonts().resolve(&t.font.family, FontStyle { bold: flags.bold, italic: flags.italic }).face;
        let (ascent, descent) = (face.ascent_share(), face.descent_share());
        // The size is an em, or the cell of a line: the face's ascent and descent together.
        let em = if t.cell && ascent + descent > 0.0 { t.size / (ascent + descent) } else { t.size };
        let (right, up) = (Vec2::new(t.basis[0], t.basis[1]) * em, Vec2::new(t.basis[2], t.basis[3]) * em);
        if !(right.is_finite() && up.is_finite() && right.hypot() > 0.0 && right.cross(up).abs() > 0.0) {
            return None;
        }
        let (text, origins) = letters(t);
        let laid = self.laid(&text, &t.font.family, flags);
        let starts = starts(&laid, text.chars().count());
        let lift = match t.v_align {
            mf::VAlign::Top => -ascent,
            mf::VAlign::Baseline => 0.0,
            mf::VAlign::Bottom => descent,
        };
        let width = laid.size.width;
        let (anchor, reference) = match &t.placement {
            mf::Placement::Origins(_) => (Anchor::Start, origins.as_ref().and_then(|o| o.first()).copied()?),
            mf::Placement::Flow { origin, h_align } => {
                let anchor = match h_align {
                    mf::HAlign::Left => Anchor::Start,
                    mf::HAlign::Center => Anchor::Middle,
                    mf::HAlign::Right => Anchor::End,
                };
                (anchor, *origin)
            }
        };
        let at = Point::new(reference[0], reference[1]) + up * lift;
        let start = match anchor {
            Anchor::Start => at,
            Anchor::Middle => at - right * (width / 2.0),
            Anchor::End => at - right * width,
        };
        let placed: Vec<Vec2> = origins.iter().flatten().map(|o| Vec2::new(o[0] - reference[0], o[1] - reference[1])).collect();
        let along = |v: &Vec2| v.dot(right) / right.hypot2();
        let off = |v: &Vec2| right.cross(*v) / right.cross(up);
        let moved = placed.iter().zip(&starts).any(|(v, s)| s.is_some_and(|(x, _)| (along(v) - x).abs() > MOVED || off(v).abs() > MOVED));
        Some(Set {
            text,
            family: Some(t.font.family.chars().filter(|c| kept(*c)).collect::<String>())
                .filter(|f| !f.trim().is_empty())
                .map(|f| Rc::from(f.as_str())),
            flags,
            colour: colour(t.color),
            background: t.background.filter(|b| b[3] > 0).map(colour),
            right,
            up,
            at,
            anchor,
            start,
            width,
            last: placed.last().map_or(0.0, along).max(0.0),
            last_width: if placed.is_empty() { 0.0 } else { starts.last().copied().flatten().map_or(0.0, |s| s.1) },
            ascent,
            descent,
            moved,
            laid,
        })
    }

    /// The run on one line, at a size of one inch to the em.
    fn laid(&self, text: &str, family: &str, flags: Flags) -> Laid {
        let bits = [(flags.bold, style::BOLD), (flags.italic, style::ITALIC), (flags.underline, style::UNDERLINE)];
        let bits = bits.into_iter().filter(|(on, _)| *on).fold(0, |all, (_, bit)| all | bit);
        let format = CharFormat { font: family.to_owned(), size: 1.0, style: bits, ..CharFormat::default() };
        let run = diacraft_text::Run::new(text, Arc::new(format), Arc::new(ParaFormat::default()));
        lay_out(&[run], &BlockFormat::default(), None, self.fonts())
    }

    /// The box of the ink of a run, in ems from its start.
    fn ink_of(&mut self, set: &Set) -> Option<Rect> {
        let line = set.laid.lines.first()?;
        let left = line.x;
        let mut all: Option<Rect> = None;
        for run in &line.runs {
            let k = run.size / run.face.units_per_em().max(1.0);
            for glyph in &run.glyphs {
                let Some(ink) = self.glyph(&run.face, glyph.gid) else { continue };
                let (x, y) = (glyph.x - left, glyph.y - line.baseline);
                let ink = Rect::new(x + ink.x0 * k * run.x_scale, y + ink.y0 * k, x + ink.x1 * k * run.x_scale, y + ink.y1 * k);
                all = Some(all.map_or(ink, |r| r.union(ink)));
            }
        }
        all.map(|r| Rect { x1: r.x1.max(set.last), ..r })
    }

    fn glyph(&mut self, face: &Face, gid: u32) -> Option<Rect> {
        *self.ink.entry((face.id(), gid)).or_insert_with(|| face.outline(gid).map(|path| path.bounding_box()))
    }

    /// What a run paints: its ink, or the band behind it.
    pub fn region(&mut self, set: &Set) -> Region {
        let band = set.background.is_some() || set.flags.underline || set.flags.strike;
        let ink = if band { None } else { self.ink_of(set) };
        Region { path: set.quad(ink.unwrap_or_else(|| set.band())), rule: FillRule::NonZero }
    }
}

/// Whether a run shows anything: a letter, or a band behind, under or through it.
fn blank(t: &mf::TextItem) -> bool {
    !t.text.chars().any(|c| !c.is_whitespace() && kept(c)) && !t.font.underline && !t.font.strike_out && !t.background.is_some_and(|b| b[3] > 0)
}

/// Where each letter starts as the font sets them, in ems, for the letters that have a glyph of their own.
fn starts(laid: &Laid, count: usize) -> Vec<Option<(f64, f64)>> {
    let mut out: Vec<Option<(f64, f64)>> = vec![None; count];
    let glyphs = laid.lines.iter().take(1).flat_map(|l| &l.runs).flat_map(|r| &r.glyphs);
    for glyph in glyphs {
        let Range { start, .. } = glyph.chars;
        if let Some(slot @ None) = out.get_mut(start) {
            *slot = Some((glyph.x, glyph.advance));
        }
    }
    let left = out.iter().flatten().map(|s| s.0).fold(f64::INFINITY, f64::min);
    out.iter_mut().flatten().for_each(|s| s.0 -= left);
    out
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/letters/setter/tests.rs"]
mod tests;
