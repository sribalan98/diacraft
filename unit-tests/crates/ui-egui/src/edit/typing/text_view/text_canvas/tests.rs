use super::*;

use egui::{Rect, Shape, pos2};

use crate::window::theme::Tokens;

#[test]
fn editor_outline_spends_its_dots_on_visible_edges() {
    let block = Rect::from_min_max(pos2(-22.0, 3.0), pos2(19.0, 16.0));
    let clip = Rect::from_min_max(pos2(2.0, 2.0), pos2(11.0, 17.0));
    let centers = |clip, limit| {
        outline_dots(block, clip, Tokens::light().edit_line, limit)
            .into_iter()
            .map(|s| match s {
                Shape::Circle(c) => c.center,
                _ => panic!("expected an outline dot"),
            })
            .collect::<Vec<_>>()
    };
    // The bottom edge runs right to left. The uncut perimeter sets the phase across its corners.
    assert_eq!(centers(clip, 20), [pos2(2.0, 3.0), pos2(6.0, 3.0), pos2(10.0, 3.0), pos2(9.0, 16.0), pos2(5.0, 16.0), pos2(1.0, 16.0)]);
    assert_eq!(centers(clip, 2), [pos2(2.0, 3.0), pos2(6.0, 3.0)]);
    assert!(centers(clip.shrink(3.0), 8).is_empty());
}
