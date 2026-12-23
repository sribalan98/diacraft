use super::super::{PageSettings, layout};
use super::*;

#[test]
fn a_turned_box_is_as_high_as_it_is_wide_at_a_quarter() {
    let mut b = Bounds::new();
    b.turned(Rect { x: 0.0, y: 0.0, width: 1000.0, height: 100.0 }, 90.0);
    let layout = layout(&PageSettings::default(), &b);
    assert_eq!(layout.origin, Pt { x: 0.0, y: -1100.0 });
    assert_eq!((layout.width, layout.height), (8.5, 22.0));
    let mut straight = Bounds::new();
    straight.turned(Rect { x: 0.0, y: 0.0, width: 1000.0, height: 100.0 }, 180.0);
    assert_eq!(layout.width.max(0.0), 8.5);
    assert_eq!(super::super::layout(&PageSettings::default(), &straight).width, 17.0);
}
