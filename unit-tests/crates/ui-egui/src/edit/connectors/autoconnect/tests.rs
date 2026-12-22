use super::*;

#[test]
fn the_keyboard_goes_on_with_right_and_down_back_with_left_and_up_and_stays_at_the_ends() {
    assert_eq!(tile_after(0, 4, Key::ArrowRight), 1);
    assert_eq!(tile_after(1, 4, Key::ArrowDown), 2);
    assert_eq!(tile_after(3, 4, Key::ArrowRight), 3, "the last stays");
    assert_eq!(tile_after(0, 4, Key::ArrowLeft), 0, "the first stays");
    assert_eq!(tile_after(2, 4, Key::ArrowUp), 1);
    assert_eq!(tile_after(2, 4, Key::Enter), 2, "another key goes nowhere");
    // Nothing overflows or lands past the end, whatever the numbers.
    assert_eq!(tile_after(usize::MAX, usize::MAX, Key::ArrowRight), usize::MAX);
    assert_eq!(tile_after(0, 0, Key::ArrowRight), 0);
    for count in 0..6 {
        for i in 0..count {
            for key in [Key::ArrowRight, Key::ArrowLeft, Key::ArrowUp, Key::ArrowDown] {
                assert!(tile_after(i, count, key) < count);
            }
        }
    }
}

#[test]
fn a_flyout_stays_inside_the_drawing_area_whatever_the_arrow_and_the_count() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(400.0, 300.0));
    // Boxes at the corners and the middle of the area, and one outside it.
    for (x, y) in [(5.0, 5.0), (395.0, 5.0), (5.0, 295.0), (395.0, 295.0), (200.0, 150.0), (-500.0, 900.0)] {
        let b = Rect::from_center_size(pos2(x, y), vec2(60.0, 40.0));
        for arrow in arrows_of(b, ARROW_GAP) {
            for count in 0..=MAX_FLYOUT {
                let (rect, tiles) = flyout_layout(&arrow, count, area);
                assert_eq!(tiles.len(), count);
                if area.contains_rect(b) || count == 0 {
                    // A flyout beside a box that is in the area is in the area.
                    assert!(count == 0 || area.contains_rect(rect), "{rect:?} for {b:?} {:?}", arrow.side);
                }
                for tile in &tiles {
                    assert!(rect.contains_rect(*tile), "a tile is inside its card: {tile:?} {rect:?}");
                }
                // The tiles do not overlap one another.
                for (i, a) in tiles.iter().enumerate() {
                    assert!(tiles.iter().skip(i + 1).all(|b| !a.intersects(*b)));
                }
            }
        }
    }
}
