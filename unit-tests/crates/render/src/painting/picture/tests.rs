use super::*;

impl Pictures {
    /// How many pictures are kept.
    fn len(&self) -> usize {
        self.map.len()
    }
}

fn media(bytes: Vec<u8>) -> Arc<Media> {
    Arc::new(Media { part: Arc::from("/visio/media/image1"), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) })
}

/// Bytes of no picture format.
fn noise(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i * 7 + 3) as u8).collect()
}

/// The start of an EMF: " EMF" at offset 40.
fn emf(n: usize) -> Vec<u8> {
    let mut bytes = vec![0u8; n];
    bytes[40..44].copy_from_slice(b" EMF");
    bytes
}

/// A PNG of 8 by 8 pixels.
fn png() -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 8, 8);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[200u8; 8 * 8 * 4]).unwrap();
    out
}

#[test]
fn a_picture_that_does_not_decode_and_a_metafile_count_their_raw_bytes() {
    // Both were counted as 0, so 64 parts of 64 MiB (4 GiB) were kept under a limit of 512 MiB. The limit here is 1,000 bytes.
    for (what, make) in [("undecodable", noise as fn(usize) -> Vec<u8>), ("metafile", emf)] {
        let mut cache = Pictures::with_limits(64, 1_000);
        let parts: Vec<_> = (0..3).map(|_| media(make(400))).collect();
        cache.get(&parts[0], &mut DecodeRoom::unlimited());
        cache.get(&parts[1], &mut DecodeRoom::unlimited());
        assert_eq!((cache.len(), cache.held), (2, 800), "{what}: two parts of 400 bytes are 800 bytes held");
        cache.begin_frame();
        cache.get(&parts[2], &mut DecodeRoom::unlimited());
        // 1,200 would be past the limit: the one unused the longest is let go, and the other two are kept.
        assert_eq!((cache.len(), cache.held), (2, 800), "{what}");
        assert_eq!(Arc::strong_count(&parts[0]), 1, "{what}: the entry let go no longer holds its part");
        assert_eq!(Arc::strong_count(&parts[2]), 2, "{what}: the newest is held by the cache");
    }
}

#[test]
fn a_raster_counts_its_pixels_and_its_part() {
    let bytes = png();
    let raw = bytes.len() as u64;
    let mut cache = Pictures::with_limits(64, 1 << 20);
    let part = media(bytes);
    assert!(matches!(cache.get(&part, &mut DecodeRoom::unlimited()), Decoded::Raster(_)));
    assert_eq!(cache.held, raw + 8 * 8 * 4);
}

#[test]
fn an_entry_larger_than_the_whole_cache_is_not_kept_and_does_not_empty_it() {
    let mut cache = Pictures::with_limits(64, 1_000);
    let small = media(noise(300));
    let big = media(noise(5_000));
    cache.get(&small, &mut DecodeRoom::unlimited());
    assert!(matches!(cache.get(&big, &mut DecodeRoom::unlimited()), Decoded::Undecodable(_)), "it is still answered");
    assert_eq!((cache.len(), cache.held), (1, 300));
    assert_eq!(Arc::strong_count(&big), 1, "and not held");
}

#[test]
fn a_picture_asked_for_again_is_not_counted_twice() {
    let mut cache = Pictures::with_limits(64, 1_000);
    let part = media(noise(400));
    for _ in 0..5 {
        cache.get(&part, &mut DecodeRoom::unlimited());
    }
    assert_eq!((cache.len(), cache.held), (1, 400));
}

#[test]
fn the_count_of_pictures_is_limited_too() {
    let mut cache = Pictures::with_limits(2, 1 << 20);
    let parts: Vec<_> = (0..3).map(|i| media(noise(10 + i))).collect();
    for p in &parts {
        cache.begin_frame();
        cache.get(p, &mut DecodeRoom::unlimited());
    }
    assert_eq!((cache.len(), cache.held), (2, 23));
    assert_eq!(Arc::strong_count(&parts[0]), 1, "the first is the one unused the longest");
}

