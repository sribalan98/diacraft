//! The file header a bitmap lacks where it is stored packed, so that a reader of BMP files takes it.

use crate::bytes::Bytes;
use crate::dib::packed_rows_start;

/// The size of the file header.
const FILE_HEADER: u32 = 14;
/// The core header, whose colour table has entries of three bytes.
const CORE_HEADER: usize = 12;
/// Four masks after a 40-byte header.
const BI_ALPHABITFIELDS: u32 = 6;

/// The 14 bytes that make the packed bitmap `dib`, a header and what follows it, a BMP file when they are put in front of it. `None` for bytes that do not start
/// with a whole bitmap header, or that are too long for a file that counts its bytes in 32 bits.
pub fn bmp_file_header(dib: &[u8]) -> Option<[u8; 14]> {
    let pixels = u32::try_from(pixels_at(dib)?).ok()?.checked_add(FILE_HEADER)?;
    let size = u32::try_from(dib.len()).ok()?.checked_add(FILE_HEADER)?;
    let mut header = [0u8; 14];
    header.get_mut(..2)?.copy_from_slice(b"BM");
    header.get_mut(2..6)?.copy_from_slice(&size.to_le_bytes());
    header.get_mut(10..14)?.copy_from_slice(&pixels.to_le_bytes());
    Some(header)
}

/// Where the pixels of a packed bitmap start.
fn pixels_at(dib: &[u8]) -> Option<usize> {
    let b = Bytes(dib);
    let size = b.count(0)?;
    let at = match size {
        CORE_HEADER => {
            let bits = u32::from(b.u16(10)?);
            let colours = if bits <= 8 { 1usize.checked_shl(bits)? } else { 0 };
            CORE_HEADER.checked_add(colours.checked_mul(3)?)?
        }
        40 if b.u32(16)? == BI_ALPHABITFIELDS => 56,
        40.. => packed_rows_start(dib)?,
        _ => return None,
    };
    (at <= dib.len()).then_some(at)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/metafile/src/bmp/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/metafile/src/bmp/kani_proofs.rs"]
mod kani_proofs;
