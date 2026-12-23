//! What a bit block transfer of EMF or WMF comes to besides the pixels of its bitmap.

use crate::bytes::Bytes;
use crate::canvas::Canvas;
use crate::dib::{DST_NOP, PATCOPY};
use crate::gdi::{Gdi, null_pen};
use crate::model::Detail;
use crate::xf::Xf;

/// A transfer with no bitmap over `rect` (left, top, right, bottom) by the raster operation `rop`: `PATCOPY` paints the brush, the operation
/// that leaves the destination leaves it, and any other is reported.
pub(crate) fn fill_by_rop(g: &mut Gdi, cv: &mut Canvas, rect: [f64; 4], rop: u32) {
    if rop == DST_NOP {
        return;
    }
    if rop != PATCOPY {
        cv.note(Detail::RecordSkipped, || format!("a bit block transfer by raster operation {rop:#010x}"));
        return;
    }
    let pen = std::mem::replace(&mut g.dc.pen, null_pen());
    g.rectangle(cv, rect);
    g.dc.pen = pen;
}

/// The source rectangle `[x, y, width, height]` of a device-source record taken through the `XformSrc` it holds at `at`: a scale and
/// a move apply. A matrix that turns, slants or has no inverse leaves the rectangle, and the report says so.
pub(crate) fn source_through(cv: &mut Canvas, r: Bytes, at: usize, [x, y, width, height]: [f64; 4]) -> [f64; 4] {
    let Some(m) = r.xform(at).map(Xf::from_array) else { return [x, y, width, height] };
    if !m.is_usable() || m.b != 0.0 || m.c != 0.0 {
        cv.note(Detail::RecordSkipped, || "a bitmap's source transform that turns, slants or has no inverse".to_owned());
        return [x, y, width, height];
    }
    [m.a * x + m.e, m.d * y + m.f, m.a * width, m.d * height]
}
