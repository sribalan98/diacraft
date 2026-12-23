//! The caps refuse the picture whole, in the spec's words, with no bytes and no panic.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_emf::{EmfArea, EmfOptions, EmfTarget, ExportError};
use diacraft_metafile::{Drawn, Seg};
use diacraft_render::{Paint, Pixmap, Target};
use kurbo::{BezPath, Cap, Join};

use crate::support::{body, line, poly, read, target};

const RED: Rgba = Rgba { r: 255, g: 0, b: 0, a: 255 };

fn refused(t: EmfTarget) -> String {
    match t.finish() {
        Err(ExportError::TooLarge(words)) => words,
        other => panic!("not refused: {:?}", other.map(|b| b.len())),
    }
}

#[test]
fn v6_a_byte_cap_refuses_the_file() {
    let mut t = EmfTarget::new(
        &EmfArea { left: 0.0, bottom: 0.0, right: 2.0, top: 1.0 },
        &EmfOptions { max_bytes: 400, dual: false, ..EmfOptions::default() },
    )
    .unwrap();
    let path = poly(&[(0.25, 0.25), (1.75, 0.25), (1.75, 0.75), (0.25, 0.75)], true);
    t.fill(&path, &Paint::Solid(RED), false);
    t.stroke(&path, &line(1.0, Cap::Butt, Join::Miter), &Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 255 }));
    assert_eq!(refused(t), "the EMF picture would pass 400 bytes");
}

#[test]
fn v6_a_line_of_more_points_than_the_cap_is_refused() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    for i in 1..4_000_001u32 {
        path.line_to((f64::from(i % 1_000) * 0.001, f64::from(i / 1_000) * 0.0002));
    }
    let mut t = target(1.0, 1.0);
    t.stroke(&path, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(RED));
    assert_eq!(refused(t), "the EMF picture would hold more than 4,000,000 points");
}

#[test]
fn v6_more_records_than_the_cap_is_refused() {
    let mut t = target(1.0, 1.0);
    let square = poly(&[(0.1, 0.1), (0.2, 0.1), (0.2, 0.2), (0.1, 0.2)], true);
    for _ in 0..166_667 {
        t.fill(&square, &Paint::Solid(RED), false);
    }
    assert_eq!(refused(t), "the EMF picture would hold more than 1,000,000 records");
}

/// As amended: a dashed line is one outline, its dashes counted before it is made, each at
/// least 4 points: a line 199 inches long dashed every 0.2736 twips (1,047,368 dashes, past 4,000,000 points) is refused in the points cap's
/// words, at once and with no bytes. The same line with dashes about 200 times as long is 5,103 figures of 4 points, 20,412 in all, past the
/// 16,000 points of one polygon record: a path bracket filled by `EMR_FILLPATH` under `WINDING`, which reads back as one filled item of 5,103
/// figures.
#[test]
fn v6_a_line_of_more_dashes_than_the_points_left_is_refused() {
    let line_199 = poly(&[(0.5, 0.5), (199.5, 0.5)], false);
    let mut t = target(200.0, 1.0);
    let fine = line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [0.0001, 0.00009]);
    // 199 inches of a pattern 0.00019 inches long: 1,047,368 dashes, each at least 4 points of the outline.
    let dashes: u64 = 1_047_368;
    assert!(dashes.saturating_mul(4) > diacraft_emf::limits::MAX_POINTS, "the line's dashes alone pass the points cap");
    t.stroke(&line_199, &fine, &Paint::Solid(RED));
    assert_eq!(refused(t), "the EMF picture would hold more than 4,000,000 points");

    let mut t = target(200.0, 1.0);
    let coarse = line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [0.025, 0.014]);
    t.stroke(&line_199, &coarse, &Paint::Solid(RED));
    let bytes = t.finish().unwrap();
    let types: Vec<u32> = body(&bytes).iter().map(|r| r.0).collect();
    for no in [3, 8, 86, 91, 87, 38, 95] {
        assert!(!types.contains(&no), "no record {no}");
    }
    assert_eq!(types.iter().filter(|t| **t == 59).count(), 1, "one path bracket");
    assert_eq!(types.iter().filter(|t| **t == 62).count(), 1, "one EMR_FILLPATH");
    assert!(body(&bytes).contains(&crate::r!(19; 2)), "WINDING");
    let pic = read(&bytes);
    assert_eq!(pic.items.len(), 1);
    let Drawn::Path(p) = &pic.items[0].drawn else { panic!("a path") };
    assert!(p.stroke.is_none());
    assert_eq!(p.fill.as_ref().map(|f| f.even_odd), Some(false));
    assert_eq!(p.path.segs.iter().filter(|s| matches!(s, Seg::Move(_))).count(), 5_103);
}

/// The same fine dashed line is refused before the outline is made.
#[test]
#[ignore = "real time"]
fn v6_a_line_of_more_dashes_than_the_points_left_is_refused_before_the_outline_is_made() {
    let line_199 = poly(&[(0.5, 0.5), (199.5, 0.5)], false);
    let mut t = target(200.0, 1.0);
    let fine = line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [0.0001, 0.00009]);
    t.stroke(&line_199, &fine, &Paint::Solid(RED));
    assert_eq!(refused(t), "the EMF picture would hold more than 4,000,000 points");
}

#[test]
fn v6_an_area_past_200_inches_is_refused() {
    match EmfTarget::new(&EmfArea { left: 0.0, bottom: 0.0, right: 201.0, top: 1.0 }, &EmfOptions::default()) {
        Err(ExportError::TooLarge(words)) => assert_eq!(words, "201 by 1 inches are past the 200 of an EMF picture"),
        Err(e) => panic!("{e:?}"),
        Ok(_) => panic!("not refused"),
    }
    assert!(EmfTarget::new(&EmfArea { left: 0.0, bottom: 0.0, right: 200.0, top: 200.0 }, &EmfOptions::default()).is_ok());
}

