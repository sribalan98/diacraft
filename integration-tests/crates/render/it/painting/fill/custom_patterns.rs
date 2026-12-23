//! Custom fill and line patterns: a cell of 254 whose formula
//! is `USE("<name>")` paints the master of that `NameU`, by the bits of its `PatternFlags`. Every test builds its master in code and asserts pixels in paper inches.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_render::{Parallel, Renderer, SkipKind};
use diacraft_testkit::build::{MasterBuilder, PageBuilder, ShapeBuilder};

use crate::support::*;

const BLUE: (u8, u8, u8) = (0, 0, 255);
const RED: (u8, u8, u8) = (255, 0, 0);

/// A master page of `w` by `h` drawing units at 1:1, or at `scale` paper inches to a drawing unit.
fn tile_page(w: f64, h: f64, scale: f64) -> MasterBuilder {
    MasterBuilder::new()
        .cell("PageWidth", &w.to_string())
        .cell("PageHeight", &h.to_string())
        .cell("PageScale", &scale.to_string())
        .cell("DrawingScale", "1")
}

/// The tile `Gx1`: a page of half an inch with a blue square 0.2 inch wide at its middle, no outline.
fn square_tile(page: f64, side: f64) -> MasterBuilder {
    let at = (page - side) / 2.0;
    tile_page(page, page, 1.0)
        .name("Gx1")
        .shape(rect(5, at, at, side, side).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"))
}

/// A document of `page` with `masters` (`ID` 1 up), each with its `PatternFlags`.
fn with_masters(page: PageBuilder, masters: Vec<(MasterBuilder, u32)>) -> Document {
    let mut doc = base();
    let mut flags = Vec::new();
    for (i, (master, f)) in masters.into_iter().enumerate() {
        doc = doc.master(u32::try_from(i + 1).unwrap(), master);
        flags.push(f);
    }
    let mut doc = doc.page(1, page).build();
    for (i, f) in flags.into_iter().enumerate() {
        if let Some(master) = doc.masters.get_mut(i) {
            Arc::make_mut(master).pattern_flags = Some(f);
        }
    }
    doc
}

/// A rectangle 1.8 by 2 inches with its lower-left corner at (1, 1), whose fill is `USE("<name>")` (value 254) over a red foreground, with no outline.
fn patterned(name: &str) -> ShapeBuilder {
    rect(1, 1.0, 1.0, 1.8, 2.0).formula("FillPattern", &format!("USE(\"{name}\")"), "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0")
}

/// A 4 by 4 inch page holding the patterned rectangle, and the tile `Gx1` of `flags`.
fn fill_doc(flags: u32) -> Document {
    with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(square_tile(0.5, 0.2), flags)])
}

#[test]
fn flags_4_repeat_the_tile_from_the_shapes_corner_clipped_to_the_fill() {
    // Flags 4 is a fill pattern repeated. The tiles start at the shape's own corner (1, 1), half an inch apart, each with its square at its middle.
    let pic = draw(&fill_doc(4));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (x, y) in [(1.25, 1.25), (1.75, 1.25), (1.25, 2.75), (2.25, 2.25), (2.7, 1.25)] {
        assert!(pic.is(x, y, BLUE, 12), "a square of a tile at ({x}, {y}): {:?}", pic.at(x, y));
    }
    // Between the squares the master draws nothing, and the shape's red foreground is not painted.
    for (x, y) in [(1.5, 1.5), (1.02, 1.02), (2.0, 2.0)] {
        assert!(pic.is_white(x, y), "nothing between the tiles' squares at ({x}, {y}): {:?}", pic.at(x, y));
    }
    // The last column's square runs from 2.65 to 2.85, and the shape ends at 2.8: what is outside the fill is cut.
    assert!(pic.is_white(2.84, 1.25), "the tile is clipped to the fill: {:?}", pic.at(2.84, 1.25));
}

