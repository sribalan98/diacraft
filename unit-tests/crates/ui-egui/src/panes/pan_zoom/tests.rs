use super::*;

pub(super) fn area() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))
}

#[test]
fn dragging_the_rectangle_pans_the_page_the_other_way_by_the_same_inches() {
    let m = Map::new((10.0, 8.0), 240.0, pos2(0.0, 0.0)).unwrap();
    let mut view = View { zoom: 1.0, center: (5.0, 4.0), ..View::default() };
    let before = m.view_rect(&view, area());
    let by = vec2(12.0, -7.0);
    let (dx, dy) = pan_for(&view, &m, by);
    view.pan_by(vec2(dx as f32, dy as f32));
    let after = m.view_rect(&view, area());
    let moved = after.center() - before.center();
    assert!((moved.x - by.x).abs() < 0.05 && (moved.y - by.y).abs() < 0.05, "{moved:?} for {by:?}");
}

#[test]
fn dragging_a_corner_sets_the_zoom_that_shows_the_rectangle() {
    let m = Map::new((10.0, 8.0), 240.0, pos2(0.0, 0.0)).unwrap();
    let view = View { zoom: 1.0, center: (5.0, 4.0), ..View::default() };
    let rect = m.view_rect(&view, area());
    // A corner of the rectangle itself asks for the zoom it already has.
    let asked = zoom_for(&m, area(), rect.right_bottom() - rect.center()).unwrap();
    assert!((asked - 1.0).abs() < 0.01, "{asked}");
    // A corner half as far out asks for twice the zoom.
    let near = zoom_for(&m, area(), (rect.right_bottom() - rect.center()) * 0.5).unwrap();
    assert!((near - 2.0).abs() < 0.02, "{near}");
    // Far out is held to the zoom range; the middle itself and a number that is none ask for nothing.
    assert_eq!(zoom_for(&m, area(), vec2(1.0e6, 1.0e6)), Some(MIN_ZOOM));
    assert_eq!(zoom_for(&m, area(), vec2(0.0, 0.0)), None);
    assert_eq!(zoom_for(&m, area(), vec2(f32::NAN, 1.0)), None);
}
