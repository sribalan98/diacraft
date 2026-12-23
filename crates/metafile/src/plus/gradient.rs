//! The gradient brushes of EMF+: a linear one and a path one, read from the data of their brush objects.

use std::sync::Arc;

use super::{Brush, Stops, argb, f32_at, parse_path};
use crate::bytes::Bytes;
use crate::geom::{Op, P};
use crate::xf::Xf;

/// A linear gradient, `d` at its flags. The vertical blend factors (flag 0x10) are not drawn.
pub(super) fn linear(b: Bytes, d: usize) -> Option<Brush> {
    let flags = b.u32(d)?;
    let rect = [b.f64_f32(d + 8)?, b.f64_f32(d + 12)?, b.f64_f32(d + 16)?, b.f64_f32(d + 20)?];
    let (start, end) = (argb(b.u32(d + 24)?), argb(b.u32(d + 28)?));
    let mut at = d + 40;
    let transform = if flags & 0x2 != 0 {
        let t = Xf::from_array(b.xform(at)?);
        at += 24;
        t
    } else {
        Xf::IDENTITY
    };
    let stops = colors_stops(start, end, b, flags, at)?;
    let transform = if transform.is_usable() { transform } else { Xf::IDENTITY };
    Some(Brush::Linear { rect, stops, transform, left_out: flags & 0x10 != 0 })
}

/// A path gradient is played as a radial one: the centre colour at the middle of the boundary's box and the first surrounding colour at
/// the box's edges (project rule: R23 counts path gradients in 2,648 parts, and a radial fill is the nearest a target draws).
///
/// The centre is the middle of the box whatever point the centre field holds: a file can hold a corner of the boundary,
/// and the picture must still be light in the middle of its shape. The box is that of the boundary's stored points, a Bézier's control
/// points included, as for the radii. The field is used only when the boundary has no finite point, and so no middle.
///
/// The preset colours and the blend factors run from the boundary (0) to the centre (1), a radial fill the other way, so they are turned
/// round. The focus scales (flag 0x40) are not drawn.
pub(super) fn path(b: Bytes, d: usize, limit: u64) -> Option<Brush> {
    let flags = b.u32(d)?;
    let center_color = argb(b.u32(d + 8)?);
    let stored = [b.f64_f32(d + 12)?, b.f64_f32(d + 16)?];
    let n = b.count(d + 20)?;
    if n == 0 || n > 4096 || d.checked_add(24)?.checked_add(n.checked_mul(4)?)? > b.len() {
        return None;
    }
    let surround = argb(b.u32(d + 24)?);
    let mut at = d + 24 + n * 4;
    // The boundary: a path (flag 0x1) or a list of points.
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let mut grow = |p: P| {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    };
    if flags & 0x1 != 0 {
        let size = b.count(at)?;
        let ops = parse_path(b.sub(at + 4, size)?, limit)?;
        for op in &ops {
            match *op {
                Op::M(p) | Op::L(p) => grow(p),
                Op::C(a, c, e) => {
                    grow(a);
                    grow(c);
                    grow(e);
                }
                Op::Z => {}
            }
        }
        at = at.checked_add(4)?.checked_add(size)?;
    } else {
        let count = b.count(at)?;
        let raw = b.slice(at + 4, count.checked_mul(8)?)?;
        for c in raw.as_chunks::<8>().0 {
            grow([f64::from(f32_at(c, 0)), f64::from(f32_at(c, 4))]);
        }
        at += 4 + count * 8;
    }
    let transform = if flags & 0x2 != 0 {
        let t = Xf::from_array(b.xform(at)?);
        at += 24;
        t
    } else {
        Xf::IDENTITY
    };
    // With no colours of its own the ramp is the surrounding colour at 0 and the centre's at 1.
    let stops = colors_stops(surround, center_color, b, flags, at)?;
    let stops: Stops = stops.iter().rev().map(|&(p, c)| (1.0 - p, c)).collect();
    let radii = [((hi[0] - lo[0]) / 2.0).max(1e-3), ((hi[1] - lo[1]) / 2.0).max(1e-3)];
    let radii = if radii.iter().all(|r| r.is_finite()) { radii } else { [1.0, 1.0] };
    let middle = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let center = if middle.iter().all(|v| v.is_finite()) { middle } else { stored };
    let transform = if transform.is_usable() { transform } else { Xf::IDENTITY };
    Some(Brush::Path { center, radii, stops, transform, left_out: flags & 0x40 != 0 })
}

fn colors_stops(start: [u8; 4], end: [u8; 4], b: Bytes, flags: u32, at: usize) -> Option<Stops> {
    let stops: Vec<(f64, [u8; 4])> = if flags & 0x4 != 0 {
        // Preset colours: a count, positions, then colours.
        let n = b.count(at)?;
        if n == 0 || n > 4096 || at.checked_add(4)?.checked_add(n.checked_mul(8)?)? > b.len() {
            return None;
        }
        let pos: Vec<f64> = (0..n).map(|i| b.f64_f32(at + 4 + i * 4)).collect::<Option<_>>()?;
        let cols: Vec<[u8; 4]> = (0..n).map(|i| b.u32(at + 4 + n * 4 + i * 4).map(argb)).collect::<Option<_>>()?;
        pos.into_iter().zip(cols).collect()
    } else if flags & 0x8 != 0 {
        // Blend factors: a count, positions, then a factor for each between the two colours.
        let n = b.count(at)?;
        if n == 0 || n > 4096 || at.checked_add(4)?.checked_add(n.checked_mul(8)?)? > b.len() {
            return None;
        }
        let pos: Vec<f64> = (0..n).map(|i| b.f64_f32(at + 4 + i * 4)).collect::<Option<_>>()?;
        let fac: Vec<f64> = (0..n).map(|i| b.f64_f32(at + 4 + n * 4 + i * 4)).collect::<Option<_>>()?;
        pos.into_iter().zip(fac).map(|(p, f)| (p, lerp(start, end, f))).collect()
    } else {
        vec![(0.0, start), (1.0, end)]
    };
    Some(Arc::from(stops))
}

fn lerp(a: [u8; 4], b: [u8; 4], t: f64) -> [u8; 4] {
    let mut c = [0u8; 4];
    for (i, v) in c.iter_mut().enumerate() {
        let (x, y) = (f64::from(a.get(i).copied().unwrap_or(0)), f64::from(b.get(i).copied().unwrap_or(0)));
        *v = (x + (y - x) * t.clamp(0.0, 1.0)).round().clamp(0.0, 255.0) as u8;
    }
    c
}