#[test]
fn flags_4100_draw_one_copy_at_the_centre_of_the_fill() {
    // Flags 4100 (4 and &H1000) is one copy, centred: the tile's middle on the middle of the fill's box, (1.9, 2).
    let pic = draw(&fill_doc(4100));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is(1.9, 2.0, BLUE, 12), "{:?}", pic.at(1.9, 2.0));
    for (x, y) in [(1.25, 1.25), (1.9, 2.3), (2.25, 2.0)] {
        assert!(pic.is_white(x, y), "one copy only, at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

#[test]
fn flags_with_the_stretch_bit_stretch_one_copy_to_the_fill() {
    // &H2000 stretches the tile to the space: the square, 0.4 of the tile, is then 0.72 by 0.8 inch in the middle of the 1.8 by 2 inch box.
    let pic = draw(&fill_doc(4 | 0x2000));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (x, y) in [(1.9, 2.0), (1.6, 1.65), (2.2, 2.35)] {
        assert!(pic.is(x, y, BLUE, 12), "the stretched square at ({x}, {y}): {:?}", pic.at(x, y));
    }
    for (x, y) in [(1.5, 2.0), (1.9, 1.55), (1.25, 1.25)] {
        assert!(pic.is_white(x, y), "outside the stretched square at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

/// A page of 8 by 8 drawing units at 1:2 (4 by 4 paper inches) with the patterned rectangle at (2, 2), 4 by 4 units: (1, 1) to (3, 3) on paper.
fn half_scale_doc(flags: u32) -> Document {
    let page = PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "8").cell("PageScale", "1").cell("DrawingScale", "2");
    let shape = rect(1, 2.0, 2.0, 4.0, 4.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    with_masters(page.shape(shape), vec![(square_tile(0.5, 0.2), flags)])
}

#[test]
fn the_page_scale_bit_scales_the_tile_with_the_drawing_and_without_it_the_tile_keeps_its_size_on_paper() {
    // &H4000: without the bit the tile is half an inch on paper whatever the drawing's scale; with it the tile is half a drawing unit, a quarter inch on this 1:2 page.
    let unscaled = draw(&half_scale_doc(4));
    assert!(unscaled.is(1.25, 1.25, BLUE, 12), "{:?}", unscaled.at(1.25, 1.25));
    assert!(unscaled.is_white(1.375, 1.375), "{:?}", unscaled.at(1.375, 1.375));
    let scaled = draw(&half_scale_doc(4 | 0x4000));
    assert_eq!(scaled.r.count(SkipKind::CustomPattern), 0, "{:?}", scaled.r.skipped);
    assert!(scaled.is(1.125, 1.125, BLUE, 12), "{:?}", scaled.at(1.125, 1.125));
    assert!(scaled.is(1.375, 1.375, BLUE, 12), "{:?}", scaled.at(1.375, 1.375));
    assert!(scaled.is_white(1.25, 1.25), "{:?}", scaled.at(1.25, 1.25));
}

#[test]
fn the_fills_transparency_is_laid_over_the_tile() {
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1").cell("FillForegndTrans", "0.5")), vec![(square_tile(0.5, 0.2), 4100)]);
    let p = draw(&doc).at(1.9, 2.0);
    assert!(p[2] > 240 && (110..=145).contains(&p[0]) && (110..=145).contains(&p[1]), "half the blue over the white paper: {p:?}");
}

#[test]
fn a_use_with_no_such_master_paints_the_foreground_and_says_so_once() {
    // 254, no custom paint, a warning.
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![]);
    let pic = draw(&doc);
    assert!(pic.is(1.25, 1.25, RED, 12), "{:?}", pic.at(1.25, 1.25));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}

#[test]
fn a_master_that_is_no_fill_pattern_paints_the_foreground_and_says_so() {
    // The bits decide. 0 and 1 (a line pattern) are no fill pattern; 4 and 16388 are.
    for (flags, pattern) in [(0, false), (1, false), (2, false), (4, true), (16388, true), (20484, true)] {
        let pic = draw(&fill_doc(flags));
        assert_eq!(pic.r.count(SkipKind::CustomPattern), usize::from(!pattern), "flags {flags}: {:?}", pic.r.skipped);
        assert_eq!(pic.is(1.25, 1.25, RED, 12), !pattern, "flags {flags}: {:?}", pic.at(1.25, 1.25));
    }
}

#[test]
fn a_tile_too_small_for_the_count_of_copies_paints_the_foreground_and_says_so() {
    // A tile of a thousandth of an inch over a 1.8 by 2 inch fill would be 3,600,000 copies: past the cap, the fill is solid and the frame says why.
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(square_tile(0.001, 0.0004), 4)]);
    let pic = draw(&doc);
    assert!(pic.is(1.25, 1.25, RED, 12), "{:?}", pic.at(1.25, 1.25));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}

/// The tile `Gx1` with `sections` sections of 4 rows each in its square.
fn sectioned_tile(sections: u32) -> MasterBuilder {
    let mut shape = shape_at(5, 0.15, 0.15, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0");
    for ix in 0..sections {
        for (i, (x, y)) in [(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.0)].into_iter().enumerate() {
            let row = diacraft_doc::RowKey::Ix(u32::try_from(i).unwrap());
            shape = shape
                .row_type("Geometry", Some(ix), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" })
                .row_cell("Geometry", Some(ix), row.clone(), "X", &x.to_string())
                .row_cell("Geometry", Some(ix), row, "Y", &y.to_string());
        }
    }
    tile_page(0.5, 0.5, 1.0).name("Gx1").shape(shape)
}

#[test]
fn a_pattern_master_past_the_section_cap_is_not_built_and_paints_the_foreground() {
    let past = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(sectioned_tile(65), 4)]);
    let mut renderer = Renderer::new();
    let pic = draw_with(&mut renderer, &past);
    assert!(pic.is(1.25, 1.25, RED, 12), "{:?}", pic.at(1.25, 1.25));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
    // Nothing of it is built: the frame costs what a fill whose master is missing costs.
    let missing = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![]);
    let mut other = Renderer::new();
    draw_with(&mut other, &missing);
    assert_eq!(renderer.work_done(), other.work_done());
    // Within the cap it is drawn.
    let within = draw(&with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(sectioned_tile(8), 4)]));
    assert_eq!(within.r.count(SkipKind::CustomPattern), 0, "{:?}", within.r.skipped);
}

