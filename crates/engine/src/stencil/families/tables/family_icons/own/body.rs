//! DiaCraft's own drawings of Body Parts (M18: "none fits"), on the 24 by 24 grid of [`Pen`], y down, in the
//! Tabler stroke style (round ends and joins, one weight). Each is drawn new from the subject the spec names; nothing is traced.

use crate::stencil::family_icons::art::Pen;

/// A foot seen from the side: the back of the leg and the heel, the sole, the toes, the instep and the front of the leg.
pub(in crate::stencil::families::tables::family_icons) fn foot(p: &mut Pen) {
    p.m(6.0, 2.0)
        .l(6.0, 12.0)
        .c(6.0, 14.0, 4.0, 15.5, 4.0, 18.0)
        .c(4.0, 20.0, 5.5, 21.0, 7.5, 21.0)
        .l(20.0, 21.0)
        .c(21.5, 21.0, 22.5, 20.0, 22.0, 18.5)
        .c(21.5, 17.0, 19.5, 16.0, 16.5, 15.0)
        .c(14.0, 14.2, 12.0, 12.5, 12.0, 10.0)
        .l(12.0, 2.0);
}

/// The heart as an organ: its body with the groove between the two sides, and the great vessels above it.
pub(in crate::stencil::families::tables::family_icons) fn heart_organ(p: &mut Pen) {
    p.m(7.0, 9.0)
        .c(4.0, 11.0, 3.5, 16.0, 6.5, 19.5)
        .c(8.5, 21.8, 12.0, 22.5, 14.5, 20.5)
        .c(17.5, 18.0, 18.5, 13.0, 16.5, 10.0)
        .c(15.5, 8.6, 13.5, 8.4, 12.0, 9.0)
        .c(10.5, 8.2, 8.5, 8.2, 7.0, 9.0)
        .close();
    p.m(9.5, 8.6).l(9.5, 5.0).c(9.5, 3.0, 12.0, 2.0, 13.5, 3.5).l(15.0, 5.0);
    p.line(12.0, 8.8, 12.0, 6.5);
    p.line(7.0, 9.0, 5.5, 4.0);
    p.m(11.0, 12.0).c(12.0, 15.0, 11.5, 18.0, 10.0, 20.5);
}

/// A kidney's bean, mirrored about the middle for the right one when `right`.
fn kidney(p: &mut Pen, right: bool) {
    let x = |v: f64| if right { 24.0 - v } else { v };
    p.m(x(8.5), 4.5)
        .c(x(5.0), 3.5, x(2.5), 6.5, x(2.5), 10.5)
        .c(x(2.5), 14.5, x(5.5), 17.0, x(8.5), 16.0)
        .c(x(10.0), 15.5, x(10.0), 13.5, x(8.8), 12.5)
        .c(x(8.0), 11.8, x(8.0), 9.6, x(8.8), 8.8)
        .c(x(10.0), 7.8, x(10.0), 5.0, x(8.5), 4.5)
        .close();
}

/// A pair of kidneys, their hollows facing, and the two ureters that run down from them and meet.
pub(in crate::stencil::families::tables::family_icons) fn kidneys(p: &mut Pen) {
    kidney(p, false);
    kidney(p, true);
    p.m(9.3, 11.0).c(11.0, 13.0, 11.0, 17.0, 11.2, 21.0);
    p.m(14.7, 11.0).c(13.0, 13.0, 13.0, 17.0, 12.8, 21.0);
}

/// Eyelashes: a closed eye's lid, a long flat curve, with five lashes along it.
pub(in crate::stencil::families::tables::family_icons) fn lashes(p: &mut Pen) {
    p.m(1.0, 2.0).q(12.0, 6.0, 23.0, 2.0);
    for t in [0.15, 0.32, 0.5, 0.68, 0.85_f64] {
        // A point of the lid and the way out of it.
        let (x, y) = (1.0 + 22.0 * t, 2.0 + 8.0 * t * (1.0 - t));
        let lean = (t - 0.5) * 3.0;
        p.line(x, y, x + lean, y + 1.8);
    }
}

/// Lips: the outline with the bow of the upper lip, and the line between the two.
pub(in crate::stencil::families::tables::family_icons) fn lips(p: &mut Pen) {
    p.m(1.0, 12.0)
        .c(4.0, 8.0, 7.0, 6.5, 9.5, 6.5)
        .c(10.8, 6.5, 11.5, 7.3, 12.0, 7.8)
        .c(12.5, 7.3, 13.2, 6.5, 14.5, 6.5)
        .c(17.0, 6.5, 20.0, 8.0, 23.0, 12.0)
        .c(20.0, 15.5, 16.5, 17.5, 12.0, 17.5)
        .c(7.5, 17.5, 4.0, 15.5, 1.0, 12.0)
        .close();
    p.m(1.0, 12.0).c(5.0, 12.5, 8.0, 11.5, 12.0, 12.0).c(16.0, 11.5, 19.0, 12.5, 23.0, 12.0);
}