#[test]
fn a_picture_past_what_this_frame_uses_is_drawn_and_not_kept() {
    let mut cache = Pictures::with_limits(2, 1 << 20);
    let parts: Vec<_> = (0..3).map(|i| media(noise(10 + i))).collect();
    for p in &parts {
        assert!(matches!(cache.get(p, &mut DecodeRoom::unlimited()), Decoded::Undecodable(_)), "each is answered");
    }
    assert_eq!((cache.len(), cache.held), (2, 21), "the two the frame used first stay");
    assert_eq!(Arc::strong_count(&parts[2]), 1, "and the third is not held");
}

#[test]
fn a_picture_the_frame_uses_is_not_let_go_to_make_room_that_would_not_be_enough() {
    // The frame uses 600 of 1,000 bytes: 500 more do not fit whatever else is let go, so what an earlier frame left stays too.
    let mut cache = Pictures::with_limits(64, 1_000);
    let (old, used, big) = (media(noise(300)), media(noise(600)), media(noise(500)));
    cache.get(&old, &mut DecodeRoom::unlimited());
    cache.begin_frame();
    cache.get(&used, &mut DecodeRoom::unlimited());
    cache.get(&big, &mut DecodeRoom::unlimited());
    assert_eq!((cache.len(), cache.held), (2, 900));
    assert_eq!(Arc::strong_count(&big), 1);
}

#[test]
fn clearing_lets_go_of_every_part() {
    let mut cache = Pictures::default();
    let parts: Vec<_> = (0..5).map(|i| media(noise(100 + i))).collect();
    for p in &parts {
        cache.get(p, &mut DecodeRoom::unlimited());
    }
    assert!(parts.iter().all(|p| Arc::strong_count(p) == 2));
    cache.clear();
    assert!(parts.iter().all(|p| Arc::strong_count(p) == 1));
    assert_eq!((cache.len(), cache.held), (0, 0));
}

#[test]
fn the_size_of_an_image_is_read_from_its_header_without_decoding_it() {
    assert_eq!(header_size(&png()), Some((8, 8)));
    // A BMP of 3 by 2 pixels (BITMAPINFOHEADER), and one of the old 12-byte header.
    let mut bmp = b"BM".to_vec();
    bmp.extend_from_slice(&[0; 12]);
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&3i32.to_le_bytes());
    bmp.extend_from_slice(&(-2i32).to_le_bytes());
    assert_eq!(header_size(&bmp), Some((3, 2)), "a negative height is a top-down bitmap of the same size");
    let mut core = b"BM".to_vec();
    core.extend_from_slice(&[0; 12]);
    core.extend_from_slice(&12u32.to_le_bytes());
    core.extend_from_slice(&[5, 0, 7, 0]);
    assert_eq!(header_size(&core), Some((5, 7)));
    // A JPEG: the start, a segment that is skipped by its length, a table, then the frame header (height before width).
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x4A, 0x46, 0xFF, 0xC4, 0x00, 0x03, 0x00];
    jpeg.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 8, 0x01, 0x23, 0x00, 0x45, 3]);
    assert_eq!(header_size(&jpeg), Some((0x45, 0x123)));
    // Cut short, a segment that runs past the end, bytes of no format, and a PNG with no header chunk.
    assert_eq!(header_size(&jpeg[..16]), None);
    assert_eq!(header_size(&[0xFF, 0xD8, 0xFF, 0xE0, 0xFF, 0xFF, 0, 0]), None);
    assert_eq!(header_size(&noise(100)), None);
    assert_eq!(header_size(&png()[..20]), None);
}

/// An EMF of `n` `STRETCHDIBITS`, each of a 2 by 2, 24-bit bitmap of its own, into a frame of 80 by 40 pixels.
fn emf_with_bitmaps(n: usize) -> Vec<u8> {
    emf_with_bitmaps_of(n, 2)
}

