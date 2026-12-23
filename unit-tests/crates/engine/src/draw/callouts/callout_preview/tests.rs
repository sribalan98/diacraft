use super::*;
use crate::stencil::{CALLOUT_STYLES, CalloutStyle};

/// How many pixels are not white.
fn inked(p: &Preview) -> usize {
    p.rgba.as_chunks::<4>().0.iter().filter(|px| px[..3].iter().any(|c| *c < 200)).count()
}

#[test]
fn every_tile_draws_ink_on_white_and_no_two_tiles_are_the_same_picture() {
    let styles: Vec<&CalloutStyle> = CalloutStyle::all().collect();
    let pictures: Vec<Preview> = styles.iter().map(|s| preview(s, 50.0).unwrap_or_else(|e| panic!("{}: {e}", s.id))).collect();
    for (style, picture) in styles.iter().zip(&pictures) {
        let want = if style.collection() == "basic" { (120, 70) } else { (90, 54) };
        assert_eq!((picture.width, picture.height), want, "{}", style.id);
        assert_eq!(picture.rgba.len(), (picture.width * picture.height * 4) as usize);
        assert!(inked(picture) > 30, "{}: the tile shows something: {} pixels are ink", style.id, inked(picture));
        assert!(picture.rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255), "{}: the paper is opaque", style.id);
        // The corners are paper.
        assert_eq!(&picture.rgba[..4], &[255, 255, 255, 255], "{}", style.id);
    }
    for (i, a) in pictures.iter().enumerate() {
        for (j, b) in pictures.iter().enumerate().skip(i + 1) {
            assert_ne!(a.rgba, b.rgba, "{} and {} are drawn alike", styles[i].id, styles[j].id);
        }
    }
}

/// To look at the tiles: `CALLOUT_SHEET=/absolute/sheet.png cargo test -p diacraft-engine --lib -- --ignored a_contact_sheet`. Writes the tiles in rows of four, two pixels apart, the basic ones at 50
/// pixels to the inch and the designs at 120.
#[test]
#[ignore = "writes a picture to the path in CALLOUT_SHEET"]
#[expect(clippy::cast_possible_truncation, reason = "the sheet of contact-sheet tiles is a few hundred pixels wide, below u32")]
fn a_contact_sheet_of_the_tiles_is_written_where_the_environment_says() {
    let Some(path) = std::env::var_os("CALLOUT_SHEET") else { return };
    let tiles: Vec<Preview> = CalloutStyle::all().map(|s| preview(s, if s.collection() == "basic" { 50.0 } else { 120.0 }).unwrap()).collect();
    let w = tiles.iter().map(|t| t.width as usize).max().unwrap_or(1);
    let h = tiles.iter().map(|t| t.height as usize).max().unwrap_or(1);
    let (gap, per_row) = (2_usize, 4_usize);
    let rows = tiles.len().div_ceil(per_row);
    let (sheet_w, sheet_h) = (per_row * (w + gap), rows * (h + gap));
    let mut rgba = vec![160_u8; sheet_w * sheet_h * 4];
    for (n, tile) in tiles.iter().enumerate() {
        let (x0, y0) = ((n % per_row) * (w + gap), (n / per_row) * (h + gap));
        let (tw, th) = (tile.width as usize, tile.height as usize);
        for y in 0..th {
            let from = y * tw * 4;
            let to = ((y0 + y) * sheet_w + x0) * 4;
            rgba[to..to + tw * 4].copy_from_slice(&tile.rgba[from..from + tw * 4]);
        }
    }
    let png = diacraft_render::export::encode_png(sheet_w as u32, sheet_h as u32, &rgba, None).unwrap();
    std::fs::write(path, png).unwrap();
}

#[test]
fn a_size_that_is_not_a_number_or_is_out_of_range_is_refused_in_words() {
    for bad in [f64::NAN, f64::INFINITY, 0.0, -3.0, 7.9, 240.1, 1.0e9] {
        let e = preview(&CALLOUT_STYLES[0], bad).unwrap_err();
        assert!(e.contains("pixels to the inch"), "{bad}: {e}");
    }
}
