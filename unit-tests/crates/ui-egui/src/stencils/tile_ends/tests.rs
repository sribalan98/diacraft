use egui::{Color32, Shape, Stroke};

use super::*;

/// The boxes of the numbers measured and the others: how far back from the vertex a mark runs, from where to where,
/// and how wide it is, in units of `S`. And how far the line stops from the vertex, which is the back of the rearmost solid or hollow part.
const BOXES: &str = include_str!("tests.tsv");

#[test]
fn each_of_the_45_marks_has_the_box_the_specification_gives_it() {
    let rows = diacraft_testkit_base::tsv::rows(BOXES);
    assert_eq!(rows.len(), 45);
    for row in rows {
        let number = u8::try_from(row.i64("number")).expect("a mark number");
        let (from, to, spread, stop) = (row.f64("from"), row.f64("to"), row.f64("spread"), row.f64("stop"));
        let m = mark(number).unwrap_or_else(|| panic!("no mark for {number}"));
        let points: Vec<(f64, f64)> = m.pieces.iter().flat_map(|p| p.points().iter().copied()).collect();
        let (lo, hi) = (points.iter().map(|p| p.0).fold(f64::MAX, f64::min), points.iter().map(|p| p.0).fold(f64::MIN, f64::max));
        let across = 2.0 * points.iter().map(|p| p.1.abs()).fold(0.0, f64::max);
        let near = |a: f64, b: f64| (a - b).abs() < 0.03;
        assert!(near(lo, from) && near(hi, to), "{number}: runs from {lo} to {hi}, the box says {from} to {to}");
        assert!(near(across, spread), "{number}: {across} across, the box says {spread}");
        assert!(near(m.stop, stop), "{number}: the line stops at {}, the box says {stop}", m.stop);
    }
}

#[test]
fn solid_hollow_and_open_marks_are_told_apart_by_what_the_specification_says() {
    let kind = |n: u8| {
        mark(n)
            .unwrap()
            .pieces
            .iter()
            .map(|p| matches!(p, Piece::Solid(_)) as u8 * 4 + matches!(p, Piece::Hollow(_)) as u8 * 2 + matches!(p, Piece::Open(_)) as u8)
            .collect::<Vec<_>>()
    };
    assert_eq!(kind(4), [4], "solid");
    assert_eq!(kind(16), [2], "hollow");
    assert_eq!(kind(3), [1], "open");
    assert_eq!(kind(29), [1, 2], "a fork and a hollow disc");
    assert_eq!(kind(38), [4, 2], "a solid disc and a hollow diamond");
    assert!(mark(4).unwrap().solid_back() && !mark(16).unwrap().solid_back() && !mark(3).unwrap().solid_back());
}

#[test]
fn ends_are_read_from_a_list_and_nothing_in_it_is_trusted() {
    use serde_json::json;
    assert_eq!(Ends::read(&json!({"begin": 22, "end": 4, "pattern": 2})), Some(Ends { begin: 22, end: 4, pattern: 2 }));
    assert_eq!(Ends::read(&json!({"begin": 254, "end": 0, "pattern": 1})), Some(Ends { begin: 254, end: 0, pattern: 1 }));
    assert_eq!(Ends::read(&json!({"begin": 300, "end": -1, "pattern": 99})), Some(Ends::PLAIN), "numbers that are none are no mark and a solid line");
    assert_eq!(Ends::read(&json!({"begin": "x", "end": null})), Some(Ends::PLAIN));
    assert_eq!(Ends::read(&json!({})), Some(Ends::PLAIN));
    assert_eq!(Ends::read(&json!(7)), None);
    assert_eq!(Ends::read(&json!("ends")), None);
}

pub(super) fn line(points: &[P]) -> Vec<Vec<P>> {
    vec![points.to_vec()]
}

pub(super) fn near(a: P, b: P) -> bool {
    length(sub(a, b)) < 1.0e-9
}

#[test]
fn the_begin_mark_lies_along_the_first_segment_pointing_away_from_the_line() {
    let mut lines = line(&[(0.0, 0.0), (0.0, 1.0)]);
    let decor = decorate(&mut lines, Ends { begin: 16, end: 0, pattern: 1 });
    // A hollow triangle on a line that runs up: its tip on the begin, its back above it.
    let [mark] = &decor.strokes[..] else { panic!("one hollow mark: {decor:?}") };
    assert!(near(mark[0], (0.0, 0.0)), "{mark:?}");
    assert!(mark.iter().all(|p| p.1 >= -1.0e-9 && p.1 <= 2.0 * UNIT + 1.0e-9), "its body lies back along the line, which runs up: {mark:?}");
    // The line stops at the back of a hollow mark, exactly.
    let [shaft] = &lines[..] else { panic!("one line") };
    assert!(near(shaft[0], (0.0, 2.0 * UNIT)) && near(*shaft.last().unwrap(), (0.0, 1.0)), "{shaft:?}");
}