/// A flexed arm: the upper arm from the shoulder, the forearm raised to a fist, and the curve of the biceps.
pub(in crate::stencil::families::tables::family_icons) fn muscular_arm(p: &mut Pen) {
    p.m(2.0, 21.0).l(15.0, 21.0).c(19.0, 21.0, 21.0, 18.0, 20.0, 14.0).l(19.5, 8.5);
    p.rounded(13.0, 2.5, 21.0, 8.5, 2.5);
    p.m(14.0, 8.5).l(14.5, 12.0).c(13.0, 10.0, 9.0, 9.5, 7.0, 11.5).c(5.5, 13.0, 4.5, 14.0, 2.0, 14.0);
    p.m(8.0, 14.5).c(10.0, 13.0, 12.5, 13.5, 13.5, 15.5);
    p.line(16.0, 5.5, 18.5, 5.5);
}

/// A nose seen from the front: the two sides of the bridge, the wings of the nostrils and the tip between them.
pub(in crate::stencil::families::tables::family_icons) fn nose(p: &mut Pen) {
    p.m(10.0, 2.0).c(10.0, 7.0, 9.0, 10.0, 7.0, 13.5).c(5.0, 16.5, 4.0, 18.0, 5.5, 19.5).c(6.5, 20.5, 8.0, 20.0, 9.0, 19.5);
    p.m(14.0, 2.0).c(14.0, 7.0, 15.0, 10.0, 17.0, 13.5).c(19.0, 16.5, 20.0, 18.0, 18.5, 19.5).c(17.5, 20.5, 16.0, 20.0, 15.0, 19.5);
    p.m(9.5, 19.0).c(10.5, 21.0, 13.5, 21.0, 14.5, 19.0);
}

/// A hand held flat and cupped, palm up, as one that shelters what it holds: the palm and fingers, and the thumb raised.
pub(in crate::stencil::families::tables::family_icons) fn protecting_hand(p: &mut Pen) {
    p.m(1.0, 13.0)
        .l(6.0, 13.0)
        .c(10.0, 13.0, 16.0, 13.0, 19.0, 11.0)
        .c(21.0, 10.0, 22.5, 8.0, 22.0, 6.5)
        .c(21.5, 5.5, 20.5, 6.0, 19.5, 7.0)
        .c(17.5, 9.0, 14.0, 9.5, 11.0, 9.5);
    p.m(1.0, 9.0).l(4.0, 9.0).c(5.0, 9.0, 6.0, 8.0, 6.5, 6.0).c(7.0, 4.5, 8.5, 4.5, 9.0, 6.0).l(9.5, 9.5).l(11.0, 9.5);
}

/// A whole skeleton, standing: the skull, the shoulders, the spine with two ribs, the pelvis, the arms held out from the body and the legs.
pub(in crate::stencil::families::tables::family_icons) fn skeleton(p: &mut Pen) {
    p.circle(12.0, 2.8, 2.0);
    p.line(12.0, 4.8, 12.0, 13.5);
    p.line(8.5, 6.5, 15.5, 6.5);
    p.m(9.8, 9.0).q(12.0, 8.0, 14.2, 9.0);
    p.m(10.2, 11.5).q(12.0, 10.6, 13.8, 11.5);
    p.poly(&[(8.5, 6.5), (6.5, 11.0), (5.5, 15.5)]);
    p.poly(&[(15.5, 6.5), (17.5, 11.0), (18.5, 15.5)]);
    p.polygon(&[(9.5, 13.5), (14.5, 13.5), (12.0, 16.0)]);
    p.poly(&[(10.5, 15.0), (9.8, 19.0), (9.3, 23.0)]);
    p.poly(&[(13.5, 15.0), (14.2, 19.0), (14.7, 23.0)]);
}

/// The stomach: the gullet coming down into the bag, which bulges to the left and narrows to the gut leaving on the right.
pub(in crate::stencil::families::tables::family_icons) fn stomach(p: &mut Pen) {
    p.m(13.0, 2.0)
        .l(13.0, 6.0)
        .c(9.0, 5.0, 4.0, 7.0, 4.0, 12.0)
        .c(4.0, 17.5, 9.0, 20.5, 14.0, 19.5)
        .c(17.0, 19.0, 19.0, 17.0, 20.0, 15.0)
        .l(22.0, 15.0);
    p.m(16.0, 2.0)
        .l(16.0, 8.0)
        .c(16.0, 10.0, 13.0, 10.0, 11.0, 11.0)
        .c(9.0, 12.0, 9.5, 15.0, 12.0, 15.5)
        .c(14.0, 16.0, 16.0, 13.5, 17.0, 12.5)
        .l(22.0, 12.5);
}

/// A tongue hanging from a smiling mouth, with its groove down the middle.
pub(in crate::stencil::families::tables::family_icons) fn tongue(p: &mut Pen) {
    p.m(2.0, 6.0).c(7.0, 9.0, 17.0, 9.0, 22.0, 6.0);
    p.m(7.0, 8.2).l(7.0, 13.0).c(7.0, 18.0, 9.5, 21.0, 12.0, 21.0).c(14.5, 21.0, 17.0, 18.0, 17.0, 13.0).l(17.0, 8.2);
    p.line(12.0, 8.8, 12.0, 14.0);
}
