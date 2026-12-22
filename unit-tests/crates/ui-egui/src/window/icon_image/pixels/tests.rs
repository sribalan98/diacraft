use super::*;

use super::super::decode;
use super::super::tests::{ico_32, png_4x4};

#[test]
fn a_32_bit_icon_is_read_with_its_alpha_and_its_rows_from_the_top() {
    let p = decode("ico", &ico_32()).unwrap();
    assert_eq!((p.width, p.height), (2, 2));
    assert_eq!(&p.rgba[0..4], [255, 0, 0, 128], "the top left is red at alpha 128");
    assert_eq!(&p.rgba[4..8], [0, 255, 0, 0], "the top right is green and clear");
    assert_eq!(&p.rgba[8..12], [0, 0, 255, 255], "the bottom left is blue");
    assert_eq!(&p.rgba[12..16], [255, 255, 255, 255]);
}

#[test]
fn premultiplying_scales_each_colour_by_its_alpha() {
    let p = Pixels { width: 2, height: 1, rgba: vec![200, 100, 50, 128, 10, 20, 30, 255] };
    assert_eq!(p.premultiplied(), [100, 50, 25, 128, 10, 20, 30, 255]);
    let clear = Pixels { width: 1, height: 1, rgba: vec![255, 255, 255, 0] };
    assert_eq!(clear.premultiplied(), [0, 0, 0, 0]);
}

#[test]
fn a_24_bit_icon_takes_its_clear_pixels_from_the_mask() {
    let mut dib = Vec::new();
    for n in [40_u32, 2, 4, 0x0018_0001, 0, 0, 0, 0, 0, 0] {
        dib.extend_from_slice(&n.to_le_bytes());
    }
    // Rows of 2 pixels (6 bytes) padded to 8: the bottom row blue, blue; the top row red, red.
    dib.extend_from_slice(&[255, 0, 0, 255, 0, 0, 0, 0]);
    dib.extend_from_slice(&[0, 0, 255, 0, 0, 255, 0, 0]);
    // The mask: the bottom row clear at its first pixel (bit 7 of the first byte), the top row all solid.
    dib.extend_from_slice(&[0b1000_0000, 0, 0, 0, 0, 0, 0, 0]);
    let mut out = vec![0, 0, 1, 0, 1, 0, 2, 2, 0, 0, 1, 0, 24, 0];
    out.extend_from_slice(&u32::try_from(dib.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&22_u32.to_le_bytes());
    out.extend_from_slice(&dib);
    let p = decode("ico", &out).unwrap();
    assert_eq!(&p.rgba[0..4], [255, 0, 0, 255]);
    assert_eq!(&p.rgba[8..12], [0, 0, 255, 0], "the masked pixel is clear");
    assert_eq!(&p.rgba[12..16], [0, 0, 255, 255]);
}

#[test]
fn a_png_and_a_png_inside_an_icon_are_read() {
    let png_bytes = png_4x4([10, 20, 30, 255]);
    let p = decode("png", &png_bytes).unwrap();
    assert_eq!((p.width, p.height, &p.rgba[0..4]), (4, 4, [10, 20, 30, 255].as_slice()));
    let mut ico = vec![0, 0, 1, 0, 1, 0, 4, 4, 0, 0, 1, 0, 32, 0];
    ico.extend_from_slice(&u32::try_from(png_bytes.len()).unwrap().to_le_bytes());
    ico.extend_from_slice(&22_u32.to_le_bytes());
    ico.extend_from_slice(&png_bytes);
    assert_eq!(decode("ico", &ico).unwrap(), p);
}

#[test]
fn a_bitmap_file_with_a_palette_is_read() {
    // A 2 by 2, 8-bit bitmap file: a palette of two entries (black, orange), rows from the bottom, each padded to 4 bytes.
    let mut dib = Vec::new();
    for n in [40_u32, 2, 2, 0x0008_0001, 0, 0, 0, 0, 2, 0] {
        dib.extend_from_slice(&n.to_le_bytes());
    }
    dib.extend_from_slice(&[0, 0, 0, 0, 0, 128, 255, 0]);
    dib.extend_from_slice(&[1, 0, 0, 0, 0, 1, 0, 0]);
    let mut file = b"BM".to_vec();
    file.extend_from_slice(&[0; 12]);
    file.extend_from_slice(&dib);
    let p = decode("bmp", &file).unwrap();
    assert_eq!((p.width, p.height), (2, 2));
    // The top row is the file's second: palette 0 then 1 is black then orange; the bottom row is orange then black.
    assert_eq!(&p.rgba[0..4], [0, 0, 0, 255]);
    assert_eq!(&p.rgba[4..8], [255, 128, 0, 255]);
    assert_eq!(&p.rgba[8..12], [255, 128, 0, 255]);
}
