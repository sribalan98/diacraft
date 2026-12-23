use egui::{Color32, Rect};
use serde_json::json;

use super::*;

/// What a drag of a group draws is what its members paint: a BPMN gateway is its diamond and the box its name is typed in, and the markers it hides at its default Shape Data are not drawn
/// (nor their boxes).
#[test]
fn the_preview_of_a_group_draws_what_its_members_paint_and_nothing_of_the_markers_they_hide() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let dropped = session.execute("shape.drop", &json!({"master": "bpmn.gateway", "page": page, "x": 4.0, "y": 3.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let items = preview_items(&scene, &[id]);
    assert!(items.iter().any(|item| item.hidden), "the gateway has hidden markers");
    for item in items.iter().filter(|item| item.hidden) {
        assert!(preview_paths(item).is_empty(), "a marker nobody can see has no part in a preview");
    }
    let paths: Vec<Vec<P>> = items.iter().copied().flat_map(preview_paths).collect();
    assert_eq!(paths.len(), 2, "the diamond, and the box of the name: {paths:?}");
    let mut lengths: Vec<usize> = paths.iter().map(Vec::len).collect();
    lengths.sort_unstable();
    assert_eq!(lengths, [4, 5], "a box has four corners and the diamond's outline comes back to its first: {paths:?}");
}

/// 2,500 shapes stretched as one paint no more previews than a drag draws, 2,000 in all: the shapes share the one allowance.
#[test]
fn two_thousand_five_hundred_shapes_stretched_as_one_paint_two_thousand_previews_in_all() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let drops: Vec<serde_json::Value> = (0..2_500_usize)
        .map(|i| {
            let (x, y) = (0.4 + (i % 50) as f64 * 0.25, 0.4 + (i / 50) as f64 * 0.25);
            json!({"command": "shape.drop", "params": {"master": "rectangle", "page": page, "x": x, "y": y}})
        })
        .collect();
    for batch in drops.chunks(250) {
        session.execute("command.batch", &json!({"commands": batch, "label": "Shapes"})).unwrap();
    }
    let doc = session.document().unwrap();
    let ids: Vec<u32> = doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids.len(), 2_500, "every shape is in the set");
    let scene = Scene::build_all(doc, page, session.revision()).unwrap();
    let stretch = Stretch { lo: (0.0, 0.0), nlo: (0.0, 0.0), s: (1.0, 1.0) };
    let painted: usize = stretched_items(&scene, &ids, &stretch).iter().flat_map(|(item, _)| preview_paths(item)).count();
    assert_eq!(painted, 2_000, "the shapes of a stretch share the drag's allowance of previews");
}

/// The ends of the dashes among `shapes`.
fn ends_of(shapes: &[Shape]) -> Vec<[Pos2; 2]> {
    shapes.iter().filter_map(|shape| if let Shape::LineSegment { points, .. } = shape { Some(*points) } else { None }).collect()
}

/// What `clipped_dashes` draws of `points` in `area` is what `Shape::dashed_line` draws of them, without the dashes outside `area`: the same ends, in the same order.
fn assert_the_whole_lines_dashes(area: Rect, points: &[Pos2]) {
    let stroke = Stroke::new(1.0, Color32::WHITE);
    let shown = area.expand(stroke.width.max(1.0));
    let whole: Vec<[Pos2; 2]> =
        ends_of(&Shape::dashed_line(points, stroke, 5.0, 3.0)).into_iter().filter(|[a, b]| Rect::from_two_pos(*a, *b).intersects(shown)).collect();
    let drawn = ends_of(&clipped_dashes(area, points, stroke, 5.0, 3.0));
    assert!(!whole.is_empty(), "the line shows");
    assert_eq!(drawn.len(), whole.len(), "{drawn:?} against {whole:?}");
    for (d, w) in drawn.iter().zip(&whole) {
        assert!((d[0] - w[0]).length() < 1.0e-2 && (d[1] - w[1]).length() < 1.0e-2, "{d:?} against {w:?}");
    }
}

#[test]
fn a_line_that_starts_outside_the_area_keeps_the_step_of_its_dashes() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    assert_the_whole_lines_dashes(area, &[pos2(-1003.0, 50.0), pos2(500.0, 53.0)]);
}

#[test]
fn the_step_of_the_dashes_is_carried_over_corners_outside_the_area() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 400.0));
    assert_the_whole_lines_dashes(area, &[pos2(10.0, 200.0), pos2(10.0, -1005.0), pos2(301.0, -1005.0), pos2(301.0, 200.0)]);
}

#[test]
fn a_segment_that_misses_the_area_has_no_dashes() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    assert!(clipped_dashes(area, &[pos2(200.0, 0.0), pos2(300.0, 90.0)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0).is_empty());
}

#[test]
fn a_line_with_a_point_that_is_not_a_number_has_no_dashes() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let points = [pos2(10.0, 10.0), pos2(bad, 50.0)];
        assert!(clipped_dashes(area, &points, Stroke::new(1.0, Color32::WHITE), 5.0, 3.0).is_empty(), "{bad}");
    }
}

/// A line of 2^27 points and more, where a dash is less than the next place that an `f32` holds, costs no more than one across the area, and its dashes stand
/// in step with the far end of the line: 8 points apart from a whole number of periods. 960,000,000 points is 1,000,000 inches at 1,000 percent.
#[test]
fn a_line_longer_than_a_coordinate_holds_in_whole_points_costs_what_the_area_shows_and_keeps_its_step() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
    for far in [134_217_728.0_f32, 960_000_000.0] {
        let drawn = ends_of(&clipped_dashes(area, &[pos2(-far, 50.0), pos2(far, 50.0)], Stroke::new(1.0, Color32::WHITE), 5.0, 3.0));
        assert!((12..=15).contains(&drawn.len()), "{far}: {} dashes across 102 points", drawn.len());
        for [a, b] in drawn {
            let off = a.x.rem_euclid(8.0);
            assert!(off.min(8.0 - off) < 1.0e-3 && (b.x - a.x - 5.0).abs() < 1.0e-3, "{far}: a dash from {} to {}", a.x, b.x);
        }
    }
}
