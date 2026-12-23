//! The reader of a BMP's headers on hostile bytes. `std::fmt::format` is stubbed by an
//! empty text: only the words of a refusal are made with it, and no law here reads them.
//!
//! **Not proved here:** the colour of a 16-bit or 32-bit pixel against the formula of a masked channel for every mask (the bound `r * max <= got * 255 < (r + 1) * max` is
//! a second divider beside the code's, the trap of a second circuit; masks of whole bytes are proved instead), and `decode_bmp` against `no_visible_pixels` (a bitmap of two by one
//! pixels in 146 symbolic bytes ran out of 20 GB at every header size, with `channel` stubbed by its laws). Their unit tests hold them.
use super::*;
use crate::frames::limits::MAX_PICTURE_PIXELS;

#[expect(dead_code, reason = "the stub's stand-in for `std::fmt::format`: only `kani::stub` names it")]
fn no_text(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

/// A channel for **every** value and mask: never a panic; 255 for a mask of 0; 0 when the value holds none of the mask's bits, and 255 when it holds them all.
#[kani::proof]
fn a_channel_of_a_pixel_is_255_for_no_mask_0_for_none_of_its_bits_and_255_for_all() {
    let (value, mask): (u32, u32) = (kani::any(), kani::any());
    let got = channel(value, mask);
    if mask == 0 {
        assert!(got == 255);
    } else if value & mask == 0 {
        assert!(got == 0);
    } else if value & mask == mask {
        assert!(got == 255);
    }
    kani::cover!(mask == 0, "no mask");
    kani::cover!((mask != 0) & (value & mask == mask), "every bit of the mask");
    kani::cover!((mask != 0) & (value & mask == 0), "none of the bits");
    kani::cover!((mask != 0) & (value & mask != 0) & (value & mask != mask), "some of the bits");
}

/// A channel for **every** value and mask that is not 0: 255 only when the value holds all of the mask's bits, and for a mask of at most eight bits 0 only when
/// it holds none (a wider mask rounds a small share down to 0).
#[kani::proof]
#[kani::solver(kissat)]
fn a_channel_of_a_pixel_is_255_only_for_all_of_its_bits_and_0_only_for_none_of_a_byte() {
    let (value, mask): (u32, u32) = (kani::any(), kani::any());
    kani::assume(mask != 0);
    let got = channel(value, mask);
    if got == 255 {
        assert!(value & mask == mask);
    }
    let narrow = (mask >> mask.trailing_zeros()) <= 255;
    if got == 0 && narrow {
        assert!(value & mask == 0);
    }
    kani::cover!((value & mask != mask) & (got == 254), "all but a share of the bits");
    kani::cover!(!narrow & (got == 0) & (value & mask != 0), "a small share of a wide mask");
}

/// A channel whose mask is one whole byte of the pixel (the masks of every 24-bit and 32-bit layout DiaCraft writes, and of the standard layout) is that
/// byte, for **every** value and each of the four bytes.
#[kani::proof]
fn a_channel_of_a_mask_of_one_whole_byte_is_that_byte() {
    let value: u32 = kani::any();
    let byte: u32 = kani::any();
    kani::assume(byte < 4);
    let shift = byte * 8;
    assert!(channel(value, 0xFF << shift) == (value >> shift) as u8);
    kani::cover!(byte == 0, "the lowest byte");
    kani::cover!(byte == 3, "the highest byte");
}

/// Where the pixels start for **every** `bfOffBits`, end of the headers and length of the colour table: the larger of
/// `bfOffBits` and the table's end, so never before either; `None` exactly when the table's end is past what an address holds.
#[kani::proof]
fn the_pixels_start_at_the_later_of_bf_off_bits_and_the_end_of_the_colour_table() {
    let (off, end, len): (usize, usize, usize) = (kani::any(), kani::any(), kani::any());
    match pixel_start(off, end, len) {
        Some(start) => {
            let table_end = end.checked_add(len);
            assert!(table_end.is_some_and(|table_end| start >= table_end && (start == table_end || start == off)));
            assert!(start >= off);
            kani::cover!(start == off, "bfOffBits is later");
            kani::cover!(start != off, "the table's end is later");
        }
        None => {
            assert!(end.checked_add(len).is_none());
            kani::cover!(true, "past what an address holds");
        }
    }
}

/// An alpha mask's alpha for **every** mask: none exactly for 0, else the mask itself.
#[kani::proof]
fn an_alpha_mask_of_0_says_no_alpha_and_any_other_is_the_mask() {
    let mask: u32 = kani::any();
    match alpha_from_mask(mask) {
        Some(alpha) => {
            assert!(mask != 0 && alpha == mask);
        }
        None => {
            assert!(mask == 0);
        }
    }
    kani::cover!(mask == 0, "a mask of 0");
    kani::cover!(mask == FOURTH_BYTE, "the fourth byte");
}

/// Reads the headers of `bytes`, and for a BMP they let through checks what the decoder takes from them: a size from 1 by 1 within the picture limits, a known
/// depth, every row within the bytes, and a colour table that ends where the pixels start or before.
fn check_layout(bytes: &[u8]) {
    match layout(bytes, None) {
        Ok(lay) => {
            assert!(lay.width >= 1 && lay.height >= 1);
            assert!(u64::from(lay.width) * u64::from(lay.height) <= MAX_PICTURE_PIXELS);
            assert!(matches!(lay.bits, 1 | 4 | 8 | 16 | 24 | 32));
            assert!(lay.row(bytes, lay.height as usize - 1).is_some());
            if lay.entries > 0 {
                assert!(lay.bits <= 8 && lay.entries <= 256);
                assert!(lay.entries.checked_mul(lay.entry).and_then(|len| lay.table_at.checked_add(len)).is_some_and(|end| end <= lay.start));
            }
            kani::cover!(lay.bits == 1, "1 bit");
            kani::cover!(lay.bits == 8, "8 bits");
            kani::cover!(lay.bits == 24, "24 bits");
            kani::cover!(lay.bits == 32, "32 bits");
            kani::cover!(lay.alpha.is_some(), "a bitmap with alpha");
        }
        Err(_) => {
            kani::cover!(true, "refused");
        }
    }
}

/// The headers of **every** file of 70 bytes (`layout`): never a panic or an overflow, and what they let through is a picture
/// within the limits whose every row and colour table is within the bytes.
#[kani::proof]
#[kani::stub(std::fmt::format, no_text)]
#[kani::unwind(5)]
fn the_headers_of_any_70_bytes_give_rows_and_a_colour_table_within_them() {
    let bytes: [u8; 70] = kani::any();
    check_layout(&bytes);
}

/// The same for every file of 70 bytes whose 40-byte header says a width and a height below 256 pixels (their high bytes are 0): the size checks with small sides.
#[kani::proof]
#[kani::stub(std::fmt::format, no_text)]
#[kani::unwind(8)]
fn the_headers_of_any_70_bytes_of_a_small_bitmap_give_rows_and_a_colour_table_within_them() {
    let mut bytes: [u8; 70] = kani::any();
    for at in [19, 20, 21, 23, 24, 25] {
        bytes[at] = 0;
    }
    check_layout(&bytes);
}
