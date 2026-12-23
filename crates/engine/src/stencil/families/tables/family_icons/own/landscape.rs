//! DiaCraft's own drawings of Landscape (M18: "none fits"), on the 24 by 24 grid of [`Pen`], y down, in the Tabler
//! stroke style. Each is drawn new from the subject the spec names; nothing is traced.

use crate::stencil::family_icons::art::Pen;

/// A canyon: two stepped cliffs with their layers, the river between them, the ground and the sun above.
pub(in crate::stencil::families::tables::family_icons) fn canyon_scene(p: &mut Pen) {
    p.poly(&[(1.0, 20.0), (1.0, 8.0), (5.0, 8.0), (6.0, 11.0), (9.0, 11.0), (10.0, 20.0)]);
    p.poly(&[(23.0, 20.0), (23.0, 6.0), (19.0, 6.0), (18.0, 10.0), (15.0, 10.0), (14.0, 20.0)]);
    p.line(1.0, 14.0, 8.5, 14.0);
    p.line(15.5, 14.0, 23.0, 14.0);
    p.m(10.5, 17.0).c(11.5, 16.4, 12.5, 17.6, 13.5, 17.0);
    p.line(1.0, 20.0, 23.0, 20.0);
    p.circle(12.0, 5.0, 2.0);
}

/// A hill: one broad hill with a path up to a tree on its top, the ground, and the sun with its rays.
pub(in crate::stencil::families::tables::family_icons) fn hill_scene(p: &mut Pen) {
    p.m(1.0, 20.0).c(5.0, 9.0, 19.0, 9.0, 23.0, 20.0);
    p.line(1.0, 20.0, 23.0, 20.0);
    p.line(12.0, 11.7, 12.0, 8.5);
    p.circle(12.0, 6.0, 2.5);
    p.m(12.0, 12.0).c(11.0, 15.0, 13.5, 17.0, 12.0, 20.0);
    p.circle(19.5, 4.5, 2.0);
    p.line(19.5, 0.8, 19.5, 1.5);
    p.line(23.2, 4.5, 22.5, 4.5);
    p.line(22.1, 1.9, 21.6, 2.4);
}

/// A park with trees and a path: two trees, the ground, a path coming forward and a bench.
pub(in crate::stencil::families::tables::family_icons) fn park_scene(p: &mut Pen) {
    p.circle(6.0, 7.0, 4.0);
    p.line(6.0, 11.0, 6.0, 16.0);
    p.circle(17.0, 8.0, 3.0);
    p.line(17.0, 11.0, 17.0, 16.0);
    p.line(1.0, 16.0, 23.0, 16.0);
    p.m(9.0, 22.0).c(10.0, 19.0, 12.0, 17.5, 13.0, 16.0);
    p.m(15.0, 22.0).c(14.5, 19.0, 14.0, 17.5, 14.0, 16.0);
    p.line(18.5, 19.5, 23.0, 19.5);
    p.line(19.0, 19.5, 19.0, 21.5);
    p.line(22.5, 19.5, 22.5, 21.5);
}

/// A rainforest: a tall tree with a crowded crown and a hanging vine, a fern in front, and the ground.
pub(in crate::stencil::families::tables::family_icons) fn rainforest(p: &mut Pen) {
    p.circle(15.0, 7.0, 4.0);
    p.circle(19.5, 9.0, 3.5);
    p.circle(11.5, 9.5, 3.0);
    p.line(16.0, 11.0, 16.0, 21.0);
    p.m(12.0, 12.5).c(12.5, 14.0, 11.5, 15.0, 12.0, 17.0);
    p.m(4.0, 21.0).c(4.0, 16.0, 5.0, 12.0, 7.5, 9.0);
    for (x0, y0, x1, y1) in [(4.3, 18.0, 2.0, 16.5), (4.6, 15.5, 2.5, 13.5), (5.4, 13.0, 3.6, 11.0), (4.4, 17.0, 7.0, 16.0), (5.0, 14.0, 7.5, 13.0)] {
        p.line(x0, y0, x1, y1);
    }
    p.line(1.0, 21.0, 23.0, 21.0);
}

/// Rolling hills: three rows of hills one before the other, the sun, and a bird.
pub(in crate::stencil::families::tables::family_icons) fn rolling_hills(p: &mut Pen) {
    p.m(1.0, 12.0).c(5.0, 7.0, 9.0, 7.0, 13.0, 11.0).c(16.0, 8.5, 20.0, 8.0, 23.0, 10.0);
    p.m(1.0, 16.0).c(4.0, 13.0, 8.0, 13.0, 11.0, 15.5).c(14.0, 13.0, 19.0, 12.5, 23.0, 15.0);
    p.m(1.0, 20.0).c(5.0, 17.5, 10.0, 17.5, 14.0, 19.5).c(17.0, 18.0, 20.0, 18.0, 23.0, 19.5);
    p.circle(17.0, 4.5, 2.0);
    p.m(3.0, 5.0).q(4.5, 3.5, 6.0, 5.0).q(7.5, 3.5, 9.0, 5.0);
}

/// A waterfall: the water coming over the lip between two cliffs, falling in two streams into a pool, with spray at its sides.
pub(in crate::stencil::families::tables::family_icons) fn waterfall_scene(p: &mut Pen) {
    p.poly(&[(2.0, 2.0), (7.0, 2.0), (7.0, 14.0), (2.0, 16.0)]);
    p.poly(&[(22.0, 2.0), (17.0, 2.0), (17.0, 14.0), (22.0, 16.0)]);
    p.m(7.0, 2.0).c(9.5, 3.5, 14.5, 3.5, 17.0, 2.0);
    p.line(10.0, 5.5, 10.0, 15.5);
    p.line(14.0, 5.5, 14.0, 15.5);
    p.ellipse(12.0, 19.5, 7.0, 2.5);
    p.m(5.0, 18.0).c(4.0, 17.0, 3.0, 17.5, 2.5, 18.5);
    p.m(19.0, 18.0).c(20.0, 17.0, 21.0, 17.5, 21.5, 18.5);
}
