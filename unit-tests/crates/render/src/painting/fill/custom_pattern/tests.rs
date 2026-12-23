//! The bits of `PatternFlags` and the copies a tile makes, as numbers.

use kurbo::{Point, Rect};

use super::*;

#[test]
fn a_fills_flags_are_read_by_their_bits() {
    // 4 repeated, 4100 centred, 20484 centred and scaled, 16388 repeated and scaled, 8196 stretched; 0, 1, 2 and 65 are no fill pattern.
    assert_eq!(fill_mode(4), Some((Tiling::Repeat, false)));
    assert_eq!(fill_mode(4100), Some((Tiling::Centre, false)));
    assert_eq!(fill_mode(20484), Some((Tiling::Centre, true)));
    assert_eq!(fill_mode(16388), Some((Tiling::Repeat, true)));
    assert_eq!(fill_mode(8196), Some((Tiling::Stretch, false)));
    assert_eq!(fill_mode(4 | 0x1000 | 0x2000), Some((Tiling::Centre, false)), "both bits: centred");
    for flags in [0, 1, 2, 65, 1026, 0x1000] {
        assert_eq!(fill_mode(flags), None, "{flags}");
    }
}

#[test]
fn a_lines_flags_are_read_by_their_bits() {
    // 1 (mode 0), 17 tiled, 33 stretched, 49 annotated, 65 tiled and scaled, 81, 113; 0, 2 and 4 are no line pattern.
    assert_eq!(line_mode(1), Some((Along::Tiled, false)));
    assert_eq!(line_mode(17), Some((Along::Tiled, false)));
    assert_eq!(line_mode(33), Some((Along::Stretched, false)));
    assert_eq!(line_mode(49), Some((Along::Annotated, false)));
    assert_eq!(line_mode(65), Some((Along::Tiled, true)));
    assert_eq!(line_mode(81), Some((Along::Tiled, true)));
    assert_eq!(line_mode(113), Some((Along::Annotated, true)));
    for flags in [0, 2, 4, 4100] {
        assert_eq!(line_mode(flags), None, "{flags}");
    }
}

pub(super) fn tile(width: f64, height: f64) -> Tile {
    Tile { width, height, own_scale: 1.0, parts: Vec::new(), reach: Rect::new(0.0, 0.0, width, height), rows: 4 }
}

#[test]
fn repeated_copies_start_at_the_shapes_origin_and_cover_only_what_the_view_shows() {
    let t = tile(0.5, 0.5);
    let copies = t.fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, 2.0, 1.0), None).unwrap();
    // Columns -1 to 4 and rows -1 to 2 reach the box: the neighbours' drawings may reach in, and each copy's place is a multiple of the tile.
    assert!(copies.iter().all(|a| {
        let o = *a * Point::ZERO;
        ((o.x / 0.5).round() - o.x / 0.5).abs() < 1e-9 && ((o.y / 0.5).round() - o.y / 0.5).abs() < 1e-9
    }));
    assert!(copies.iter().any(|a| *a * Point::ZERO == Point::ZERO));
    let seen = t.fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, 200.0, 100.0), Some(Rect::new(0.0, 0.0, 1.0, 1.0))).unwrap();
    assert!(seen.len() <= 16, "only the copies the view shows: {}", seen.len());
    assert_eq!(t.fill_copies((Tiling::Repeat, false), 1.0, Rect::new(0.0, 0.0, 200.0, 100.0), None), Err(Why::TooMany));
}

#[test]
fn a_tiled_line_is_cut_at_its_end_and_a_stretched_one_is_a_whole_count() {
    let t = tile(0.4, 0.2);
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((3.0, 0.0));
    let tiled = t.line_copies((Along::Tiled, false), 1.0, &path, 0.001).unwrap();
    assert_eq!(tiled.len(), 8);
    assert!(tiled[..7].iter().all(|(_, clip)| clip.is_none()));
    let (_, last) = tiled[7];
    assert!((last.unwrap().x1 - 0.2).abs() < 1e-9, "the eighth copy keeps 0.2 inch of its 0.4: {last:?}");
    let stretched = t.line_copies((Along::Stretched, false), 1.0, &path, 0.001).unwrap();
    assert_eq!(stretched.len(), 8, "7.5 rounded");
    let (place, clip) = stretched[7];
    assert!(clip.is_none());
    assert!(((place * Point::new(0.4, 0.1)).x - 3.0).abs() < 1e-9, "the last copy ends on the line's end");
    assert_eq!(t.line_copies((Along::Annotated, false), 1.0, &path, 0.001), Err(Why::Annotated));
}

/// A document with a fill pattern master `Gx1` of `flags`: a page of 0.5 by 0.25 inch at 1:1 holding a blue square, or with no master when `flags` is `None`.
fn tile_doc(flags: Option<u32>) -> diacraft_doc::Document {
    use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
    let mut square = ShapeBuilder::new(5)
        .cell("PinX", "0.25")
        .cell("PinY", "0.125")
        .cell("Width", "0.2")
        .cell("Height", "0.2")
        .cell("LocPinX", "0.1")
        .cell("LocPinY", "0.1")
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#0000FF")
        .cell("LinePattern", "0");
    for (i, (x, y)) in [(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.2), (0.0, 0.0)].into_iter().enumerate() {
        let row = diacraft_doc::RowKey::Ix(u32::try_from(i).unwrap());
        square = square
            .row_type("Geometry", Some(0), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" })
            .row_cell("Geometry", Some(0), row.clone(), "X", &x.to_string())
            .row_cell("Geometry", Some(0), row, "Y", &y.to_string());
    }
    let master = MasterBuilder::new().name("Gx1").cell("PageWidth", "0.5").cell("PageHeight", "0.25").shape(square);
    let mut doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new()).build();
    match (flags, doc.masters.get_mut(0)) {
        (Some(f), Some(m)) => std::sync::Arc::make_mut(m).pattern_flags = Some(f),
        _ => doc.masters = diacraft_doc::SharedVec::default(),
    }
    doc
}

#[test]
fn a_fill_patterns_tile_is_a_picture_of_its_page_with_its_mode() {
    // The tile as a PNG, its long side at most the pixels asked for, its size on paper and its mode.
    let picture = fill_tile_picture(&tile_doc(Some(4100)), "Gx1", 100).expect("a fill pattern's tile");
    assert_eq!(&picture.png[..4], b"\x89PNG");
    assert_eq!(picture.repeat, TileRepeat::Centre);
    assert!((picture.width - 0.5).abs() < 1e-9 && (picture.height - 0.25).abs() < 1e-9);
    assert_eq!(fill_tile_picture(&tile_doc(Some(4)), "Gx1", 100).map(|p| p.repeat), Some(TileRepeat::Repeat));
    // A master that is no fill pattern, and a name no master has, have none.
    assert!(fill_tile_picture(&tile_doc(Some(1)), "Gx1", 100).is_none());
    assert!(fill_tile_picture(&tile_doc(Some(4)), "Other", 100).is_none());
    assert!(fill_tile_picture(&tile_doc(None), "Gx1", 100).is_none());
}