#[test]
fn two_long_marks_on_a_short_line_are_made_smaller_to_leave_a_shaft() {
    let mut lines = line(&[(0.0, 0.0), (1.0, 0.0)]);
    let decor = decorate(&mut lines, Ends { begin: 38, end: 34, pattern: 1 });
    let all: Vec<&Vec<P>> = decor.fills.iter().map(|f| &f.0).chain(decor.strokes.iter()).collect();
    assert!(all.iter().all(|m| m.iter().all(|p| (-0.01..=1.01).contains(&p.0))), "the marks stay on the line: {all:?}");
    let [shaft] = &lines[..] else { panic!("a shaft is left between the marks: {lines:?}") };
    assert!(path_length(shaft) >= 0.3, "at least a third of the line is left: {}", path_length(shaft));
}

#[test]
fn a_line_with_no_direction_or_no_room_has_no_marks_and_a_hostile_one_costs_little() {
    // Every point on one: no direction.
    let mut lines = line(&[(0.5, 0.5), (0.5, 0.5)]);
    assert_eq!(decorate(&mut lines, Ends { begin: 4, end: 4, pattern: 1 }), Decor::default());
    assert_eq!(lines, line(&[(0.5, 0.5), (0.5, 0.5)]));
    // A number that is no mark: the lines are not touched.
    let mut lines = line(&[(0.0, 0.0), (1.0, 0.0)]);
    assert_eq!(decorate(&mut lines, Ends { begin: 200, end: 99, pattern: 1 }), Decor::default());
    assert_eq!(lines, line(&[(0.0, 0.0), (1.0, 0.0)]));
    // A point that is not a number has no direction either: the path is left as it is.
    for points in [[(f64::NAN, 0.0), (1.0, 0.0)], [(0.0, 0.0), (f64::INFINITY, 0.0)], [(0.0, 0.0), (1.0, f64::NAN)]] {
        let mut lines = line(&points);
        assert_eq!(decorate(&mut lines, Ends { begin: 4, end: 4, pattern: 1 }), Decor::default(), "{points:?}");
        assert_eq!(lines.len(), 1, "{points:?}");
    }
    // Many paths: only the first MAX_LINES get marks.
    let mut lines: Vec<Vec<P>> = (0..1_000).map(|k| vec![(0.0, f64::from(k)), (1.0, f64::from(k))]).collect();
    let decor = decorate(&mut lines, Ends { begin: 4, end: 4, pattern: 1 });
    assert_eq!(decor.fills.len(), 2 * MAX_LINES, "a solid mark at each end of each of the first paths");
    assert_eq!(lines.len(), 1_000, "no path is lost");
}

/// Every shape a [`paint`] of a one-line figure ending in `number` made, with `fill` for the closed part of a hollow mark: the order they were added in.
fn painted(number: u8, fill: Color32) -> Vec<Shape> {
    let figure = crate::stencils::tile_figure(
        ((0.0, 0.0), (1.0, 0.2)),
        &[vec![(0.0, 0.1), (1.0, 0.1)]],
        Some(Ends { begin: 0, end: number, pattern: 1 }),
        false,
    )
    .expect("a figure");
    let at = |p: &P| egui::pos2(10.0 + (p.0 * 200.0) as f32, 100.0 - (p.1 * 200.0) as f32);
    let pen = Stroke::new(1.0, crate::theme::Tokens::light().stencil_ink);
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| paint(ui.painter(), &figure, &at, pen, fill));
    out.textures_delta.clear();
    out.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

/// How many shapes are a filled polygon of this colour.
fn fills_of(shapes: &[Shape], colour: Color32) -> usize {
    shapes.iter().filter(|s| matches!(s, Shape::Path(p) if p.fill == colour)).count()
}

#[test]
fn the_closed_part_of_a_hollow_mark_takes_the_tiles_fill_under_its_outline_and_nothing_else_does() {
    // A hollow mark's inside is painted with the tile's fill (`Tokens::stencil_fill`), which is transparent in both themes and so shows the panel; given a colour, it
    // shows. A square (21) is four corners, a fan of two triangles; the disc and the diamond of 34 are a fan of 14 and one of 2.
    let (green, clear) = (crate::theme::Tokens::light().accent, crate::theme::Tokens::light().stencil_fill);
    assert!(green.a() > 0 && clear.a() == 0 && green != crate::theme::Tokens::light().stencil_ink, "the tokens the test relies on");
    for (number, triangles) in [(21, 2), (20, 14), (16, 1), (22, 2), (34, 16), (40, 2)] {
        let shapes = painted(number, green);
        assert_eq!(fills_of(&shapes, green), triangles, "number {number}: the closed part is a fan of triangles");
        // Under the outline: the first fill comes before the first closed outline (a path with no fill, closed), and each mark's own fan before its own outline.
        let first_outline = shapes.iter().position(|s| matches!(s, Shape::Path(p) if p.fill == clear && p.closed)).expect("the outline");
        let first_fill = shapes.iter().position(|s| matches!(s, Shape::Path(p) if p.fill == green)).expect("a fill");
        assert!(first_fill < first_outline, "number {number}: the fill is painted before the outline");
    }
    // Solid marks are ink, open marks have no closed part: the fill colour is not used. Transparent: nothing is added.
    for number in [4, 13, 10, 11, 3, 1, 12, 24, 43] {
        assert_eq!(fills_of(&painted(number, green), green), 0, "number {number} has no hollow part");
    }
    for (number, fan) in [(21, 2), (34, 16), (4, 0), (3, 0)] {
        assert_eq!(painted(number, clear).len() + fan, painted(number, green).len(), "number {number}: a transparent fill adds nothing");
    }
}
