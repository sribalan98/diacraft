//! A master's icon as pixels, for a tile of the Shapes window.
//!
//! A stencil file keeps an icon for a master as base64 text, and the engine hands the window the decoded bytes (`OpenedStencil::icon_bytes`) with the
//! kind of picture its first bytes say: mostly **ICO**, then PNG and BMP. This reads those three; a GIF, a JPEG, a metafile or anything else is not
//! read, and the tile is drawn from the master itself instead (`stencils.rs`).
//!
//! **The bytes are a file's, so they are hostile.** Every offset and length is looked up with `get` and added with a checked sum, the sides are
//! held to [`MAX_SIDE`] before any pixel is made, an icon holding several pictures is read at the largest one that is not over the cap, and
//! what does not fit is `None`, never a panic and never a guess. Compressed bitmaps (run-length) are not read.

mod dib;
mod pixels;

pub use pixels::Pixels;

use dib::Dib;

use std::io::Cursor;

/// The longest side of an icon, in pixels, that is read. Real icons are 16 to 48; the format allows 256.
pub const MAX_SIDE: usize = 256;

/// The pixels of an icon of the kind `format` (the engine's word: `ico`, `png`, `bmp`, ...), or `None` when the kind is not one read or the bytes
/// are not a picture of it.
pub fn decode(format: &str, bytes: &[u8]) -> Option<Pixels> {
    match format {
        "png" => png(bytes),
        "ico" => ico(bytes),
        "bmp" => bmp(bytes),
        _ => None,
    }
}

fn le16(bytes: &[u8], at: usize) -> Option<usize> {
    let b = bytes.get(at..at.checked_add(2)?)?;
    Some(usize::from(u16::from_le_bytes([*b.first()?, *b.get(1)?])))
}

/// A 32-bit length or offset.
fn le32(bytes: &[u8], at: usize) -> Option<usize> {
    usize::try_from(diacraft_render::le32(bytes, at)?).ok()
}

fn side_ok(width: usize, height: usize) -> bool {
    (1..=MAX_SIDE).contains(&width) && (1..=MAX_SIDE).contains(&height)
}