#[test]
fn a_use_inside_a_pattern_master_is_not_followed() {
    // The tile's own square names the tile as its fill: it paints its own foreground, blue, and the frame ends.
    let tile = tile_page(0.5, 0.5, 1.0)
        .name("Gx1")
        .shape(rect(5, 0.15, 0.15, 0.2, 0.2).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"));
    let pic = draw(&with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(tile, 4)]));
    assert!(pic.is(1.25, 1.25, BLUE, 12), "{:?}", pic.at(1.25, 1.25));
    assert!(pic.is_white(1.5, 1.5), "{:?}", pic.at(1.5, 1.5));
}

/// The tile `Gx1` on a page `side` inches wide, holding one filled square of `sections` sections of 4 rows each.
fn small_tile(side: f64, sections: u32) -> MasterBuilder {
    let at = side * 0.25;
    let mut shape = shape_at(5, at, at, at * 2.0, at * 2.0).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0");
    for ix in 0..sections {
        for (i, (x, y)) in [(0.0, 0.0), (at * 2.0, 0.0), (at * 2.0, at * 2.0), (0.0, 0.0)].into_iter().enumerate() {
            let row = diacraft_doc::RowKey::Ix(u32::try_from(i).unwrap());
            shape = shape
                .row_type("Geometry", Some(ix), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" })
                .row_cell("Geometry", Some(ix), row.clone(), "X", &x.to_string())
                .row_cell("Geometry", Some(ix), row, "Y", &y.to_string());
        }
    }
    tile_page(side, side, 1.0).name("Gx1").shape(shape)
}

#[test]
fn a_page_past_the_frames_count_of_tile_rows_is_drawn_the_same_on_one_thread_and_on_many() {
    // Each of six rectangles takes 900 to 961 copies of a tile of 48 sections of 4 rows, 240 counted with the sections: under the 250,000 a shape may draw, and six
    // are over the million a frame may. The last ones are painted plain, whichever threads the page is shared out over.
    let mut paper = page(8.0, 8.0);
    for i in 0..6u32 {
        let (x, y) = (0.2 + f64::from(i % 3) * 2.5, 0.2 + f64::from(i / 3) * 2.5);
        paper = paper.shape(
            rect(10 + i, x, y, 1.8, 1.8).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0"),
        );
    }
    let doc = with_masters(paper, vec![(small_tile(0.06, 48), 4)]);
    let mut one = untimed();
    let alone = draw_with(&mut one, &doc);
    let plain = alone.r.count(SkipKind::CustomPattern);
    assert!((1..6).contains(&plain), "some are drawn from the tile and the ones past the count are plain: {:?}", alone.r.skipped);
    let mut many = untimed();
    many.set_parallel(Parallel::eager(4));
    let shared = draw_with(&mut many, &doc);
    assert_eq!(shared.r.skipped, alone.r.skipped, "what is left out does not depend on the threads");
    assert!(shared.r.rgba_premul == alone.r.rgba_premul, "nor do the pixels");
}

// --- Line patterns ---

/// The line pattern `Zigzag`: a master page of `len` by 0.2 drawing units at 1:1, holding a zigzag up to the middle of the page and back down, outlined and not filled.
fn zigzag(len: f64) -> MasterBuilder {
    let shape = geometry_of(
        shape_at(5, 0.0, 0.0, len, 0.2),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", len / 2.0), ("Y", 0.2)]), ("LineTo", vec![("X", len), ("Y", 0.0)])],
    )
    .cell("FillPattern", "0")
    .cell("LinePattern", "1")
    .cell("LineWeight", "0");
    tile_page(len, 0.2, 1.0).name("Zigzag").shape(geom_flag(shape, "NoFill", "1"))
}

/// A black line of 0.02 inch from (`x0`, `y0`) to (`x1`, `y1`) drawing units, whose `LinePattern` is `USE("<name>")`.
fn patterned_line(name: &str, from: (f64, f64), to: (f64, f64)) -> ShapeBuilder {
    let (w, h) = (to.0 - from.0, to.1 - from.1);
    geometry_of(shape_at(1, from.0, from.1, w.abs(), h.abs()), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", w), ("Y", h)])])
        .cell("FillPattern", "0")
        .formula("LinePattern", &format!("USE(\"{name}\")"), "254")
        .cell("LineWeight", "0.02")
        .cell("LineColor", "#000000")
        .cell("LineCap", "1")
}

fn line_doc(shape: ShapeBuilder, len: f64, flags: u32) -> Document {
    with_masters(page(4.0, 4.0).shape(shape), vec![(zigzag(len), flags)])
}

#[test]
fn flags_17_lay_copies_of_the_master_along_the_line_end_to_end() {
    // 1 and 16, a line pattern tiled. Each copy is the master's length (half an inch) along the line, its page's middle on the line: the zigzag peaks 0.1 inch above the line
    // at 0.75, 1.25, ... and crosses it at 0.625.
    let pic = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.5, 17));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (x, y) in [(0.75, 2.095), (1.25, 2.095), (3.25, 2.095), (0.625, 2.0)] {
        assert!(pic.is_dark(x, y), "the zigzag at ({x}, {y}): {:?}", pic.at(x, y));
    }
    // A solid line would be dark here; the zigzag is above it.
    assert!(!pic.is_dark(0.75, 2.0), "{:?}", pic.at(0.75, 2.0));
}

