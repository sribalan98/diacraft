use super::super::tests::area;
use super::*;

#[test]
fn the_map_puts_the_page_in_the_middle_with_a_reach_round_it() {
    let m = Map::new((10.0, 8.0), 240.0, pos2(20.0, 30.0)).unwrap();
    assert!(m.thumb.width() <= 240.5 && m.thumb.height() <= MAX_H + 0.5, "{:?}", m.thumb);
    let low_left = m.thumb_point((0.0, 0.0));
    let high_right = m.thumb_point((10.0, 8.0));
    assert!(low_left.x > m.thumb.left() && high_right.x < m.thumb.right());
    assert!(low_left.y < m.thumb.bottom() && high_right.y > m.thumb.top());
    assert!(Map::new((10.0, 8.0), 4.0, pos2(0.0, 0.0)).is_none(), "no room");
    assert!(Map::new((0.0, 8.0), 200.0, pos2(0.0, 0.0)).is_none());
    assert!(Map::new((f64::NAN, 8.0), 200.0, pos2(0.0, 0.0)).is_none());
}

#[test]
fn the_view_rectangle_is_the_visible_part_of_the_page() {
    let m = Map::new((10.0, 8.0), 240.0, pos2(0.0, 0.0)).unwrap();
    let view = View::fit_page(area(), (10.0, 8.0));
    let r = m.view_rect(&view, area());
    let paper = Rect::from_two_pos(m.thumb_point((0.0, 8.0)), m.thumb_point((10.0, 0.0)));
    assert!(r.contains_rect(paper.shrink(0.5)), "Fit shows the whole page: {r:?} {paper:?}");
    let zoomed = View { zoom: view.zoom * 2.0, ..view };
    let z = m.view_rect(&zoomed, area());
    assert!((z.width() * 2.0 - r.width()).abs() < 0.01, "twice the zoom, half the rectangle");
    assert!((z.center() - r.center()).length() < 0.01, "about the same middle");
}