/// A PNG, whatever its colour type or depth, as RGBA.
fn png(bytes: &[u8]) -> Option<Pixels> {
    let mut decoder = ::png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(::png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = {
        let info = reader.info();
        (usize::try_from(info.width).ok()?, usize::try_from(info.height).ok()?)
    };
    if !side_ok(width, height) {
        return None;
    }
    let mut buf = vec![0_u8; reader.output_buffer_size().filter(|n| *n <= MAX_SIDE * MAX_SIDE * 8)?];
    let frame = reader.next_frame(&mut buf).ok()?;
    let data = buf.get(..frame.buffer_size())?;
    let mut rgba = Vec::with_capacity(width * height * 4);
    match frame.color_type {
        ::png::ColorType::Rgba => rgba.extend_from_slice(data),
        ::png::ColorType::Rgb => data.as_chunks::<3>().0.iter().for_each(|[r, g, b]| rgba.extend_from_slice(&[*r, *g, *b, 255])),
        ::png::ColorType::GrayscaleAlpha => data.as_chunks::<2>().0.iter().for_each(|[g, a]| rgba.extend_from_slice(&[*g, *g, *g, *a])),
        ::png::ColorType::Grayscale => data.iter().for_each(|g| rgba.extend_from_slice(&[*g, *g, *g, 255])),
        ::png::ColorType::Indexed => return None,
    }
    (rgba.len() == width * height * 4).then_some(Pixels { width, height, rgba })
}

/// An ICO file: a directory of pictures, each a PNG or a bitmap with no file header. The largest that is within the cap is read.
fn ico(bytes: &[u8]) -> Option<Pixels> {
    if le16(bytes, 0)? != 0 || le16(bytes, 2)? != 1 {
        return None;
    }
    let count = le16(bytes, 4)?.min(256);
    let mut best: Option<(usize, usize, usize)> = None;
    for n in 0..count {
        let at = 6 + n * 16;
        let (w, h) = (usize::from(*bytes.get(at)?), usize::from(*bytes.get(at + 1)?));
        // A side of 0 means 256.
        let (w, h) = (if w == 0 { 256 } else { w }, if h == 0 { 256 } else { h });
        let (size, offset) = (le32(bytes, at + 8)?, le32(bytes, at + 12)?);
        if side_ok(w, h) && best.is_none_or(|(area, ..)| w * h > area) {
            best = Some((w * h, offset, size));
        }
    }
    let (_, offset, size) = best?;
    let picture = bytes.get(offset..offset.checked_add(size)?)?;
    if picture.starts_with(&[0x89, b'P', b'N', b'G']) { png(picture) } else { dib(picture, true, None) }
}

/// A BMP file: its 14-byte header, then a bitmap.
fn bmp(bytes: &[u8]) -> Option<Pixels> {
    if !bytes.starts_with(b"BM") {
        return None;
    }
    let rows = le32(bytes, 10)?.checked_sub(14);
    dib(bytes.get(14..)?, false, rows)
}

/// The header of a device-independent bitmap and the slices it points at. `in_icon`: the height counts the picture and the mask under it.
fn dib_header(bytes: &[u8], in_icon: bool, file_rows: Option<usize>) -> Option<Dib<'_>> {
    let header = le32(bytes, 0)?;
    if header < 40 || bytes.len() < header {
        return None;
    }
    let width = le32(bytes, 4)?;
    let raw_height = i64::from(i32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?));
    let bits = le16(bytes, 14)?;
    let compression = le32(bytes, 16)?;
    let used = le32(bytes, 32)?;
    // Uncompressed, or 32 bits by bit fields (read as the usual BGRA).
    if compression != 0 && !(compression == 3 && bits == 32) {
        return None;
    }
    let mut height = usize::try_from(raw_height.unsigned_abs()).ok()?;
    if in_icon {
        height /= 2;
    }
    if !side_ok(width, height) || !matches!(bits, 1 | 4 | 8 | 24 | 32) {
        return None;
    }
    let colours = if bits > 8 {
        0
    } else if used == 0 {
        1_usize << bits
    } else {
        used.min(1_usize << bits)
    };
    let palette_len = colours.checked_mul(4)?;
    let palette = bytes.get(header..header.checked_add(palette_len)?)?;
    let masks = if compression == 3 && header == 40 { 12 } else { 0 };
    let mut rows_at = header.checked_add(palette_len)?.checked_add(masks)?;
    if let Some(file_rows) = file_rows {
        rows_at = rows_at.max(file_rows);
    }
    let stride = (width.checked_mul(bits)?.checked_add(31)? / 32) * 4;
    let rows_len = stride.checked_mul(height)?;
    let rows = bytes.get(rows_at..rows_at.checked_add(rows_len)?)?;
    let mask_stride = width.div_ceil(32) * 4;
    let mask_at = rows_at.checked_add(rows_len)?;
    let mask = in_icon.then(|| bytes.get(mask_at..mask_at.checked_add(mask_stride.checked_mul(height)?)?)).flatten();
    Some(Dib { width, height, bits, top_down: raw_height < 0, palette, rows, stride, mask, mask_stride })
}

/// A device-independent bitmap: its header, a palette for 8 bits or fewer, then rows from the bottom. `in_icon`: the height counts the picture and
/// a 1-bit mask under it (the mask's set bits are clear pixels), as an icon holds it.
fn dib(bytes: &[u8], in_icon: bool, file_rows: Option<usize>) -> Option<Pixels> {
    let d = dib_header(bytes, in_icon, file_rows)?;
    let mut rgba = vec![0_u8; d.width * d.height * 4];
    let mut any_alpha = false;
    for y in 0..d.height {
        // The file's rows run from the bottom unless the height was negative.
        let from = if d.top_down { y } else { d.height - 1 - y };
        let row = d.rows.get(from * d.stride..(from + 1) * d.stride)?;
        for x in 0..d.width {
            let pixel = d.pixel(row, x)?;
            any_alpha |= pixel[3] != 0;
            let at = (y * d.width + x) * 4;
            rgba.get_mut(at..at + 4)?.copy_from_slice(&pixel);
        }
    }
    // A 32-bit picture with no alpha at all has its transparency in the mask, like the others.
    if !(d.bits == 32 && any_alpha) {
        for y in 0..d.height {
            for x in 0..d.width {
                if let Some(alpha) = rgba.get_mut((y * d.width + x) * 4 + 3) {
                    *alpha = if d.masked(x, y) { 0 } else { 255 };
                }
            }
        }
    }
    Some(Pixels { width: d.width, height: d.height, rgba })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/icon_image/tests.rs"]
mod tests;