#[test]
fn flags_65_scale_the_copies_with_the_page() {
    // Flags 65 (1 and 64, mode 0): tiled along the line, and scaled by the page. On a 1:2 page the half-unit master is a quarter inch on paper, a tenth of an inch high.
    let page = PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "8").cell("PageScale", "1").cell("DrawingScale", "2");
    let doc = with_masters(page.shape(patterned_line("Zigzag", (1.0, 4.0), (7.0, 4.0))), vec![(zigzag(0.5), 65)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is_dark(0.625, 2.045), "the first peak a quarter of the way along: {:?}", pic.at(0.625, 2.045));
    assert!(pic.is_dark(0.75, 1.955), "the first copy ends at 0.75 on the line's lower side: {:?}", pic.at(0.75, 1.955));
    assert!(!pic.is_dark(0.75, 2.095), "{:?}", pic.at(0.75, 2.095));
    // Without the bit the master keeps its size on paper, as in the test above.
    let doc = with_masters(
        PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "8").cell("PageScale", "1").cell("DrawingScale", "2").shape(patterned_line(
            "Zigzag",
            (1.0, 4.0),
            (7.0, 4.0),
        )),
        vec![(zigzag(0.5), 1)],
    );
    let pic = draw(&doc);
    assert!(pic.is_dark(0.75, 2.095), "{:?}", pic.at(0.75, 2.095));
}

#[test]
fn each_copy_is_turned_to_the_way_the_line_runs() {
    // A line running up the page: the zigzag's peaks are on its left, at x 1.9.
    let pic = draw(&line_doc(patterned_line("Zigzag", (2.0, 0.5), (2.0, 3.5)), 0.5, 17));
    assert!(pic.is_dark(1.905, 0.75), "{:?}", pic.at(1.905, 0.75));
    assert!(!pic.is_dark(2.095, 0.75), "{:?}", pic.at(2.095, 0.75));
    assert!(!pic.is_dark(2.0, 0.75), "{:?}", pic.at(2.0, 0.75));
}

