//! The band one frame side is drawn in: the shape's size, the band's depth and the formula that keeps that depth editable.

use super::{Cell, Factor, MasterSpec, P, Side, drop_factor, length_formula, number_text};

pub(super) struct Band {
    w: f64,
    h: f64,
    pub(super) t: f64,
    expr: String,
}

impl Band {
    pub(super) fn new(at: u16, spec: &MasterSpec, member: bool) -> Self {
        let (w, h) = (spec.width, spec.height);
        let (t, depth) = if let Some(fraction) = control(at) {
            let prefix = if member { "Sheet.5!" } else { "" };
            (w * fraction, format!("{prefix}Controls.Thickness.X"))
        } else {
            let inches = if matches!(at, 26 | 30) { 6.0 / 25.4 } else { 6.25 / 25.4 };
            let factor = drop_factor(if member { Factor::Group } else { Factor::Shape });
            (inches, format!("{}*{factor}", number_text(inches)))
        };
        Self { w, h, t, expr: format!("MAX(0,MIN({depth},MIN(Width,Height)*0.24))") }
    }
    fn coord(&self, axis: &str, size: f64, share: f64, extra: f64) -> Cell {
        let base = format!("{axis}*{}", number_text(share));
        let formula = if extra == 0.0 { base } else { format!("{base}+({})*{}", number_text(extra), self.expr) };
        length_formula(&formula, size * share + self.t * extra)
    }
    pub(super) fn point(&self, side: Side, v: P) -> [Cell; 2] {
        let (x, dx, y, dy) = match side {
            Side::Top => (v.s, v.along, 1.0, -v.depth),
            Side::Right => (1.0, -v.depth, 1.0 - v.s, -v.along),
            Side::Bottom => (1.0 - v.s, -v.along, 0.0, v.depth),
            Side::Left => (0.0, v.depth, v.s, v.along),
        };
        [self.coord("Width", self.w, x, dx), self.coord("Height", self.h, y, dy)]
    }
}

pub(in crate::stencil::families::drawn::embellishments) const fn control(at: u16) -> Option<f64> {
    match at {
        33 => Some(0.068),
        34 | 41 => Some(0.054),
        35 => Some(0.027),
        _ => None,
    }
}