/// As [`emf_with_bitmaps`], with bitmaps of `side` by `side` pixels.
fn emf_with_bitmaps_of(n: usize, side: u32) -> Vec<u8> {
    let u32s = |v: &[u32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let i32s = |v: &[i32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let record = |t: u32, fields: Vec<u8>| -> Vec<u8> {
        let mut out = u32s(&[t, 8 + fields.len() as u32]);
        out.extend(fields);
        out
    };
    let mut info = u32s(&[40]);
    info.extend(i32s(&[side as i32, side as i32]));
    info.extend([1, 0, 24, 0]);
    info.extend(u32s(&[0, 0, 0, 0, 0, 0]));
    let mut body: Vec<u8> = Vec::new();
    for i in 0..n {
        let bits = vec![(i % 250) as u8; ((side * 3).div_ceil(4) * 4 * side) as usize];
        let mut f = i32s(&[0, 0, 80, 40, 0, 0, 0, 0, side as i32, side as i32]);
        f.extend(u32s(&[80, info.len() as u32, 80 + info.len() as u32, bits.len() as u32, 0, 0x00CC_0020]));
        f.extend(i32s(&[80, 40]));
        f.extend(&info);
        f.extend(&bits);
        body.extend(record(81, f));
    }
    body.extend(record(14, u32s(&[0, 16, 20])));
    let mut fields = i32s(&[0, 0, 79, 39, 0, 0, 2000, 1000]);
    fields.extend(u32s(&[0x464D_4520, 0x10000, 108 + body.len() as u32, 2, 4, 0, 0, 0]));
    fields.extend(i32s(&[320, 160, 80, 40]));
    fields.extend(u32s(&[0, 0, 0, 80_000, 40_000]));
    let mut out = record(1, fields);
    out.extend(body);
    out
}

fn meta_of(decoded: &Decoded) -> &Arc<MetaPicture> {
    match decoded {
        Decoded::Meta(m) => m,
        _ => panic!("a metafile"),
    }
}

#[test]
fn a_metafile_whose_bitmaps_need_several_frames_is_kept_and_goes_on_from_where_the_last_frame_stopped() {
    let mut cache = Pictures::default();
    let part = media(emf_with_bitmaps(3));
    // Frames with no time to spare: each decodes one bitmap, the picture is kept from the first, and the third frame finishes it.
    let first = cache.get(&part, &mut DecodeRoom::spent());
    assert!(!meta_of(&first).is_complete());
    assert_eq!(cache.len(), 1, "kept at once, not decoded again from the start");
    drop(first);
    let second = cache.get(&part, &mut DecodeRoom::spent());
    assert!(!meta_of(&second).is_complete());
    drop(second);
    let third = cache.get(&part, &mut DecodeRoom::spent());
    assert!(meta_of(&third).is_complete(), "three bitmaps, three frames");
    let held = cache.held;
    drop(third);
    // And it stays: nothing is decoded again, and the bytes held do not change.
    let fourth = cache.get(&part, &mut DecodeRoom::spent());
    assert!(meta_of(&fourth).is_complete());
    assert_eq!((cache.len(), cache.held), (1, held));
    assert!(held > part.bytes.len() as u64, "the pixmaps are counted as they are decoded");
}

/// An EMF+ file of `n` image objects, each a PNG of one grey, `side` by `side` pixels (a few hundred bytes for `side * side * 4` bytes of
/// pixmap), each drawn into the frame.
fn emf_plus_with_pngs(n: u16, side: u32) -> Vec<u8> {
    let u32s = |v: &[u32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let i32s = |v: &[i32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let f32s = |v: &[f32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let record = |t: u32, fields: Vec<u8>| -> Vec<u8> {
        let mut out = u32s(&[t, 8 + fields.len() as u32]);
        out.extend(fields);
        out
    };
    let plus = |t: u16, flags: u16, data: Vec<u8>| -> Vec<u8> {
        let mut d = data;
        while !d.len().is_multiple_of(4) {
            d.push(0);
        }
        let mut out = [t.to_le_bytes(), flags.to_le_bytes()].concat();
        out.extend(u32s(&[12 + d.len() as u32, d.len() as u32]));
        out.extend(d);
        out
    };
    let comment = |records: Vec<Vec<u8>>| -> Vec<u8> {
        let body: Vec<u8> = records.concat();
        let mut f = u32s(&[4 + body.len() as u32, 0x2B46_4D45]);
        f.extend(body);
        record(70, f)
    };
    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, side, side);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&vec![90u8; (side * side) as usize]).unwrap();
    }
    let mut body: Vec<u8> = comment(vec![plus(0x4001, 1, u32s(&[0xDBC0_1002, 1, 96, 96]))]);
    for id in 1..=n {
        let mut image = u32s(&[0xDBC0_1002, 1]);
        image.extend(i32s(&[side as i32, side as i32, 0]));
        image.extend(u32s(&[0x0026_200A, 1]));
        image.extend(&png_bytes);
        let draw =
            [u32s(&[0xFFFF_FFFF, 2]), f32s(&[0.0, 0.0, side as f32, side as f32]), u32s(&[3]), f32s(&[0.0, 0.0, 80.0, 0.0, 0.0, 40.0])].concat();
        body.extend(comment(vec![plus(0x4008, 0x0500 | id, image), plus(0x401B, id, draw)]));
    }
    body.extend(comment(vec![plus(0x4002, 0, Vec::new())]));
    body.extend(record(14, u32s(&[0, 16, 20])));
    let mut fields = i32s(&[0, 0, 79, 39, 0, 0, 2000, 1000]);
    fields.extend(u32s(&[0x464D_4520, 0x10000, 108 + body.len() as u32, 2, 4, 0, 0, 0]));
    fields.extend(i32s(&[320, 160, 80, 40]));
    fields.extend(u32s(&[0, 0, 0, 80_000, 40_000]));
    let mut out = record(1, fields);
    out.extend(body);
    out
}

#[test]
fn the_cache_stays_under_its_limit_while_pictures_are_decoded_over_several_frames() {
    // Two pictures of four PNGs of 400 by 400 pixels each (a kilobyte of file, 640 KB of pixels), in a cache that holds one picture whole
    // and not two. A picture is weighed by the most it can come to when it is taken (the pixels its headers say), so the check at
    // insertion covers the decoding that follows, and no frame lifts the weight.
    let (a, b) = (media(emf_plus_with_pngs(4, 400)), media(emf_plus_with_pngs(4, 400)));
    let limit = 3_000_000;
    let mut cache = Pictures::with_limits(64, limit);
    // One picture whole is about 2.6 MB of pixmaps; with the parse and the file it is under the limit, and two together are over it.
    for (name, part) in [("first", &a), ("second", &b)] {
        let mut frames = 0;
        loop {
            frames += 1;
            cache.begin_frame();
            let got = cache.get(part, &mut DecodeRoom::spent());
            assert!(cache.held <= limit, "{name} picture, frame {frames}: {} held, past {limit}", cache.held);
            let done = meta_of(&got).is_complete();
            drop(got);
            if done || frames > 8 {
                break;
            }
        }
        assert!(frames <= 5, "{name}: four bitmaps are four frames and the frame that sees them all: {frames}");
        assert_eq!(cache.len(), 1, "{name}: the other was let go to make room, and this one is kept");
    }
    // The second is kept whole, and asking again changes nothing.
    let held = cache.held;
    assert!(meta_of(&cache.get(&b, &mut DecodeRoom::spent())).is_complete());
    assert_eq!((cache.len(), cache.held), (1, held));
    assert!(held > 2_000_000, "the pixmaps are in the weight: {held}");
}

#[test]
fn a_picture_too_big_for_the_cache_is_whole_the_one_time_it_is_drawn_and_not_decoded_again_and_again() {
    // A picture bigger than all the cache may hold cannot be kept, so there is no next frame to finish it in: what waits is marked as not
    // drawn, for that reason.
    let part = media(emf_with_bitmaps_of(3, 64));
    let mut cache = Pictures::with_limits(64, 100);
    let got = cache.get(&part, &mut DecodeRoom::spent());
    assert!(meta_of(&got).is_complete());
    assert_eq!(cache.len(), 0);
}

#[test]
fn a_frame_with_no_time_forces_one_decode_for_all_its_pictures_and_not_one_for_each() {
    // Twelve pictures asked for in one frame that has no time: the first gets the frame's forced decode, the other eleven none. Each
    // moves on in the frames after, when it has a turn, and is whole after the most frames or when it is decoded.
    let parts: Vec<_> = (0..12).map(|_| media(emf_with_bitmaps(3))).collect();
    let mut cache = Pictures::default();
    let mut room = DecodeRoom::spent();
    let decoded: Vec<usize> = parts
        .iter()
        .map(|p| {
            let got = cache.get(p, &mut room);
            meta_of(&got).decoded_count()
        })
        .collect();
    assert_eq!(decoded.iter().sum::<usize>(), 1, "one decode in the frame: {decoded:?}");
    assert_eq!(decoded.first(), Some(&1));
    assert!(!room.force, "and it is used");
    // After the most frames of calls every picture is whole, whether or not it had its turn.
    for _ in 0..crate::painting::picture::metafile::MAX_DECODING_FRAMES {
        let mut room = DecodeRoom::spent();
        for p in &parts {
            cache.get(p, &mut room);
        }
    }
    assert!(parts.iter().all(|p| meta_of(&cache.get(p, &mut DecodeRoom::spent())).is_complete()));
}

#[test]
fn the_count_of_images_decoded_moves_with_each_decode_and_not_with_a_picture_kept() {
    let mut cache = Pictures::default();
    assert_eq!(cache.decoded(), 0);
    // A raster is decoded once, and asking again leaves the count where it was.
    let raster = media(png());
    cache.get(&raster, &mut DecodeRoom::unlimited());
    assert_eq!(cache.decoded(), 1);
    cache.get(&raster, &mut DecodeRoom::unlimited());
    assert_eq!(cache.decoded(), 1, "kept, not decoded again");
    // Bytes that do not decode, and a metafile whose header cannot be read, are no image decoded.
    cache.get(&media(noise(50)), &mut DecodeRoom::unlimited());
    cache.get(&media(emf(400)), &mut DecodeRoom::unlimited());
    assert_eq!(cache.decoded(), 1);
    // A metafile of three bitmaps in frames with no time: the frame's one forced decode each, counted as it happens, and none once whole.
    let slow = media(emf_with_bitmaps(3));
    for want in [2, 3, 4, 4, 4] {
        cache.get(&slow, &mut DecodeRoom::spent());
        assert_eq!(cache.decoded(), want);
    }
    // Another with all the time there is: its three in the one frame.
    cache.get(&media(emf_with_bitmaps(3)), &mut DecodeRoom::unlimited());
    assert_eq!(cache.decoded(), 7);
}

#[test]
fn the_count_of_images_decoded_does_not_go_back_when_the_cache_is_cleared_and_counts_a_decode_that_is_done_again() {
    let mut cache = Pictures::default();
    let raster = media(png());
    cache.get(&raster, &mut DecodeRoom::unlimited());
    cache.clear();
    assert_eq!(cache.decoded(), 1, "work done stays done");
    cache.get(&raster, &mut DecodeRoom::unlimited());
    assert_eq!(cache.decoded(), 2, "a picture let go is decoded again, and that is counted");
}

#[test]
fn one_picture_more_than_the_cache_holds_does_not_have_every_picture_decoded_again() {
    // A page of nine pictures over a cache of eight, drawn again and again: the ones that fit are kept, and only what does not fit is decoded in each frame.
    let mut cache = Pictures::with_limits(8, 1 << 20);
    let parts: Vec<_> = (0..9).map(|_| media(png())).collect();
    let frame = |cache: &mut Pictures| {
        let before = cache.decoded;
        for part in &parts {
            assert!(matches!(cache.get(part, &mut DecodeRoom::unlimited()), Decoded::Raster(_)));
        }
        cache.decoded - before
    };
    assert_eq!(frame(&mut cache), 9, "the first frame decodes them all");
    let again = frame(&mut cache);
    assert!(again <= 3, "a later frame decodes {again} of 9");
}
