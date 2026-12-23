//! Kani harnesses of `draw::place::select`: a box inside a box.

/// `draw::select::box_inside` (a shape's box wholly inside the net of an area select) for **every** three boxes: a box is inside another exactly when each of its edges is
/// within that box's, an edge in common allowed; a box is inside itself exactly when none of its edges is no number; two boxes each inside the other are the same box; and a box inside
/// one inside a third is inside the third. Comparisons only, so twelve floats are within reach.
#[kani::proof]
fn a_box_inside_a_box_inside_a_third_is_inside_the_third() {
    use super::select::box_inside;
    use crate::snap::Rect;
    let any_rect = || Rect { x0: kani::any(), y0: kani::any(), x1: kani::any(), y1: kani::any() };
    let (a, b, c) = (any_rect(), any_rect(), any_rect());
    let ab = box_inside(&a, &b);
    assert!(ab == (a.x0 >= b.x0 && a.y0 >= b.y0 && a.x1 <= b.x1 && a.y1 <= b.y1));
    assert!(box_inside(&a, &a) == !(a.x0.is_nan() || a.y0.is_nan() || a.x1.is_nan() || a.y1.is_nan()));
    if ab && box_inside(&b, &a) {
        assert!(a.x0 == b.x0 && a.y0 == b.y0 && a.x1 == b.x1 && a.y1 == b.y1);
    }
    if ab && box_inside(&b, &c) {
        assert!(box_inside(&a, &c));
    }
    kani::cover!(ab & (a.x0 == b.x0) & (a.x1 < b.x1), "a box on another's left edge, inside it");
}
