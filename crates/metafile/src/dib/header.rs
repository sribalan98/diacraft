//! The header of a device-independent bitmap: its size, row order, bits per pixel, masks and palette.

use crate::bytes::Bytes;
use crate::limits::{MAX_BITMAP_PIXELS, MAX_BITMAP_SIDE};

use super::{BI_BITFIELDS, Refusal};

const BI_RGB: u32 = 0;

pub(super) struct Header {
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) top_down: bool,
    pub(super) bpp: u32,
    pub(super) masks: [u32; 3],
    pub(super) pal_off: usize,
    pub(super) pal_n: usize,
    /// A 32-bit pixel's alpha mask; 0 for none.
    pub(super) alpha: u32,
}

impl Header {
    pub(super) fn read(info: Bytes) -> Result<Header, Refusal> {
        let bad = || Refusal::Undecodable;
        let size = info.count(0).ok_or_else(bad)?;
        let w = info.i32(4).ok_or_else(bad)?;
        let h = info.i32(8).ok_or_else(bad)?;
        let bpp = u32::from(info.u16(14).ok_or_else(bad)?);
        let comp = info.u32(16).ok_or_else(bad)?;
        let clr_used = info.count(32).ok_or_else(bad)?;
        if size < 40 || w <= 0 || h == 0 || !matches!(bpp, 1 | 4 | 8 | 16 | 24 | 32) || !matches!(comp, BI_RGB | BI_BITFIELDS) {
            return Err(Refusal::Undecodable);
        }
        let (w, height) = (w.unsigned_abs(), h.unsigned_abs());
        if w > MAX_BITMAP_SIDE || height > MAX_BITMAP_SIDE || u64::from(w) * u64::from(height) > MAX_BITMAP_PIXELS {
            return Err(Refusal::TooBig);
        }
        let masks = if comp == BI_BITFIELDS {
            [info.u32(40).ok_or_else(bad)?, info.u32(44).ok_or_else(bad)?, info.u32(48).ok_or_else(bad)?]
        } else if bpp == 16 {
            [0x7C00, 0x03E0, 0x001F]
        } else {
            [0x00FF_0000, 0x0000_FF00, 0x0000_00FF]
        };
        // Masks follow a 40-byte header as three words; a later header holds them inside.
        let masks_len = if comp == BI_BITFIELDS && size == 40 { 12 } else { 0 };
        let pal_off = size.checked_add(masks_len).ok_or_else(bad)?;
        let pal_n = match (bpp <= 8, clr_used) {
            (true, 0) => 1usize << bpp,
            (true, n) => n.min(1usize << bpp),
            // Deeper formats may carry a colour table the pixels do not use.
            (false, _) => 0,
        };
        Ok(Header { w, h: height, top_down: h < 0, bpp, masks, pal_off, pal_n, alpha: 0 })
    }
}