#[test]
fn copies_follow_a_curved_line() {
    // A half circle of radius 1 about (2, 1): every copy is turned to the curve where it lies, so the zigzag stays within its own height of the circle.
    let shape = geometry_of(
        shape_at(1, 1.0, 1.0, 2.0, 1.0),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("ArcTo", vec![("X", 2.0), ("Y", 0.0), ("A", -1.0)])],
    )
    .cell("FillPattern", "0")
    .formula("LinePattern", "USE(\"Zigzag\")", "254")
    .cell("LineWeight", "0.02")
    .cell("LineColor", "#000000");
    let pic = draw(&line_doc(shape, 0.25, 17));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    let (mut inside, mut outside) = (0, 0);
    for py in 0..400 {
        for px in 0..400 {
            let (x, y) = ((f64::from(px) + 0.5) / PPI, (f64::from(py) + 0.5) / PPI);
            if !pic.is_dark(x, y) {
                continue;
            }
            let r = ((x - 2.0).powi(2) + (y - 1.0).powi(2)).sqrt();
            assert!((r - 1.0).abs() <= 0.13, "ink at ({x}, {y}) is {r} from the centre");
            if r < 0.95 {
                inside += 1;
            }
            if r > 1.05 {
                outside += 1;
            }
        }
    }
    assert!(inside > 20 && outside > 20, "the zigzag crosses the curve both ways: {inside} inside, {outside} outside");
}

#[test]
fn the_last_copy_is_cut_at_the_lines_end() {
    // Tiled copies of 0.4 inch along 3 inches: the eighth runs from 3.3 to 3.7 and is cut at 3.5.
    let pic = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.4, 17));
    assert!(!pic.is_dark(3.6, 2.0), "{:?}", pic.at(3.6, 2.0));
    assert!(!pic.is_dark(3.6, 2.05), "{:?}", pic.at(3.6, 2.05));
    assert!(pic.is_dark(3.45, 2.045), "the part before the end is drawn: {:?}", pic.at(3.45, 2.045));
}

#[test]
fn flags_33_stretch_the_copies_to_a_whole_count() {
    // Mode 32: 3 inches over 0.4 is 7.5, so 8 copies of 0.375 inch: the last peak is at 3.3125. Tiled copies have their last peak at 3.5, cut there.
    let stretched = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.4, 33));
    assert_eq!(stretched.r.count(SkipKind::CustomPattern), 0, "{:?}", stretched.r.skipped);
    assert!(stretched.is_dark(3.3125, 2.095), "{:?}", stretched.at(3.3125, 2.095));
    let tiled = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.4, 17));
    assert!(!tiled.is_dark(3.3125, 2.095), "{:?}", tiled.at(3.3125, 2.095));
}

#[test]
fn a_stretched_line_pattern_of_one_copy_still_draws_the_outline() {
    // A closed 1 inch square has a 4 inch perimeter: a 4 inch stretched tile makes one copy, which covers the whole outline and has no chord. It is cut at the corners and each
    // piece is laid along its own edge: the zigzag is 0.05 inch off the middle of each edge, outside the square on the bottom and the left, inside it on the others.
    let square = rect(1, 1.5, 1.5, 1.0, 1.0)
        .cell("FillPattern", "0")
        .formula("LinePattern", "USE(\"Zigzag\")", "254")
        .cell("LineWeight", "0.02")
        .cell("LineColor", "#000000");
    let pic = draw(&line_doc(square, 4.0, 33));
    for (x, y) in [(2.0, 1.45), (2.45, 2.0), (2.0, 2.45), (1.45, 2.0)] {
        assert!(pic.is_dark(x, y), "the outline is drawn at ({x}, {y}): {:?}", pic.at(x, y));
    }
    assert!(!pic.is_dark(2.0, 1.5), "as the pattern, not as a plain stroke: {:?}", pic.at(2.0, 1.5));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
}

