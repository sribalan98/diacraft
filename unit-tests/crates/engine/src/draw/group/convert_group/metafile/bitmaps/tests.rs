use diacraft_doc::Value;

use super::*;

fn map() -> Map {
    Map { x: 96.0, y: 96.0, lengths: 96.0, scale: 1.0 }
}

/// A bitmap of 4 by 2 raw pixels with the corners given, of which `src` is shown.
fn item(corners: [[f64; 2]; 3], src: Option<[f64; 4]>) -> mf::BitmapItem {
    mf::BitmapItem { image: mf::Image::Rgba { width: 4, height: 2, data: Arc::new(vec![9; 32]) }, src, quad: corners }
}

fn posed(corners: [[f64; 2]; 3]) -> (f64, (bool, bool)) {
    let pose = pose(&item(corners, None), &map(), &mut Notes::default()).unwrap();
    (pose.angle.to_degrees().round(), pose.flip)
}

#[test]
fn the_corners_tell_the_turn_and_which_way_round_it_is() {
    assert_eq!(posed([[0.0, 0.0], [4.0, 0.0], [0.0, 2.0]]), (0.0, (false, false)));
    assert_eq!(posed([[4.0, 0.0], [0.0, 0.0], [4.0, 2.0]]), (0.0, (true, false)));
    assert_eq!(posed([[0.0, 2.0], [4.0, 2.0], [0.0, 0.0]]), (0.0, (false, true)));
    assert_eq!(posed([[4.0, 2.0], [0.0, 2.0], [4.0, 0.0]]).0.abs(), 180.0);
    assert_eq!(posed([[2.0, 0.0], [2.0, 4.0], [0.0, 0.0]]), (-90.0, (false, false)));
}

#[test]
fn a_part_of_a_bitmap_is_shown_as_a_crop_shows_it() {
    // The right half of the upper row.
    let b = item([[0.0, 0.0], [2.0, 0.0], [0.0, 1.0]], Some([2.0, 0.0, 2.0, 1.0]));
    let shape = Bitmaps::default().shape(1, &b, &map(), 96.0, &mut Notes::default()).unwrap();
    let cell = |name: &str| shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap();
    assert_eq!((cell("Width"), cell("Height")), (2.0, 1.0));
    assert_eq!((cell("ImgWidth"), cell("ImgHeight"), cell("ImgOffsetX"), cell("ImgOffsetY")), (4.0, 2.0, -2.0, -1.0));
}

#[test]
fn raw_pixels_that_do_not_fill_their_size_make_no_picture() {
    let image = mf::Image::Rgba { width: 4, height: 2, data: Arc::new(vec![9; 31]) };
    let b = mf::BitmapItem { image, ..item([[0.0, 0.0], [2.0, 0.0], [0.0, 1.0]], None) };
    let mut notes = Notes::default();
    assert!(Bitmaps::default().shape(1, &b, &map(), 96.0, &mut notes).is_none());
    assert_eq!(notes.lines().collect::<Vec<_>>(), ["a picture that cannot be read was left out (1)"]);
}

#[test]
fn a_size_a_header_says_is_counted_before_anything_is_decoded() {
    let mut header = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    header.extend_from_slice(b"IHDR");
    header.extend_from_slice(&4_000_u32.to_be_bytes());
    header.extend_from_slice(&3_000_u32.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    assert_eq!(pixels(&mf::Image::Encoded(Arc::new(header))), 12_000_000);
    assert_eq!(pixels(&mf::Image::Encoded(Arc::new(vec![1, 2, 3]))), 0);
}

/// A grey TIFF of 100 by 80 pixels. With `lies`, its directory says 1 by 1 first, in tags the header reader takes, and the true size in tags only the decoder takes.
#[expect(clippy::cast_possible_truncation, reason = "the test TIFF's tag count is a small number below u16 and u32")]
fn tiff(lies: bool) -> Vec<u8> {
    const SHORT: u16 = 3;
    const LONG: u16 = 4;
    const IFD: u16 = 13;
    let (wide, high) = (100_u32, 80_u32);
    let size: Vec<(u16, u16, u32)> = match lies {
        true => vec![(256, SHORT, 1), (256, IFD, wide), (257, SHORT, 1), (257, IFD, high)],
        false => vec![(256, SHORT, wide), (257, SHORT, high)],
    };
    let count = size.len() as u32 + 7;
    let pixels_at = 8 + 2 + 12 * count + 4;
    let rest =
        [(258, SHORT, 8), (259, SHORT, 1), (262, SHORT, 1), (273, LONG, pixels_at), (277, SHORT, 1), (278, LONG, high), (279, LONG, wide * high)];
    let mut file = b"II*\0\x08\0\0\0".to_vec();
    file.extend_from_slice(&(count as u16).to_le_bytes());
    for (tag, kind, value) in size.into_iter().chain(rest) {
        file.extend_from_slice(&tag.to_le_bytes());
        file.extend_from_slice(&kind.to_le_bytes());
        file.extend_from_slice(&1_u32.to_le_bytes());
        file.extend_from_slice(&value.to_le_bytes());
    }
    file.extend_from_slice(&[0; 4]);
    file.resize(file.len() + (wide * high) as usize, 128);
    file
}

#[test]
fn a_file_is_decoded_only_to_the_size_that_was_counted() {
    let honest = mf::Image::Encoded(Arc::new(tiff(false)));
    assert_eq!(pixels(&honest), 8_000);
    assert_eq!(make(&honest).map(|made| made.size), Some((100.0, 80.0)));

    let lying = mf::Image::Encoded(Arc::new(tiff(true)));
    assert_eq!(pixels(&lying), 1);
    assert!(make(&lying).is_none());
}
