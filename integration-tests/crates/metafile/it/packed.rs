//! A packed device-independent bitmap, as the Windows clipboard holds one (`CF_DIB`, `CF_DIBV5`).

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the test's bitmap sizes and field values are small and fit the record"
)]

use diacraft_metafile::packed_dib;

const MASKS: [u32; 4] = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000];

/// A header of `size` bytes with these fields and masks (after a 40-byte header, or inside a later one), then `rows`.
fn dib(size: u32, (width, height): (i32, i32), bpp: u16, compression: u32, masks: &[u32], rows: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(size.to_le_bytes());
    out.extend(width.to_le_bytes());
    out.extend(height.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(bpp.to_le_bytes());
    out.extend(compression.to_le_bytes());
    out.extend([0; 20]);
    while out.len() < size as usize {
        let at = (out.len() - 40) / 4;
        out.extend(masks.get(at).copied().unwrap_or(0).to_le_bytes());
    }
    if size == 40 {
        for mask in masks {
            out.extend(mask.to_le_bytes());
        }
    }
    out.extend_from_slice(rows);
    out
}

#[test]
fn the_rows_come_top_down_with_the_alpha_the_header_says() {
    let rows = [[10, 20, 30, 40].as_slice(), &[50, 60, 70, 80]].concat();
    let up = packed_dib(&dib(40, (1, 2), 32, 0, &[], &rows)).ok().unwrap();
    assert_eq!((up.width, up.height, up.rgba), (1, 2, vec![70, 60, 50, 255, 30, 20, 10, 255]), "bottom-up, no alpha");
    let down = packed_dib(&dib(40, (1, -2), 32, 0, &[], &rows)).ok().unwrap();
    assert_eq!(down.rgba, vec![30, 20, 10, 255, 70, 60, 50, 255]);
    for size in [56, 108, 124] {
        let alpha = packed_dib(&dib(size, (1, 2), 32, 3, &MASKS, &rows)).ok().unwrap();
        assert_eq!(alpha.rgba, vec![70, 60, 50, 80, 30, 20, 10, 40], "{size}");
    }
    // Bit fields after a 40-byte header, 16 bits: 5-6-5.
    let packed = packed_dib(&dib(40, (1, 1), 16, 3, &[0xF800, 0x07E0, 0x001F], &[0x1F, 0xF8, 0, 0])).ok().unwrap();
    assert_eq!(packed.rgba, vec![255, 0, 255, 255]);
}

#[test]
fn masks_repeated_after_a_later_header_are_passed_only_when_they_are_those_masks_and_the_rows_fit() {
    let rows = [10u8, 20, 30, 128];
    let mut repeated = dib(124, (1, 1), 32, 3, &MASKS, &[]);
    for mask in &MASKS[..3] {
        repeated.extend(mask.to_le_bytes());
    }
    repeated.extend(rows);
    assert_eq!(packed_dib(&repeated).ok().unwrap().rgba, vec![30, 20, 10, 128]);
    // Rows that happen to start with the masks' bytes and have no room for more are rows.
    let pixels: Vec<u8> = MASKS[..3].iter().flat_map(|m| m.to_le_bytes()).collect();
    let three = packed_dib(&dib(124, (3, 1), 32, 3, &MASKS, &pixels)).ok().unwrap();
    assert_eq!(three.rgba.len(), 12);
    assert_eq!(three.rgba[..4], [255, 0, 0, 0]);
}

/// A version 5 header (124 bytes) of 32-bit bit fields, `width` x 1, that says an embedded or linked colour profile of `profile` bytes
/// starts `at` bytes from the start of the header, then `body` (the rows and whatever follows them).
fn with_profile(cs_type: [u8; 4], width: i32, at: u32, profile: u32, body: &[u8]) -> Vec<u8> {
    let mut out = dib(124, (width, 1), 32, 3, &MASKS, body);
    // bV5CSType at 56 (the multi-character constant is stored last character first), bV5ProfileData at 112, bV5ProfileSize at 116.
    out[56..60].copy_from_slice(&cs_type);
    out[112..116].copy_from_slice(&at.to_le_bytes());
    out[116..120].copy_from_slice(&profile.to_le_bytes());
    out
}

#[test]
fn pixels_that_start_with_the_masks_stay_pixels_when_a_colour_profile_follows_the_rows() {
    // Three pixels whose bytes are the three masks. The rows end where the profile starts, so no copy of the masks is before them.
    let pixels: Vec<u8> = MASKS[..3].iter().flat_map(|m| m.to_le_bytes()).collect();
    let profile = [7u8; 16];
    let body = [pixels.as_slice(), &profile].concat();
    for cs_type in [*b"DEBM", *b"KNIL"] {
        let read = packed_dib(&with_profile(cs_type, 3, 124 + 12, 16, &body)).ok().unwrap();
        assert_eq!(read.rgba, vec![255, 0, 0, 0, 0, 255, 0, 0, 0, 0, 255, 0], "{cs_type:?}");
    }
}

#[test]
fn masks_repeated_before_the_rows_are_still_passed_when_a_colour_profile_follows_them() {
    let rows = [10u8, 20, 30, 128];
    let masks: Vec<u8> = MASKS[..3].iter().flat_map(|m| m.to_le_bytes()).collect();
    let body = [masks.as_slice(), &rows, &[7u8; 16]].concat();
    let read = packed_dib(&with_profile(*b"DEBM", 1, 124 + 12 + 4, 16, &body)).ok().unwrap();
    assert_eq!(read.rgba, vec![30, 20, 10, 128]);
}

#[test]
fn a_profile_offset_that_is_not_after_the_rows_bounds_nothing() {
    // Repeated masks, and a header that names a profile but gives no usable place for it: the repeated masks are still passed.
    let rows = [10u8, 20, 30, 128];
    let masks: Vec<u8> = MASKS[..3].iter().flat_map(|m| m.to_le_bytes()).collect();
    let body = [masks.as_slice(), &rows].concat();
    for at in [0, 124, 200, u32::MAX] {
        let read = packed_dib(&with_profile(*b"DEBM", 1, at, 16, &body)).ok().unwrap();
        assert_eq!(read.rgba, vec![30, 20, 10, 128], "{at}");
    }
}

#[test]
fn a_profile_that_cannot_fit_does_not_bound_the_rows() {
    // Repeated masks, then rows, and a header whose profile starts before the rows end and runs past the bytes: the offset is not trusted.
    let rows = [10u8, 20, 30, 128];
    let masks: Vec<u8> = MASKS[..3].iter().flat_map(|m| m.to_le_bytes()).collect();
    let body = [masks.as_slice(), &rows].concat();
    for (at, profile) in [(124 + 12, 16), (124 + 12 + 4, 16), (124 + 12, u32::MAX)] {
        let read = packed_dib(&with_profile(*b"DEBM", 1, at, profile, &body)).ok().unwrap();
        assert_eq!(read.rgba, vec![30, 20, 10, 128], "{at}, {profile}");
    }
}

#[test]
fn a_true_colour_table_longer_than_256_entries_moves_the_pixels_to_after_it() {
    // 24 bpp, clr_used = 257: the pixels follow all 257 entries, not the first 256.
    let mut out = dib(40, (1, 1), 24, 0, &[], &[]);
    out[32..36].copy_from_slice(&257u32.to_le_bytes());
    out.extend(std::iter::repeat_n(0u8, 257 * 4));
    out.extend_from_slice(&[0, 255, 0, 0]);
    let read = packed_dib(&out).ok().unwrap();
    assert_eq!(read.rgba, vec![0, 255, 0, 255]);
}

#[test]
fn a_bitmap_past_the_bounds_or_broken_is_refused_before_anything_is_made() {
    let why = |bytes: &[u8]| packed_dib(bytes).err().unwrap();
    assert!(why(&dib(40, (60_000, 60_000), 1, 0, &[], &[0; 8])).contains("megapixels"));
    assert!(why(&dib(40, (16_385, 1), 1, 0, &[], &[0; 8])).contains("megapixels"));
    for broken in [
        dib(40, (100, 100), 24, 0, &[], &[0; 8]),
        dib(40, (2, 2), 8, 1, &[], &[0; 8]),
        dib(40, (0, 2), 24, 0, &[], &[0; 8]),
        dib(40, (1, 0), 24, 0, &[], &[0; 8]),
        dib(39, (1, 1), 24, 0, &[], &[0; 8]),
        5_000u32.to_le_bytes().to_vec(),
        Vec::new(),
        vec![0xFF; 200],
    ] {
        assert!(why(&broken).contains("broken"), "{:?}", &broken[..broken.len().min(8)]);
    }
}

/// A colour profile of `profile` bytes between the header (and its colour table) and the rows, as a DIB loaded into memory keeps it, then the rows.
fn profile_first(cs_type: [u8; 4], table: &[u8], profile: &[u8], rows: &[u8], bpp: u16) -> Vec<u8> {
    let compression = if bpp == 32 { 3 } else { 0 };
    let masks: &[u32] = if bpp == 32 { &MASKS } else { &[] };
    let mut out = dib(124, (1, 1), bpp, compression, masks, table);
    out[32..36].copy_from_slice(&(table.len() as u32 / 4).to_le_bytes());
    out[56..60].copy_from_slice(&cs_type);
    out[112..116].copy_from_slice(&(124 + table.len() as u32).to_le_bytes());
    out[116..120].copy_from_slice(&(profile.len() as u32).to_le_bytes());
    out.extend_from_slice(profile);
    out.extend_from_slice(rows);
    out
}

#[test]
fn a_colour_profile_between_the_header_and_the_rows_is_passed() {
    let profile = [7u8; 16];
    for cs_type in [*b"DEBM", *b"KNIL"] {
        let read = packed_dib(&profile_first(cs_type, &[], &profile, &[10, 20, 30, 128], 32)).ok().unwrap();
        assert_eq!(read.rgba, vec![30, 20, 10, 128], "{cs_type:?}");
    }
    // After a colour table, which stays in its place: index 1 of the two entries.
    let table = [0, 0, 0, 0, 0, 0, 255, 0];
    let indexed = packed_dib(&profile_first(*b"DEBM", &table, &profile, &[1, 0, 0, 0], 8)).ok().unwrap();
    assert_eq!(indexed.rgba, vec![255, 0, 0, 255]);
    // A linked profile is a file name of any length: nine bytes, and the rows right after them.
    let name = *b"c:\\a.icm\0";
    assert_eq!(name.len(), 9);
    let linked = packed_dib(&profile_first(*b"KNIL", &[], &name, &[10, 20, 30, 128], 32)).ok().unwrap();
    assert_eq!(linked.rgba, vec![30, 20, 10, 128]);
}

#[test]
fn a_profile_before_the_rows_that_leaves_no_room_for_them_is_not_passed() {
    // The header's profile takes all the room after it: the rows are read where they would be without it, from the profile's bytes.
    let whole = profile_first(*b"DEBM", &[], &[7u8; 4], &[], 32);
    assert_eq!(packed_dib(&whole).ok().unwrap().rgba, vec![7, 7, 7, 7]);
}

#[test]
fn a_wmf_bitmap_with_a_profile_before_its_rows_is_read_past_it() {
    use diacraft_metafile::{Drawn, Image, parse};

    let bitmap = profile_first(*b"DEBM", &[], &[7u8; 16], &[10, 20, 30, 128], 32);
    // META_DIBSTRETCHBLT: SRCCOPY, the source height, width and corner, the destination's, and the bitmap.
    let mut params = crate::build::u32s(&[0x00CC_0020]);
    params.extend(crate::build::i16s(&[1, 1, 0, 0, 10, 10, 0, 0]));
    params.extend(bitmap);
    let window = crate::build::w(0x020C, &crate::build::i16s(&[100, 100]));
    let picture = parse(&crate::build::wmf(&[window, crate::build::w(0x0B41, &params)])).unwrap();
    let drawn: Vec<_> = picture
        .items
        .iter()
        .filter_map(|item| match &item.drawn {
            Drawn::Bitmap(b) => match &b.image {
                Image::Rgba { data, .. } => Some(data.to_vec()),
                Image::Encoded(_) => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(drawn, vec![vec![30, 20, 10, 255]], "{:?}", picture.report);
}
