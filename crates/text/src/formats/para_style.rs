//! One paragraph format as the layout reads it.

use crate::formats::Sanitizer;
use crate::model::ParaFormat;

/// How the alignment cell reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Centre,
    Right,
    /// Stretch every line but a paragraph's last.
    Justify,
    /// Stretch every line.
    Distribute,
}

/// How a tab stop aligns the text after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabAlign {
    Left,
    Centre,
    Right,
    Decimal,
}

/// One paragraph format as the layout reads it.
#[derive(Clone, Debug)]
pub(crate) struct ParaStyle {
    pub align: Align,
    /// `Flags` 1: the paragraph is right to left, and mirrors (`place.rs`).
    pub rtl: bool,
    pub ind_first: f64,
    pub ind_left: f64,
    pub ind_right: f64,
    pub sp_before: f64,
    pub sp_after: f64,
    pub sp_line: f64,
    /// Custom tab stops, nearest first, positions from the text area's start edge: its left edge, or its right edge in a right-to-left paragraph.
    pub tabs: Vec<(f64, TabAlign)>,
}

impl ParaStyle {
    pub fn new(p: &ParaFormat, san: &mut Sanitizer) -> ParaStyle {
        let align = match p.halign {
            0 => Align::Left,
            2 => Align::Right,
            3 | 6..=8 => Align::Justify,
            4 => Align::Distribute,
            // 1 is centred, and so is what the root holds, which is what any other value reads as.
            _ => Align::Centre,
        };
        let mut tabs: Vec<(f64, TabAlign)> = p
            .tabs
            .iter()
            .take(64)
            .filter_map(|t| {
                let position = san.len(t.position, f64::NAN);
                let align = match t.alignment {
                    0 => TabAlign::Left,
                    1 => TabAlign::Centre,
                    2 => TabAlign::Right,
                    _ => TabAlign::Decimal,
                };
                position.is_finite().then_some((position, align))
            })
            .collect();
        tabs.sort_by(|a, b| a.0.total_cmp(&b.0));
        ParaStyle {
            align,
            rtl: p.flags == 1,
            ind_first: san.len(p.ind_first, 0.0),
            ind_left: san.len(p.ind_left, 0.0),
            ind_right: san.len(p.ind_right, 0.0),
            sp_before: san.len(p.sp_before, 0.0),
            sp_after: san.len(p.sp_after, 0.0),
            sp_line: san.len(p.sp_line, -1.2),
            tabs,
        }
    }

    /// The height of a line box whose largest size is `size`: a multiple of it below 0, a distance above 0, one size at 0.
    pub fn line_height(&self, size: f64) -> f64 {
        if self.sp_line < 0.0 {
            -self.sp_line * size
        } else if self.sp_line > 0.0 {
            self.sp_line
        } else {
            size
        }
    }
}
