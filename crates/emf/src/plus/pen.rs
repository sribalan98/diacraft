//! What a pen object says: its width in pixels, its caps and join, its mitre limit (with a mitre join), its dashes (the dash cap and the lengths in widths of the pen) and its colour.

use crate::plus::{Data, VERSION};

/// `LineCapType` (MS-EMFPLUS §2.1.1.18) and `LineJoinType` (§2.1.1.19).
pub(crate) const CAP_FLAT: i32 = 0;

/// `PenDataFlags` (MS-EMFPLUS §2.1.2.7): the start cap, the end cap, the join and the mitre limit are given.
const PEN_START_CAP: u32 = 0x02;
const PEN_END_CAP: u32 = 0x04;
const PEN_JOIN: u32 = 0x08;
const PEN_MITER_LIMIT: u32 = 0x10;
const PEN_LINE_STYLE: u32 = 0x20;
const PEN_DASHED_LINE_CAP: u32 = 0x40;
const PEN_DASH_OFFSET: u32 = 0x80;
const PEN_DASHED_LINE: u32 = 0x100;

/// `LineStyleCustom` (MS-EMFPLUS §2.1.1.21): the dashes are the pen's lengths.
const LINE_STYLE_CUSTOM: i32 = 5;

/// `DashedLineCapType` (MS-EMFPLUS §2.1.1.10): flat and round.
pub(crate) const DASH_CAP_FLAT: i32 = 0;

/// What a pen object says: its width in pixels, its caps and join, its mitre limit (with a mitre join), its dashes (the
/// dash cap and the lengths in widths of the pen) and its colour.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pen {
    pub width: f32,
    pub start_cap: i32,
    pub end_cap: i32,
    pub join: i32,
    pub miter: Option<f32>,
    pub dashes: Option<(i32, Vec<f32>)>,
    pub argb: u32,
}

impl Pen {
    /// The pen's `PenDataFlags`: the join and `DashOffset` always; the start and end
    /// caps unless both are flat (the default); the mitre limit with a mitre join; and for a dashed pen `LineStyle`, the dash cap when it is
    /// not flat, and the lengths. `0x8E` round, `0x98` flat with a mitre, `0x1B8` and `0x1EE` dashed: the reference app's own values but for
    /// `LineStyle`.
    pub(crate) fn flags(&self) -> u32 {
        let mut flags = PEN_JOIN | PEN_DASH_OFFSET;
        if !(self.start_cap == CAP_FLAT && self.end_cap == CAP_FLAT) {
            flags |= PEN_START_CAP | PEN_END_CAP;
        }
        if self.miter.is_some() {
            flags |= PEN_MITER_LIMIT;
        }
        if let Some((cap, _)) = &self.dashes {
            flags |= PEN_LINE_STYLE | PEN_DASHED_LINE;
            if *cap != DASH_CAP_FLAT {
                flags |= PEN_DASHED_LINE_CAP;
            }
        }
        flags
    }

    /// The bytes of the pen object: `Version`, type 0, the pen data with its optional data in MS-EMFPLUS's order, and a solid brush.
    pub(crate) fn data(&self) -> Data {
        let k = self.dashes.as_ref().map_or(0, |(_, l)| l.len());
        let mut d = Data::with_capacity(64usize.saturating_add(k.saturating_mul(4)));
        let flags = self.flags();
        // PenUnit 0 (UnitTypeWorld): the width grows and shrinks with the picture, as its paths do.
        d.u32(VERSION).u32(0).u32(flags).u32(0).f32(self.width);
        if flags & PEN_START_CAP != 0 {
            d.i32(self.start_cap).i32(self.end_cap);
        }
        d.i32(self.join);
        if let Some(limit) = self.miter {
            d.f32(limit);
        }
        if let Some((cap, _)) = &self.dashes {
            d.i32(LINE_STYLE_CUSTOM);
            if flags & PEN_DASHED_LINE_CAP != 0 {
                d.i32(*cap);
            }
        }
        // DashOffset 0 on every pen, as the reference app writes it: the pattern starts with its first dash (writes no other).
        d.f32(0.0);
        if let Some((_, lengths)) = &self.dashes {
            d.u32(u32::try_from(lengths.len()).unwrap_or(0));
            for l in lengths {
                d.f32(*l);
            }
        }
        // The brush: Version, BrushTypeSolidColor, and the colour.
        d.u32(VERSION).u32(0).u32(self.argb);
        d
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/emf/src/plus/pen/tests.rs"]
mod tests;
