//! Bitmaps: the pictures of a drawing, and the one blended pixel of a see-through fill's piece over a picture.
//!
//! A bitmap is bottom-up (positive height, the bottom row first), each row padded to 4 bytes, 3780 pixels to the metre. An opaque picture is
//! `EMR_STRETCHDIBITS` with 24 bits; one with any see-through pixel is `EMR_ALPHABLEND` with 32 premultiplied bits. A picture that neither
//! turns nor slants goes into the rectangle of its corners, mirrored by reversing its rows or columns; any other is written under a world
//! transform, between a save and a restore.

use diacraft_color::Rgba;
use diacraft_render::Pixmap;
use kurbo::Affine;

use crate::Refusal;
use crate::limits::{MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE, MAX_TWIPS};
use crate::num::round_within;
use crate::records::ty;
use crate::target::EmfTarget;

/// The size of the fixed part of `EMR_ALPHABLEND` and of `EMR_STRETCHDIBITS` (MS-EMF §2.3.1.1, §2.3.1.7), where the bitmap's header starts.
const ALPHABLEND_FIXED: usize = 108;
const STRETCHDIBITS_FIXED: usize = 80;
/// A `BitmapInfoHeader` (MS-WMF §2.2.2.3).
const BMI: usize = 40;
/// `SRCCOPY` (MS-WMF §2.1.1.31).
const SRCCOPY: u32 = 0x00CC_0020;
/// 96 to the inch in pixels to the metre.
const PIXELS_PER_METRE: i32 = 3780;
/// `AC_SRC_ALPHA` (MS-EMF §2.3.1.1).
const AC_SRC_ALPHA: u8 = 1;
/// `MWT_LEFTMULTIPLY` (MS-EMF §2.1.24).
const MWT_LEFTMULTIPLY: u32 = 2;
/// The share of the larger diagonal term an off-diagonal term may have for a picture that neither turns nor slants.
const SQUARE: f64 = 1.0e-9;

/// Writes the `BitmapInfoHeader` of a `width` by `height` bitmap of `bits` per pixel.
// Sets the bitmap header's fields.
#[expect(clippy::cast_possible_truncation, reason = "BMI is a constant record offset that fits u32")]
fn bmi(r: &mut crate::records::Rec<'_>, width: u32, height: u32, bits: u16) {
    r.u32(BMI as u32).i32(width as i32).i32(height as i32).u16(1).u16(bits).u32(0).u32(0);
    r.i32(PIXELS_PER_METRE).i32(PIXELS_PER_METRE).u32(0).u32(0);
}

/// The fields of `EMR_ALPHABLEND` from the blend function to the source size: `alpha` the constant alpha, `format` the alpha format.
// Gives the blend record's fixed offsets.
#[expect(clippy::cast_possible_truncation, reason = "the fixed record offsets are small constants that fit u32")]
fn alphablend_fields(r: &mut crate::records::Rec<'_>, alpha: u8, format: u8, src: (u32, u32), bits_len: usize) {
    r.bytes(&[0, 0, alpha, format]);
    r.i32(0).i32(0);
    // XformSrc: the identity.
    r.f32(1.0).f32(0.0).f32(0.0).f32(1.0).f32(0.0).f32(0.0);
    // BkColorSrc, UsageSrc (DIB_RGB_COLORS), and where the header and the pixels are.
    r.u32(0).u32(0);
    r.u32(ALPHABLEND_FIXED as u32).u32(BMI as u32).u32((ALPHABLEND_FIXED + BMI) as u32).u32(u32::try_from(bits_len).unwrap_or(u32::MAX));
    r.i32(src.0 as i32).i32(src.1 as i32);
}

