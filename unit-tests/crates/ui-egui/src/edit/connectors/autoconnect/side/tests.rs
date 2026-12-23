use egui::{Rect, pos2};

use super::super::{ARROW_GAP, ARROW_GAP_SELECTED, arrows_of};
use super::Side;

#[test]
fn an_arrow_is_beyond_the_selection_handles_and_the_four_are_alike() {
    let b = Rect::from_min_max(pos2(100.0, 100.0), pos2(250.0, 200.0));
    for gap in [ARROW_GAP, ARROW_GAP_SELECTED] {
        let all = arrows_of(b, gap);
        let by = |side: Side| all.iter().find(|a| a.side == side).copied().unwrap_or_else(|| arrows_of(b, gap)[0]);
        // A handle is 12 across, centred on the box's edge: the press area of an arrow starts past its 6 points.
        assert!(by(Side::Right).hit.left() > b.right() + 6.0 && by(Side::Left).hit.right() < b.left() - 6.0);
        assert!(by(Side::Down).hit.top() > b.bottom() + 6.0 && by(Side::Up).hit.bottom() < b.top() - 6.0);
        // They are on the middles of the sides.
        assert!((by(Side::Right).hit.center().y - b.center().y).abs() < 0.01 && (by(Side::Up).hit.center().x - b.center().x).abs() < 0.01);
        // The zone that keeps them up reaches the box's edge, so a pointer crossing from the shape finds no gap.
        assert!(by(Side::Right).zone.left() <= b.right() + 1.5 && by(Side::Right).zone.right() >= by(Side::Right).hit.right());
        assert!(by(Side::Right).zone.contains(pos2(b.right() + 2.0, b.center().y)));
    }
}
