use super::super::tests::picture_of;
use super::*;

impl MetaPicture {
    fn waiting(&self) -> usize {
        self.pending.len()
    }
}

#[test]
fn a_frame_with_no_time_left_decodes_one_bitmap_in_all_so_that_a_picture_goes_on() {
    // The forced decode is the frame's, not the picture's: the first call has it, the second in the same frame does not.
    let mut room = DecodeRoom::spent();
    let mut meta = MetaPicture::new(picture_of(3, 2), &mut room);
    assert_eq!((meta.decoded(), meta.waiting(), room.force), (1, 2, false), "one, whatever the time");
    meta.work(&mut room);
    assert_eq!((meta.decoded(), meta.waiting()), (1, 2), "and no more in the same frame");
    // The next frame has its own.
    meta.work(&mut DecodeRoom::spent());
    assert_eq!((meta.decoded(), meta.waiting()), (2, 1));
    meta.work(&mut DecodeRoom::spent());
    assert_eq!((meta.decoded(), meta.waiting()), (3, 0));
    assert!(meta.is_complete());
    meta.work(&mut DecodeRoom::spent());
    assert_eq!(meta.decoded(), 3, "work on a whole picture changes nothing");
}

#[test]
fn a_picture_whose_bitmaps_need_more_than_the_most_frames_has_the_rest_marked_not_drawn_with_the_reason() {
    let mut meta = MetaPicture::new(picture_of(30, 2), &mut DecodeRoom::spent());
    for _ in 1..MAX_DECODING_FRAMES {
        meta.work(&mut DecodeRoom::spent());
    }
    assert!(meta.is_complete(), "after {MAX_DECODING_FRAMES} frames it is whole");
    assert_eq!(meta.decoded(), MAX_DECODING_FRAMES as usize, "one a frame was decoded");
    let marked = meta.bitmaps.values().filter(|b| matches!(b, Err(NotDrawn::Cap(why)) if why.contains("frames"))).count();
    assert_eq!(marked, 30 - MAX_DECODING_FRAMES as usize, "and the others say why they are not drawn");
}

/// The start of a PNG: the signature and an `IHDR` that gives this size (a crafted header; nothing follows it).
fn png_header_of(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
    bytes.extend_from_slice(b"IHDR");
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 0, 0, 0, 0]);
    bytes
}

/// A picture of one bitmap item for each header in `sizes`, each its own bytes.
fn picture_of_headers(sizes: &[(u32, u32)]) -> mf::Picture {
    let mut pic = picture_of(0, 2);
    for (w, h) in sizes {
        pic.items.push(mf::Item {
            clip: 0,
            drawn: mf::Drawn::Bitmap(Box::new(mf::BitmapItem {
                image: mf::Image::Encoded(Arc::new(png_header_of(*w, *h))),
                src: None,
                quad: [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]],
            })),
        });
    }
    pic
}

#[test]
fn a_header_of_65535_by_65535_is_marked_not_drawn_before_it_waits_and_adds_nothing_to_the_weight() {
    // A room with no time, so that nothing is decoded to take the image out of the queue: only the header's size can keep it out.
    let meta = MetaPicture::new(picture_of_headers(&[(65_535, 65_535), (65_535, 65_535)]), &mut DecodeRoom::spent());
    assert_eq!(meta.waiting(), 0, "it never went into the queue");
    assert!(meta.is_complete());
    let only = meta.pic.items.iter().find_map(|i| if let mf::Drawn::Bitmap(b) = &i.drawn { meta.bitmaps.get(&key_of(&b.image)) } else { None });
    assert!(matches!(only, Some(Err(NotDrawn::Cap(why))) if why.contains("pixels")), "past the pixels a picture decodes, and it says so");
    assert!(meta.cost() < 100_000, "and it weighs nothing: {}", meta.cost());
}

#[test]
fn headers_so_big_that_their_sizes_would_overflow_the_weight_are_refused_and_the_weight_stays_a_number() {
    // 2^31 - 1 on both sides, in several images: four bytes a pixel of one is about 2^64, and the sum of two is past it.
    let huge = (0x7FFF_FFFF, 0x7FFF_FFFF);
    let meta = MetaPicture::new(picture_of_headers(&[huge, huge, huge, (0, 5), (5, 0)]), &mut DecodeRoom::spent());
    assert_eq!(meta.waiting(), 0);
    assert!(meta.cost() < 100_000, "{}", meta.cost());
    assert_eq!(meta.decoded(), 0);
}