/// Blends one pixel of `c` over `bbox` (twips; both edges in) at `c`'s alpha: the piece of a see-through fill over a picture, which has no
/// one colour to mix over (as amended). The colour is straight, the source blended by the constant alpha.
pub(crate) fn blend_pixel(t: &mut EmfTarget, bbox: [i32; 4], c: Rgba) {
    let (x, y) = (bbox[0], bbox[1]);
    let w = bbox[2].saturating_sub(bbox[0]).max(1);
    let h = bbox[3].saturating_sub(bbox[1]).max(1);
    if !t.out.charge_reader(0, 2) {
        return;
    }
    let Some(mut r) = t.out.rec(ty::ALPHABLEND, ALPHABLEND_FIXED - 8 + BMI + 4) else {
        return;
    };
    r.i32(x).i32(y).i32(x.saturating_add(w - 1)).i32(y.saturating_add(h - 1));
    r.i32(x).i32(y).i32(w).i32(h);
    alphablend_fields(&mut r, c.a, 0, (1, 1), 4);
    bmi(&mut r, 1, 1, 24);
    r.bytes(&[c.b, c.g, c.r, 0]);
    drop(r);
    t.painted = true;
}

/// Where a picture goes when `m` neither turns nor slants it: the destination (x, y, width, height) in twips, and whether its columns and its
/// rows are reversed. `None` when it turns or slants, or lies out of range.
fn upright(m: Affine, w: u32, h: u32) -> Option<([i32; 4], bool, bool)> {
    let [a, b, c, d, e, f] = m.as_coeffs();
    let big = a.abs().max(d.abs());
    if big.is_nan() || big <= 0.0 || b.abs() > SQUARE * big || c.abs() > SQUARE * big {
        return None;
    }
    let x0 = round_within(e, MAX_TWIPS)?;
    let x1 = round_within(e + a * f64::from(w), MAX_TWIPS)?;
    let y0 = round_within(f, MAX_TWIPS)?;
    let y1 = round_within(f + d * f64::from(h), MAX_TWIPS)?;
    let dest = [x0.min(x1), y0.min(y1), x0.abs_diff(x1).max(1) as i32, y0.abs_diff(y1).max(1) as i32];
    Some((dest, a < 0.0, d < 0.0))
}

/// The pixels of a bitmap, bottom-up: 24 bits (blue, green, red) or 32 premultiplied (blue, green, red, alpha), each row padded to 4 bytes.
/// `flip_x` reverses the columns and `top_first` stores the picture's top row first (its rows reversed).
fn pixels(r: &mut crate::records::Rec<'_>, image: &Pixmap, bits32: bool, flip_x: bool, top_first: bool) {
    let (w, h) = (usize::from(image.width()), usize::from(image.height()));
    let data = image.data_as_u8_slice();
    let row_bytes = if bits32 { w * 4 } else { (w * 3).next_multiple_of(4) };
    let mut row = Vec::with_capacity(row_bytes);
    for k in 0..h {
        let y = if top_first { k } else { h - 1 - k };
        row.clear();
        for i in 0..w {
            let x = if flip_x { w - 1 - i } else { i };
            let at = (y * w + x) * 4;
            let px = data.get(at..at + 4).unwrap_or(&[0, 0, 0, 0]);
            if bits32 {
                row.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
            } else {
                row.extend_from_slice(&[px[2], px[1], px[0]]);
            }
        }
        row.resize(row_bytes, 0);
        r.bytes(&row);
    }
}

/// Writes `image` (premultiplied RGBA, its top row first) through `m`, which takes its pixels to twips.
pub(crate) fn image(t: &mut EmfTarget, image: &Pixmap, m: Affine) {
    let (w, h) = (u32::from(image.width()), u32::from(image.height()));
    if w == 0 || h == 0 || !m.as_coeffs().iter().all(|c| c.is_finite()) {
        return;
    }
    if w > MAX_PICTURE_SIDE || h > MAX_PICTURE_SIDE {
        t.out.refuse(Refusal::PictureSide);
        return;
    }
    let total = t.picture_pixels.saturating_add(u64::from(w) * u64::from(h));
    if total > MAX_PICTURE_PIXELS {
        t.out.refuse(Refusal::PicturePixels);
        return;
    }
    t.picture_pixels = total;
    let opaque = image.data_as_u8_slice().as_chunks::<4>().0.iter().all(|p| p[3] == 255);
    match upright(m, w, h) {
        Some((dest, flip_x, flip_y)) => bitmap(t, image, opaque, dest, (flip_x, flip_y)),
        None => turned(t, image, opaque, m),
    }
}