#[test]
fn flags_49_annotated_and_no_master_draw_a_solid_line_and_say_so() {
    // What the annotate mode draws is not known; the line is solid and the frame says so. A `USE` that finds no master, and a master that is no line pattern, the same.
    for (flags, with_master) in [(49, true), (4, true), (0, true), (17, false)] {
        let shape = patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0));
        let doc = if with_master { line_doc(shape, 0.5, flags) } else { with_masters(page(4.0, 4.0).shape(shape), vec![]) };
        let pic = draw(&doc);
        assert!(pic.is_dark(0.75, 2.0), "flags {flags}: a solid line: {:?}", pic.at(0.75, 2.0));
        assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "flags {flags}: {:?}", pic.r.skipped);
    }
}

#[test]
fn a_line_pattern_of_too_many_copies_is_drawn_solid_and_says_so() {
    let pic = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.0001, 17));
    assert!(pic.is_dark(0.75, 2.0), "{:?}", pic.at(0.75, 2.0));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}

/// A page of the patterns, written as a PNG to the folder `PATTERN_DUMP` names, for a person to look at: a repeated, a centred and a stretched fill, a tiled line along a curve and a
/// stretched one along a straight line. Not a test of anything.
#[test]
#[ignore = "writes a picture of the patterns to PATTERN_DUMP, for a person to look at"]
fn a_look_at_the_patterns() {
    let dir = std::path::PathBuf::from(std::env::var_os("PATTERN_DUMP").expect("PATTERN_DUMP names the folder to write to"));
    let fill = |id: u32, x: f64, name: &str| {
        rect(id, x, 2.5, 1.0, 1.2).formula("FillPattern", &format!("USE(\"{name}\")"), "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "1")
    };
    let curve = geometry_of(
        shape_at(4, 0.5, 0.6, 2.0, 1.0),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("ArcTo", vec![("X", 2.0), ("Y", 0.0), ("A", -0.8)])],
    )
    .cell("FillPattern", "0")
    .formula("LinePattern", "USE(\"Zigzag\")", "254")
    .cell("LineWeight", "0.01")
    .cell("LineColor", "#1060C0");
    let straight = patterned_line("Stretch", (2.8, 1.0), (3.8, 1.0)).cell("LineColor", "#008000");
    let page = page(4.0, 4.0)
        .shape(fill(1, 0.2, "Rep"))
        .shape(fill(2, 1.5, "Mid"))
        .shape(fill(3, 2.8, "Big"))
        .shape(curve)
        .shape(straight.cell("LineWeight", "0.01"));
    let square = |name: &str| square_tile(0.25, 0.15).name(name);
    let doc = with_masters(
        page,
        vec![(square("Rep"), 4), (square("Mid"), 4100), (square("Big"), 8196), (zigzag(0.25).name("Zigzag"), 17), (zigzag(0.3).name("Stretch"), 33)],
    );
    let mut renderer = Renderer::new();
    let view = diacraft_render::View::fit_page(&doc, 1, 150.0).expect("the page has a size");
    let r = renderer.render(&doc, 1, &view);
    let png = diacraft_render::export::encode_png(r.width, r.height, &diacraft_render::export::unpremultiply(&r.rgba_premul), Some(150.0)).unwrap();
    std::fs::write(dir.join("patterns-page.png"), png).unwrap();
}

#[test]
fn a_tile_whose_one_row_holds_two_thousand_points_is_held_to_the_copies_its_points_allow() {
    // The rows of a tile are counted so that a shape draws no more than 250,000 pieces of outline. A `PolylineTo` is one row of up to 50,000 points: 1,000 copies
    // of a tile of one row of 2,000 points are 2,000,000 pieces.
    let points: String = (0..2_000).map(|i| format!(",{},{}", f64::from(i) / 2_000.0, if i % 2 == 0 { 0.2 } else { 0.8 })).collect();
    let row = diacraft_doc::RowKey::Ix;
    let shape = shape_at(5, 0.01, 0.01, 0.04, 0.04)
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#0000FF")
        .cell("LinePattern", "0")
        .row_type("Geometry", Some(0), row(0), "MoveTo")
        .row_cell("Geometry", Some(0), row(0), "X", "0")
        .row_cell("Geometry", Some(0), row(0), "Y", "0")
        .row_type("Geometry", Some(0), row(1), "PolylineTo")
        .row_cell("Geometry", Some(0), row(1), "X", "0")
        .row_cell("Geometry", Some(0), row(1), "Y", "0")
        .row_cell("Geometry", Some(0), row(1), "A", &format!("POLYLINE(0,0{points})"));
    let tile = tile_page(0.06, 0.06, 1.0).name("Gx1").shape(shape);
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(tile, 4)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}