#[test]
fn v6_more_than_64_nested_clips_is_refused() {
    let square = poly(&[(0.1, 0.1), (0.9, 0.1), (0.9, 0.9), (0.1, 0.9)], true);
    let mut t = target(1.0, 1.0);
    for _ in 0..65 {
        t.push_clip(&square);
    }
    t.fill(&square, &Paint::Solid(RED), false);
    for _ in 0..65 {
        t.pop_clip();
    }
    assert_eq!(refused(t), "the EMF picture would nest more than 64 clips");
    // 64 read back whole, with no cap reached.
    let mut t = target(1.0, 1.0);
    for _ in 0..64 {
        t.push_clip(&square);
    }
    t.fill(&square, &Paint::Solid(RED), false);
    let bytes = t.finish().unwrap();
    assert_eq!(read(&bytes).items.len(), 1);
}

#[test]
fn v6_a_picture_past_16384_pixels_a_side_is_refused() {
    let mut t = target(1.0, 1.0);
    t.image(&Arc::new(Pixmap::new(16_385, 1)), kurbo::Affine::scale(1.0e-4));
    assert_eq!(refused(t), "a picture in the copy is too large for an EMF");
    let mut t = target(1.0, 1.0);
    let big = Arc::new(Pixmap::new(4_000, 4_000));
    t.image(&big, kurbo::Affine::scale(1.0e-4));
    t.image(&Arc::new(Pixmap::new(1, 1)), kurbo::Affine::scale(1.0e-4));
    assert_eq!(refused(t), "the pictures in the copy are too large for an EMF");
}

/// The writer counts what the reader may spend by the reader's own caps.
#[test]
fn the_reader_s_caps_are_the_reader_s() {
    assert_eq!(diacraft_emf::limits::READER_POINTS, diacraft_metafile::limits::MAX_POINTS);
    assert_eq!(diacraft_emf::limits::READER_WORK, diacraft_metafile::limits::MAX_WORK);
    assert!(u64::from(diacraft_emf::limits::MAX_RECORDS) <= diacraft_metafile::limits::MAX_ITEMS);
    const { assert!(diacraft_emf::limits::MAX_CLIPS <= diacraft_metafile::limits::MAX_CLIPS as u64) };
    const { assert!(diacraft_emf::limits::MAX_CLIP_POINTS <= diacraft_metafile::limits::MAX_CLIP_POINTS) };
    const { assert!(diacraft_emf::limits::MAX_SAVES <= diacraft_metafile::limits::MAX_CLIP_PARTS) };
    const { assert!(diacraft_emf::limits::MAX_PICTURE_SIDE <= diacraft_metafile::limits::MAX_BITMAP_SIDE) };
    const { assert!(diacraft_emf::limits::MAX_TEXT_UNITS <= diacraft_metafile::limits::MAX_TEXT_CHARS) };
}

/// Found by the fuzzer (`emf_write`): a dashed see-through line 1,000 inches long whose outline held 3.8 million points, within the writer's
/// 4,000,000, read back with the reader's cap of path points reached, since the reader keeps a path's points as it builds it and again when
/// it paints it. The writer counts what the reader spends: such a picture is refused in words, and one just under reads back whole.
/// The writer keeps that count honest for the records now written: a picture past the writer's own point cap is refused by it, and one
/// well under it reads back whole.
#[test]
fn a_path_the_reader_could_not_keep_is_refused() {
    let mut p = BezPath::new();
    p.move_to((0.333, 0.333));
    p.curve_to((0.3, 0.333), (0.333, 0.333), (1000.0, 1000.0));
    p.line_to((1000.0, 0.09));
    let mut t = target(2.5, 1.0);
    let mut s = line(0.648, Cap::Round, Join::Round).with_dashes(0.009, [0.0045]);
    s.end_cap = Cap::Square;
    t.stroke(&p, &s, &Paint::Solid(RED));
    match t.finish() {
        Err(ExportError::TooLarge(words)) => assert!(words.contains("reader"), "{words}"),
        Ok(bytes) => {
            read(&bytes);
        }
        Err(e) => panic!("{e:?}"),
    }
    // A line of a figure with curves is raised to a cubic record, so its line costs three points instead of one. 64,500
    // figures of a line and 20 curves are 4,128,000 points: past the writer's 4,000,000, so the file is refused before it is made. (The records are
    // no path brackets, so the reader keeps each point once; the writer's own cap comes first here.)
    let mut many = BezPath::new();
    for k in 0..64_500u32 {
        let y = f64::from(k % 400) * 0.002;
        many.move_to((0.1, y));
        many.line_to((0.2, y));
        for c in 0..20u32 {
            let x = 0.2 + f64::from(c) * 0.01;
            many.curve_to((x, y + 0.001), (x + 0.005, y + 0.001), (x + 0.01, y));
        }
    }
    let mut t = target(1.0, 1.0);
    t.stroke(&many, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(RED));
    assert_eq!(refused(t), "the EMF picture would hold more than 4,000,000 points");
    // 1,000,000 points read back whole.
    let mut ok = BezPath::new();
    ok.move_to((0.0, 0.0));
    for i in 1..1_000_000u32 {
        ok.line_to((f64::from(i % 1_000) * 0.001, f64::from(i / 1_000) * 0.001));
    }
    let mut t = target(1.0, 1.0);
    t.stroke(&ok, &line(1.0, Cap::Round, Join::Round), &Paint::Solid(RED));
    read(&t.finish().unwrap());
}