/// A picture under the world transform `m` (picture pixels to twips), between a save and a restore.
#[expect(clippy::cast_possible_truncation, reason = "each matrix coefficient is checked below 1e30, inside f32's finite range")]
fn turned(t: &mut EmfTarget, image: &Pixmap, opaque: bool, m: Affine) {
    let c = m.as_coeffs();
    if !c.iter().all(|v| v.abs() < 1.0e30) {
        return;
    }
    if !t.save() {
        return;
    }
    if let Some(mut r) = t.out.rec(ty::MODIFYWORLDTRANSFORM, 28) {
        for v in c {
            r.f32(v as f32);
        }
        r.u32(MWT_LEFTMULTIPLY);
    }
    let (w, h) = (i32::from(image.width()), i32::from(image.height()));
    bitmap(t, image, opaque, [0, 0, w, h], (false, false));
    t.restore();
}

/// The bitmap record of `image` into `dest` (x, y, width, height in logical units).
// Sets the bitmap record's fields.
#[expect(clippy::cast_possible_truncation, reason = "the fixed record offsets are small constants that fit u32")]
fn bitmap(t: &mut EmfTarget, image: &Pixmap, opaque: bool, dest: [i32; 4], (flip_x, flip_y): (bool, bool)) {
    let (w, h) = (u32::from(image.width()), u32::from(image.height()));
    let row_bytes = if opaque { (w as usize * 3).next_multiple_of(4) } else { w as usize * 4 };
    let bits_len = row_bytes.saturating_mul(h as usize);
    let bounds = [dest[0], dest[1], dest[0].saturating_add(dest[2] - 1), dest[1].saturating_add(dest[3] - 1)];
    // The picture's top row is at the top of the destination unless it is mirrored up and down: then it is stored first.
    let top_first = flip_y;
    // The reader decodes the pixels.
    if !t.out.charge_reader(0, (u64::from(w) * u64::from(h)) / 4 + 1) {
        return;
    }
    if opaque {
        let Some(mut r) = t.out.rec(ty::STRETCHDIBITS, (STRETCHDIBITS_FIXED - 8 + BMI).saturating_add(bits_len)) else {
            return;
        };
        r.i32(bounds[0]).i32(bounds[1]).i32(bounds[2]).i32(bounds[3]);
        r.i32(dest[0]).i32(dest[1]).i32(0).i32(0).i32(w as i32).i32(h as i32);
        r.u32(STRETCHDIBITS_FIXED as u32).u32(BMI as u32).u32((STRETCHDIBITS_FIXED + BMI) as u32).u32(u32::try_from(bits_len).unwrap_or(0));
        r.u32(0).u32(SRCCOPY).i32(dest[2]).i32(dest[3]);
        bmi(&mut r, w, h, 24);
        pixels(&mut r, image, false, flip_x, top_first);
    } else {
        let Some(mut r) = t.out.rec(ty::ALPHABLEND, (ALPHABLEND_FIXED - 8 + BMI).saturating_add(bits_len)) else {
            return;
        };
        r.i32(bounds[0]).i32(bounds[1]).i32(bounds[2]).i32(bounds[3]);
        r.i32(dest[0]).i32(dest[1]).i32(dest[2]).i32(dest[3]);
        alphablend_fields(&mut r, 255, AC_SRC_ALPHA, (w, h), bits_len);
        bmi(&mut r, w, h, 32);
        pixels(&mut r, image, true, flip_x, top_first);
    }
    t.painted = true;
}
