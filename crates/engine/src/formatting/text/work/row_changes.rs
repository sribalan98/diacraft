//! The cells a format writes in a run or paragraph row.

use diacraft_doc::SheetRef;

use super::super::super::New;
use super::super::super::look::{Align, Case, Direction, SMALL_CAPS_BIT, row_addr};
use super::super::TextPaint;
use super::{Work, indent_to, plain};

impl Work<'_, '_, '_> {
    /// The cells a run row takes for the format: the face, size, style bits, case, strike, colour and the Text dialog's boxes.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the style bits are clamped to 0 to 255")]
    pub(super) fn run_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let (reader, f) = (self.reader, self.f);
        if let Some(face) = self.face {
            out.push(("Font", New::Value(face.to_owned())));
        }
        if let Some(points) = f.size {
            out.push(("Size", New::number(points / 72.0)));
        }
        if f.bold.is_some() || f.italic.is_some() || f.underline.is_some() || f.case.is_some() {
            let addr = row_addr("Character", base, "Style");
            let was = reader.num(sheet, &addr, 0.0).clamp(0.0, 255.0).round() as u32;
            let mut bits = was;
            for (flag, bit) in [(f.bold, 1_u32), (f.italic, 2), (f.underline, 4)] {
                match flag {
                    Some(true) => bits |= bit,
                    Some(false) => bits &= !bit,
                    None => {}
                }
            }
            // Small capitals are a bit of `Style`, and one case is chosen at a time.
            match f.case {
                Some(Case::SmallCaps) => bits |= SMALL_CAPS_BIT,
                Some(_) => bits &= !SMALL_CAPS_BIT,
                None => {}
            }
            if bits != was || !plain(reader, sheet, &addr) {
                out.push(("Style", New::whole(bits)));
            }
        }
        if let Some(case) = f.case {
            let addr = row_addr("Character", base, "Case");
            let now = reader.num(sheet, &addr, 0.0);
            if now != f64::from(case.cell()) || !plain(reader, sheet, &addr) {
                out.push(("Case", New::whole(case.cell())));
            }
        }
        if let Some(on) = f.strike {
            let addr = row_addr("Character", base, "Strikethru");
            let was = reader.num(sheet, &addr, 0.0) != 0.0;
            if was != on || !plain(reader, sheet, &addr) {
                out.push(("Strikethru", New::whole(u32::from(on))));
            }
        }
        if let Some(color) = f.color {
            out.push((
                "Color",
                match color {
                    TextPaint::Colour(rgb) => New::Colour(rgb),
                    TextPaint::Theme(pick) => New::Theme { formula: pick.formula(), value: self.picked.unwrap_or("#000000").to_owned() },
                    TextPaint::Default => New::Themed,
                },
            ));
        }
        self.dialog_run_changes(sheet, base, out);
    }

    /// The cells a paragraph row takes for the format: alignment, bullet, indent step, direction and the Text dialog's boxes.
    pub(super) fn paragraph_changes(&self, sheet: &SheetRef, base: u32, out: &mut Vec<(&'static str, New)>) {
        let (reader, f) = (self.reader, self.f);
        if let Some(align) = f.align {
            let addr = row_addr("Paragraph", base, "HorzAlign");
            let now = reader.num(sheet, &addr, 1.0);
            if Align::from_cell(now) != align || now.fract() != 0.0 || !plain(reader, sheet, &addr) {
                out.push(("HorzAlign", New::whole(align.cell())));
            }
        }
        if let Some(bullet) = f.bullet {
            self.bullet_changes(sheet, base, bullet, out);
        }
        if let Some(step) = f.indent {
            // The step is taken from the indent the row has after a bullet put on it in the same call: a bullet and a step make 0.5.
            let hung = out.iter().rev().find_map(|(name, new)| match new {
                New::Value(text) if *name == "IndLeft" => text.parse::<f64>().ok(),
                _ => None,
            });
            let now = hung.unwrap_or_else(|| reader.num(sheet, &row_addr("Paragraph", base, "IndLeft"), 0.0));
            if let Some(to) = indent_to(now, step) {
                out.retain(|(name, _)| *name != "IndLeft");
                out.push(("IndLeft", New::number(to)));
            }
        }
        if let Some(direction) = f.direction {
            let addr = row_addr("Paragraph", base, "Flags");
            let now = reader.num(sheet, &addr, 0.0);
            if Direction::from_cell(now) != direction || now.fract() != 0.0 || now.abs() > 1.0 || !plain(reader, sheet, &addr) {
                out.push(("Flags", New::whole(direction.cell())));
            }
        }
        self.dialog_paragraph_changes(sheet, base, out);
    }
}
