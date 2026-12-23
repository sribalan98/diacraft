use super::*;

/// A 2 by 2 icon of 32-bit pixels: red, green over blue, white with alpha 0, 128, 255, 255 (rows from the bottom in the file).
pub(super) fn ico_32() -> Vec<u8> {
    let mut dib = Vec::new();
    for n in [40_u32, 2, 4, 0x0020_0001, 0, 0, 0, 0, 0, 0] {
        dib.extend_from_slice(&n.to_le_bytes());
    }
    // Bottom row first: blue and white; then the top row: red and green. Pixels are B, G, R, A.
    dib.extend_from_slice(&[255, 0, 0, 255, 255, 255, 255, 255]);
    dib.extend_from_slice(&[0, 0, 255, 128, 0, 255, 0, 0]);
    // The mask: 2 rows of 4 bytes, all clear bits.
    dib.extend_from_slice(&[0; 8]);
    let mut out = vec![0, 0, 1, 0, 1, 0, 2, 2, 0, 0, 1, 0, 32, 0];
    out.extend_from_slice(&u32::try_from(dib.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&22_u32.to_le_bytes());
    out.extend_from_slice(&dib);
    out
}

/// A 4 by 4 PNG of one colour.
pub(super) fn png_4x4(rgba: [u8; 4]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = ::png::Encoder::new(&mut out, 4, 4);
    encoder.set_color(::png::ColorType::Rgba);
    encoder.set_depth(::png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&rgba.repeat(16)).unwrap();
    writer.finish().unwrap();
    out
}

#[test]
fn the_larger_picture_of_an_icon_is_the_one_read() {
    // Two entries: a 2 by 2 bitmap and a 4 by 4 PNG; the PNG is larger.
    let small = ico_32();
    let dib = &small[22..];
    let png_bytes = png_4x4([1, 2, 3, 255]);
    let mut ico = vec![0, 0, 1, 0, 2, 0];
    ico.extend_from_slice(&[2, 2, 0, 0, 1, 0, 32, 0]);
    ico.extend_from_slice(&u32::try_from(dib.len()).unwrap().to_le_bytes());
    ico.extend_from_slice(&38_u32.to_le_bytes());
    ico.extend_from_slice(&[4, 4, 0, 0, 1, 0, 32, 0]);
    ico.extend_from_slice(&u32::try_from(png_bytes.len()).unwrap().to_le_bytes());
    ico.extend_from_slice(&u32::try_from(38 + dib.len()).unwrap().to_le_bytes());
    ico.extend_from_slice(dib);
    ico.extend_from_slice(&png_bytes);
    let p = decode("ico", &ico).unwrap();
    assert_eq!((p.width, p.height), (4, 4));
}

#[test]
fn hostile_bytes_are_none_and_never_a_panic() {
    // Every prefix and every single-byte change of a good icon, a PNG and a bitmap.
    let good = [ico_32(), png_4x4([1, 2, 3, 4])];
    for bytes in &good {
        for cut in 0..bytes.len() {
            let _ = decode("ico", &bytes[..cut]);
            let _ = decode("png", &bytes[..cut]);
            let _ = decode("bmp", &bytes[..cut]);
        }
        for at in 0..bytes.len() {
            for value in [0_u8, 1, 0x7f, 0x80, 0xff] {
                let mut bad = bytes.clone();
                bad[at] = value;
                let _ = decode("ico", &bad);
                let _ = decode("png", &bad);
                let _ = decode("bmp", &bad);
            }
        }
    }
    assert!(decode("ico", &[]).is_none() && decode("gif", &ico_32()).is_none() && decode("emf", &[0; 64]).is_none());
    // A picture that says it is 65,535 pixels wide and has no pixels: refused before anything is made.
    let mut huge = ico_32();
    huge[22 + 4..22 + 8].copy_from_slice(&65_535_u32.to_le_bytes());
    assert!(decode("ico", &huge).is_none());
    // An icon that says it holds a picture far past its end.
    let mut far = ico_32();
    far[18..22].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(decode("ico", &far).is_none());
}

/// A bitmap of 32-bit pixels by bit fields has three colour masks between its header of 40 bytes and its rows: the masks are no pixels, and the picture is the one the same rows make
/// with no masks.
#[test]
fn the_colour_masks_of_a_bitmap_by_bit_fields_are_not_pixels() {
    let rows = [255_u8, 0, 0, 255, 255, 255, 255, 255, 0, 0, 255, 128, 0, 255, 0, 64];
    let bitmap = |compression: u32, masks: &[u32]| {
        let rows_at = 14 + 40 + 4 * u32::try_from(masks.len()).unwrap();
        let mut out = b"BM".to_vec();
        for n in [rows_at + 16, 0, rows_at, 40, 2, 2, 0x0020_0001, compression, 16, 0, 0, 0, 0] {
            out.extend_from_slice(&n.to_le_bytes());
        }
        masks.iter().for_each(|mask| out.extend_from_slice(&mask.to_le_bytes()));
        out.extend_from_slice(&rows);
        out
    };
    let plain = decode("bmp", &bitmap(0, &[])).unwrap();
    assert_eq!(plain.rgba, [255, 0, 0, 128, 0, 255, 0, 64, 0, 0, 255, 255, 255, 255, 255, 255], "red and green over blue and white");
    let by_fields = decode("bmp", &bitmap(3, &[0x00ff_0000, 0x0000_ff00, 0x0000_00ff])).unwrap();
    assert_eq!(by_fields.rgba, plain.rgba);
    let icon = |compression: u32, masks: &[u32]| {
        let mut dib = Vec::new();
        for n in [40_u32, 2, 4, 0x0020_0001, compression, 16, 0, 0, 0, 0] {
            dib.extend_from_slice(&n.to_le_bytes());
        }
        masks.iter().for_each(|mask| dib.extend_from_slice(&mask.to_le_bytes()));
        dib.extend_from_slice(&rows);
        dib.extend_from_slice(&[0; 8]);
        let mut out = vec![0, 0, 1, 0, 1, 0, 2, 2, 0, 0, 1, 0, 32, 0];
        out.extend_from_slice(&u32::try_from(dib.len()).unwrap().to_le_bytes());
        out.extend_from_slice(&22_u32.to_le_bytes());
        out.extend_from_slice(&dib);
        out
    };
    assert_eq!(decode("ico", &icon(0, &[])).unwrap().rgba, plain.rgba);
    assert_eq!(decode("ico", &icon(3, &[0x00ff_0000, 0x0000_ff00, 0x0000_00ff])).unwrap().rgba, plain.rgba);
}

#[test]
fn a_bitmap_whose_rows_start_past_its_end_is_no_picture() {
    let rows = [255_u8, 0, 0, 255, 255, 255, 255, 255, 0, 0, 255, 128, 0, 255, 0, 64];
    let mut bitmap = b"BM".to_vec();
    for n in [70_u32, 0, 54, 40, 2, 2, 0x0020_0001, 0, 16, 0, 0, 0, 0] {
        bitmap.extend_from_slice(&n.to_le_bytes());
    }
    bitmap.extend_from_slice(&rows);
    for beyond in [u32::try_from(bitmap.len() + 1).unwrap(), u32::MAX] {
        let mut bad = bitmap.clone();
        bad[10..14].copy_from_slice(&beyond.to_le_bytes());
        assert!(decode("bmp", &bad).is_none());
    }
}
