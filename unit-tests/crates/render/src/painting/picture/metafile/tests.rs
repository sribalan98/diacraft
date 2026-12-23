use super::*;
use crate::Recorder;
use crate::cells::read::{Cx, eval_ctx};
use crate::frames::limits::Limits;
use crate::lettering::text::Caches;
use diacraft_doc::Document;
use diacraft_fonts::FontDb;

/// A picture of `n` bitmap items, each its own 2 by 2 image.
pub(super) fn picture_of(n: usize, side: u32) -> mf::Picture {
    let items = (0..n)
        .map(|_| mf::Item {
            clip: 0,
            drawn: mf::Drawn::Bitmap(Box::new(mf::BitmapItem {
                image: mf::Image::Rgba { width: side, height: side, data: Arc::new(vec![255; side as usize * side as usize * 4]) },
                src: None,
                quad: [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]],
            })),
        })
        .collect();
    mf::Picture { kind: mf::Kind::Emf, width: 10.0, height: 10.0, items, clips: vec![mf::Clip::default()], report: mf::Report::default() }
}

#[test]
fn bitmaps_are_decoded_while_the_total_is_under_the_cap_and_marked_with_the_cap_after() {
    // Three images of 5,000 by 5,000 pixels (25 million each): the first two make 50 million, the third would make 75, past the 64
    // million a picture decodes.
    let meta = MetaPicture::new(picture_of(3, 5_000), &mut DecodeRoom::unlimited());
    let mut results: Vec<bool> = Vec::new();
    for item in &meta.pic.items {
        let mf::Drawn::Bitmap(b) = &item.drawn else { panic!("a bitmap") };
        results.push(matches!(meta.bitmaps.get(&key_of(&b.image)), Some(Ok(_))));
    }
    assert_eq!(results, [true, true, false]);
    let last = meta.pic.items.last().and_then(|i| if let mf::Drawn::Bitmap(b) = &i.drawn { meta.bitmaps.get(&key_of(&b.image)) } else { None });
    assert!(matches!(last, Some(Err(NotDrawn::Cap(_)))), "the cap is the reason");
    assert!(meta.is_complete());
}

#[test]
fn the_cost_of_a_picture_never_rises_as_its_bitmaps_are_decoded() {
    // The cache weighs a picture by the most it can come to; decoding replaces what waits by something no bigger.
    let mut meta = MetaPicture::new(picture_of(6, 40), &mut DecodeRoom::spent());
    let mut last = meta.cost();
    while !meta.is_complete() {
        meta.work(&mut DecodeRoom::spent());
        let now = meta.cost();
        assert!(now <= last, "{now} after {last}");
        last = now;
    }
}

#[test]
fn a_gradient_of_many_stops_keeps_its_first_and_its_last_when_it_is_thinned() {
    // The last stop's colour is the one painted from its place to the end of the gradient.
    for n in [41usize, 42, 60, 100, 4_096] {
        let last = n - 1;
        let stops: Vec<(f64, [u8; 4])> =
            (0..n).map(|i| (i as f64 / last as f64, if i == last { [255, 0, 0, 255] } else { [0, 0, 255, 255] })).collect();
        let kept = stops_of(&stops);
        assert!(kept.len() <= MAX_GRADIENT_STOPS * 4, "{n} stops: {} kept", kept.len());
        assert_eq!(kept.first().map(|s| s.offset), Some(0.0), "{n} stops");
        assert_eq!(kept.last().map(|s| (s.offset, s.color.r)), Some((1.0, 255)), "{n} stops");
    }
}

#[test]
fn a_text_of_a_clear_colour_looks_up_no_glyph() {
    // A character that no face of the bundled fonts draws, so looking up its glyph is a search of them.
    let mut item = mf::TextItem {
        text: "\u{4E00}".to_owned(),
        font: mf::Font { family: "Arial".into(), bold: false, italic: false, underline: false, strike_out: false, symbol: false },
        color: [0, 0, 0, 0],
        size: 12.0,
        cell: false,
        basis: [1.0, 0.0, 0.0, -1.0],
        placement: mf::Placement::Origins(vec![[10.0, 10.0]]),
        v_align: mf::VAlign::Baseline,
        background: None,
    };
    let fonts = FontDb::bundled();
    let doc = Document::new_blank();
    let limits = Limits::default();
    let mut eval = eval_ctx();
    let cx = Cx::new(&doc, &mut eval);
    let mut caches = Caches::default();
    let mut canvas = Recorder::new(100, 100, Affine::IDENTITY);
    let mut frame = Frame::new(&cx, &mut canvas, &fonts, &mut caches, limits);
    let mut drawing = Drawing { report: mf::Report::default(), glyphs: 0, out_of_range: 0, clip_elements: 0, stops: HashMap::new() };
    frame.meta_text(&item, Affine::IDENTITY, &mut drawing, &|| "picture".to_owned());
    assert_eq!(fonts.cover_searches(), 0, "a clear text looked for a glyph");
    item.color = [0, 0, 0, 255];
    frame.meta_text(&item, Affine::IDENTITY, &mut drawing, &|| "picture".to_owned());
    assert_eq!(fonts.cover_searches(), 1, "an opaque text is looked for");
}
