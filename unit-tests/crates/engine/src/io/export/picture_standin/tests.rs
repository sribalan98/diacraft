use super::*;

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

fn png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut out).unwrap();
    out.truncate(info.buffer_size());
    (info.width, info.height, out)
}

/// RFC 9649: a lossless WebP of 2 by 2 pixels decodes to its pixels, at its own size whatever the frame's.
#[test]
fn a_webp_is_its_own_pixels_at_its_own_size() {
    let made = draw(&diacraft_testkit::picture::webp_2x2(), Original::Webp, (300, 150), SAVE.frame).unwrap();
    assert_eq!(png(&made), (2, 2, diacraft_testkit::picture::WEBP_2X2_PIXELS.to_vec()));
}

#[test]
fn an_svg_is_drawn_at_the_size_given_on_a_transparent_ground() {
    let half = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><rect width="50" height="50" fill="rgb(0,128,0)"/></svg>"#;
    let (w, h, px) = png(&draw(half, Original::Svg, (100, 80), SAVE.frame).unwrap());
    assert_eq!((w, h), (100, 80));
    assert_eq!(&px[(40 * 100 + 25) * 4..][..4], &[0, 128, 0, 255], "the left half is the rectangle's, stretched to the box");
    assert_eq!(px[(40 * 100 + 75) * 4 + 3], 0, "the right half is transparent");
    // A drawing of nothing is transparent, and one that is refused is not a picture.
    let (w, h, px) = png(&draw(br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#, Original::Svg, (3, 2), SAVE.frame).unwrap());
    assert_eq!((w, h, px), (3, 2, vec![0; 24]));
    assert!(draw(b"<picture/>", Original::Svg, (3, 2), SAVE.frame).is_err());
    assert!(draw(b"RIFF\x16\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\x01\0\0\0\0\0", Original::Webp, (3, 2), SAVE.frame).is_err());
}

/// The bounds of a call: the pictures, the pixels and the bytes read are counted, and nothing past any of them is drawn.
#[test]
fn a_call_draws_within_its_bounds_and_counts_what_it_draws() {
    // A WebP that does not read costs the frame it will be a placeholder in.
    let broken = Wanted { media: png_media(b"RIFF\0\0\0\0WEBPnone".to_vec()), kind: Original::Webp, size: (20, 10), first: String::new(), more: 0 };
    let mut small = Budget::new(Bounds { pixels: 199, ..SAVE });
    assert!(!small.admit(&broken));
    let w = |n: usize, size: (u32, u32)| {
        let bytes = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\">{}</svg>", " ".repeat(n));
        Wanted { media: png_media(bytes.into_bytes()), kind: Original::Svg, size, first: String::new(), more: 0 }
    };
    let len = w(0, (1, 1)).media.bytes.len() as u64;
    let mut budget = Budget::new(Bounds { drawn: 3, pixels: 100, input: 3 * len, ..SAVE });
    let mut late = Budget::new(Bounds { total: Duration::ZERO, ..SAVE });
    assert!(!late.admit(&w(0, (1, 1))), "past the time of the call");
    assert!(budget.admit(&w(0, (10, 5))) && budget.admit(&w(0, (10, 4))));
    assert!(!budget.admit(&w(0, (10, 2))), "one pixel row past 100");
    assert!(!budget.admit(&w(usize::try_from(len).unwrap() + 1, (1, 1))), "past the bytes");
    assert!(budget.admit(&w(0, (5, 2))));
    assert!(!budget.admit(&w(0, (1, 1))), "a fourth picture");
    assert_eq!((budget.drawn, budget.pixels, budget.input), (3, 100, 3 * len));
}

/// The time of a call is read from the clock it was given, moved by hand here: a picture is admitted up to the call's total and refused at it, and a picture drawn once the total has
/// passed has no time left and is the placeholder.
#[test]
fn the_time_of_a_call_is_read_from_the_clock_it_was_given() {
    static PASSED_MS: AtomicU64 = AtomicU64::new(0);
    static START: OnceLock<Instant> = OnceLock::new();
    fn clock() -> Instant {
        *START.get_or_init(Instant::now) + Duration::from_millis(PASSED_MS.load(Ordering::SeqCst))
    }
    let many = br#"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="30"><rect width="5" height="5"/><rect x="10" width="5" height="5"/><rect x="20" width="5" height="5"/><text x="1" y="20">words</text></svg>"#;
    let w = Wanted { media: png_media(many.to_vec()), kind: Original::Svg, size: (30, 30), first: String::new(), more: 0 };
    let total = u64::try_from(SAVE.total.as_millis()).unwrap();
    let mut budget = Budget::timed(SAVE, clock);
    PASSED_MS.store(total - 1, Ordering::SeqCst);
    assert!(budget.admit(&w), "a millisecond before the total");
    PASSED_MS.store(total, Ordering::SeqCst);
    assert!(!budget.admit(&w), "at the total of the call");
    assert!(!budget.draw(&w).1, "no time is left to draw it with");
    PASSED_MS.store(0, Ordering::SeqCst);
    assert!(budget.draw(&w).1, "and with time left it is drawn");
}

/// A picture whose drawing the time of the call cut off is the placeholder, not a part of the picture.
#[test]
fn an_svg_cut_by_its_time_is_not_a_picture() {
    let many = br#"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="30"><rect width="5" height="5"/><rect x="10" width="5" height="5"/><rect x="20" width="5" height="5"/><text x="1" y="20">words</text></svg>"#;
    assert!(draw(many, Original::Svg, (30, 30), SAVE.frame).is_ok());
    assert!(draw(many, Original::Svg, (30, 30), Duration::ZERO).is_err(), "cut by the frame's time");
}

/// A picture that many shapes show and that cannot be drawn is one note, which says how many show it.
#[test]
fn one_picture_that_cannot_be_drawn_is_one_note_however_many_shapes_show_it() {
    use diacraft_doc::ForeignData;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let media = png_media(br#"<picture xmlns="http://www.w3.org/2000/svg"/>"#.to_vec());
    let media = Arc::new(Media { content_type: Arc::from("image/svg+xml"), ..(*media).clone() });
    let mut page = PageBuilder::new();
    for id in 1..=500 {
        let foreign = ForeignData { picture: Some(Arc::clone(&media)), ..ForeignData::default() };
        page = page.shape(ShapeBuilder::new(id).kind(diacraft_doc::ShapeType::Foreign).cell("Width", "1").cell("Height", "1").foreign(foreign));
    }
    let doc = DocBuilder::new().page(1, page).build();
    let (_, failed) = for_writer(&doc).unwrap();
    let said: Vec<String> = vsdx_words(&failed).collect();
    assert_eq!(said.len(), 1, "{} notes", said.len());
    assert!(said[0].contains("Sheet.1 and 499 more shapes"), "{}", said[0]);
    let odg: Vec<String> = odg_words(&failed).collect();
    assert!(odg.len() == 1 && odg[0].contains("and 499 more shapes"), "{odg:?}");
}

/// An encoding that failed would still give a PNG, never no bytes.
#[test]
fn a_placeholder_that_cannot_be_encoded_is_still_a_png() {
    let made = placeholder_png(2, 2, &[0; 3]);
    assert_eq!(png(&made), (1, 1, vec![232, 232, 232, 255]), "{} bytes", made.len());
}

#[test]
fn the_placeholder_is_the_size_asked_and_has_a_cross_and_an_outline() {
    let (w, h, px) = png(&placeholder((7, 5)));
    assert_eq!((w, h), (7, 5));
    let at = |x: usize, y: usize| px[(y * 7 + x) * 4];
    assert_eq!((at(0, 2), at(3, 0), at(3, 2), at(1, 2)), (150, 150, 170, 232));
    assert_eq!(png(&placeholder((0, 0))).0, 1);
}

#[test]
fn a_picture_that_lost_a_shape_to_a_bug_in_drawing_it_is_a_part_of_the_picture() {
    let lost = |kind: SkipKind| [Skipped { kind, count: 1, first: "shape 1".to_owned() }];
    assert!(drawn_in_part(&lost(SkipKind::ShapeFailed)), "a shape is missing and the picture stands for the whole drawing");
    assert!(drawn_in_part(&lost(SkipKind::Recovered)));
    assert!(!drawn_in_part(&lost(SkipKind::Guide)), "a guide is never drawn");
}

/// A drawing is searched for pictures in one pass over its masters, and not by a search from the first master for each of them.
#[test]
fn the_search_of_a_drawing_for_pictures_passes_over_its_masters_a_few_times() {
    let mut doc = Document::empty();
    for id in 1..=1_000 {
        doc.add_master(diacraft_doc::Master { id, ..diacraft_doc::Master::default() }).expect("room for the master");
    }
    diacraft_doc::work::reset();
    assert!(for_writer(&doc).is_none(), "a drawing with no such picture is written as it is");
    let read = diacraft_doc::work::list_reads();
    assert!(read <= 10_000, "1,000 masters were looked through by reading {read} elements out of the lists");
}
