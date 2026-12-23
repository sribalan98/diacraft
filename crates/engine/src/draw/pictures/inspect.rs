//! What a picture's header says of its size and format.

use super::bytes::{be32, le_i32, le16, le32};
use super::{Format, Info, MAX_PICTURE_PIXELS, PIXELS_PER_INCH, WORDS_FORMATS, cut_short, jpeg_size, no_size, sniff, tiff_size};
use crate::draw::Problem;

/// What a picture's header says of it. Refused, in words, for bytes of no format, a header cut short, a size of 0 and a picture of more than [`MAX_PICTURE_PIXELS`] pixels.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "le16 values are 16-bit, a raster side is at most MAX_PICTURE_PIXELS (16,777,216), and a frame difference of two 32-bit values is below 2^32, exact in f64"
)]
pub fn inspect(bytes: &[u8]) -> Result<Info, Problem> {
    if bytes.is_empty() {
        return Err(Problem::bad("the file is empty"));
    }
    let Some(format) = sniff(bytes) else {
        if diacraft_doc::standin::is_svg(bytes) {
            return Err(Problem::bad(format!("the file is an SVG drawing, which is not taken here: it takes {WORDS_FORMATS}")));
        }
        return Err(Problem::bad(format!(
            "the file is not a picture DiaCraft holds: it takes {WORDS_FORMATS}, told by the bytes and not by the name"
        )));
    };
    let pixels = |w: u32, h: u32| -> Result<Info, Problem> {
        if w == 0 || h == 0 {
            return Err(no_size());
        }
        if u64::from(w) * u64::from(h) > MAX_PICTURE_PIXELS {
            return Err(Problem::bad(format!(
                "the picture is {w} by {h} pixels, which is more than the {} megapixels a picture may have",
                MAX_PICTURE_PIXELS / (1024 * 1024)
            )));
        }
        Ok(Info { format, width: f64::from(w) / PIXELS_PER_INCH, height: f64::from(h) / PIXELS_PER_INCH })
    };
    match format {
        Format::Png => {
            if bytes.get(12..16) != Some(b"IHDR".as_slice()) {
                return Err(cut_short("PNG"));
            }
            pixels(be32(bytes, 16).ok_or_else(|| cut_short("PNG"))?, be32(bytes, 20).ok_or_else(|| cut_short("PNG"))?)
        }
        Format::Jpeg => {
            let (w, h) = jpeg_size(bytes).ok_or_else(|| cut_short("JPEG"))?;
            pixels(w, h)
        }
        Format::Gif => pixels(le16(bytes, 6).ok_or_else(|| cut_short("GIF"))?, le16(bytes, 8).ok_or_else(|| cut_short("GIF"))?),
        Format::Bmp => {
            let header = le32(bytes, 14).ok_or_else(|| cut_short("BMP"))?;
            let (w, h) = if header == 12 {
                (i64::from(le16(bytes, 18).ok_or_else(|| cut_short("BMP"))?), i64::from(le16(bytes, 20).ok_or_else(|| cut_short("BMP"))?))
            } else {
                (i64::from(le_i32(bytes, 18).ok_or_else(|| cut_short("BMP"))?), i64::from(le_i32(bytes, 22).ok_or_else(|| cut_short("BMP"))?))
            };
            // A negative height is a picture stored top down; a negative width is none.
            if w <= 0 || h == 0 {
                return Err(no_size());
            }
            pixels(u32::try_from(w).map_err(|_| no_size())?, u32::try_from(h.unsigned_abs()).map_err(|_| no_size())?)
        }
        Format::Tiff => {
            let (w, h) = tiff_size(bytes).ok_or_else(|| cut_short("TIFF"))?;
            pixels(w, h)
        }
        Format::Emf => {
            // The record's size is at least the 88 bytes of the header, and the frame (hundredths of a millimetre) is the picture's size.
            if bytes.len() < 88 {
                return Err(cut_short("EMF"));
            }
            let at = |n: usize| le_i32(bytes, n).map(i64::from).ok_or_else(|| cut_short("EMF"));
            let (w, h) = (at(32)? - at(24)?, at(36)? - at(28)?);
            if w <= 0 || h <= 0 {
                return Err(no_size());
            }
            Ok(Info { format, width: w as f64 / 2_540.0, height: h as f64 / 2_540.0 })
        }
        Format::Wmf => {
            if bytes.starts_with(&[0xD7, 0xCD, 0xC6, 0x9A]) {
                if bytes.len() < 22 {
                    return Err(cut_short("WMF"));
                }
                let at = |n: usize| le16(bytes, n).map(|v| i64::from(v as u16 as i16)).ok_or_else(|| cut_short("WMF"));
                let (w, h) = ((at(10)? - at(6)?).abs(), (at(12)? - at(8)?).abs());
                let per_inch = i64::from(le16(bytes, 14).ok_or_else(|| cut_short("WMF"))?);
                if w == 0 || h == 0 || per_inch == 0 {
                    return Err(no_size());
                }
                Ok(Info { format, width: w as f64 / per_inch as f64, height: h as f64 / per_inch as f64 })
            } else {
                // A WMF that is not placeable says no size: two inches by two.
                Ok(Info { format, width: 2.0, height: 2.0 })
            }
        }
        // `sniff` never says SVG: an SVG is read by `read_picture`.
        Format::Svg => Err(Problem::bad(format!("the file is an SVG drawing, which is not taken here: it takes {WORDS_FORMATS}"))),
    }
}
