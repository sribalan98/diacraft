use super::super::{FILE, MAX_COLOURS, decode, encode, palette, same_picture};
use super::Rgb;

const PAPER: [u8; 3] = [0xEF, 0xE9, 0xDC];

/// A picture of paper with a filled box and a ramp of soft edges: more colours than a palette holds.
fn sample() -> Rgb {
    let mut p = Rgb::filled(FILE.0, FILE.1, PAPER);
    for y in 20..60 {
        for x in 30..90 {
            p.pixels[(y * FILE.0 + x) as usize] = [0x33, 0x66, 0x99];
        }
    }
    for x in 0..200_u32 {
        let shade = u8::try_from(x).unwrap();
        p.pixels[(100 * FILE.0 + x) as usize] = [shade, 255 - shade, shade / 2];
    }
    p
}

#[test]
fn a_picture_comes_back_from_its_file_with_its_flat_colours_exact() {
    let picture = sample();
    let bytes = encode(&picture).unwrap();
    let back = decode(&bytes).unwrap();
    assert_eq!((back.width, back.height), FILE);
    assert_eq!(back.pixels[0], PAPER, "the paper is exact");
    assert_eq!(back.pixels[(30 * FILE.0 + 50) as usize], [0x33, 0x66, 0x99], "a flat fill is exact");
    let worst = back.pixels.iter().zip(&picture.pixels).map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap()).max().unwrap();
    assert!(worst < 64, "a soft edge moves to a near colour: {worst}");
    assert_eq!(encode(&picture).unwrap(), bytes, "the same pixels give the same bytes");
    assert!(palette(&picture.pixels, MAX_COLOURS).len() <= MAX_COLOURS);
}

#[test]
fn two_files_are_the_same_picture_within_a_shade_and_not_past_it() {
    let picture = sample();
    let held = encode(&picture).unwrap();
    assert_eq!(same_picture(&held, &held), Ok(()));
    // A shade apart in a few pixels: another machine's soft edges.
    let mut shaded = picture.clone();
    for x in 30..90 {
        shaded.pixels[(20 * FILE.0 + x) as usize] = [0x40, 0x70, 0xA0];
    }
    assert_eq!(same_picture(&held, &encode(&shaded).unwrap()), Ok(()));
    // The box moved: another picture.
    let mut moved = Rgb::filled(FILE.0, FILE.1, PAPER);
    moved.put(&Rgb::filled(60, 40, [0x33, 0x66, 0x99]), 34, 20);
    let why = same_picture(&encode(&moved).unwrap(), &held).unwrap_err();
    assert!(why.contains("pixels are another colour"), "{why}");
    assert!(same_picture(b"not a picture", &held).is_err());
    let small = encode(&Rgb::filled(4, 4, PAPER)).unwrap();
    assert!(same_picture(&small, &held).unwrap_err().contains("4 by 4"));
}

#[test]
fn premultiplied_pixels_are_laid_over_the_paper() {
    let pixels = [0, 0, 0, 0, 255, 0, 0, 255, 64, 0, 0, 128];
    let rgb = Rgb::over_paper(3, 1, &pixels, PAPER).unwrap();
    assert_eq!(rgb.pixels[0], PAPER, "nothing drawn: the paper");
    assert_eq!(rgb.pixels[1], [255, 0, 0], "opaque: the colour");
    assert_eq!(u32::from(rgb.pixels[2][0]), 64 + (0xEF * 127 + 127) / 255, "half: half of each");
    assert!(Rgb::over_paper(2, 2, &pixels, PAPER).is_none(), "pixels that do not fill the picture");
}
