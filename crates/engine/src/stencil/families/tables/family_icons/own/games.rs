//! DiaCraft's own drawings of Puzzles and Games (M18: "none fits"), on the 24 by 24 grid of [`Pen`], y down,
//! in the Tabler stroke style. Each is drawn new from the subject the spec names; nothing is traced.

use crate::stencil::family_icons::art::Pen;

/// A pip of a die or a domino: a small ring, which the stroke fills.
fn pip(p: &mut Pen, x: f64, y: f64) {
    p.circle(x, y, 0.9);
}

/// A domino tile, standing: its two halves, three pips above and five below.
pub(in crate::stencil::families::tables::family_icons) fn domino_tile(p: &mut Pen) {
    p.rounded(6.0, 1.0, 18.0, 23.0, 2.0);
    p.line(7.5, 12.0, 16.5, 12.0);
    for (x, y) in [(9.0, 4.0), (12.0, 6.5), (15.0, 9.0), (9.0, 15.0), (15.0, 15.0), (12.0, 17.5), (9.0, 20.0), (15.0, 20.0)] {
        pip(p, x, y);
    }
}

/// A mahjong tile: its face with a round design of two rings, and the depth of the tile on its right and below.
pub(in crate::stencil::families::tables::family_icons) fn mahjong(p: &mut Pen) {
    p.rounded(4.0, 2.0, 18.0, 20.0, 2.0);
    p.m(18.0, 4.0).l(20.0, 6.0).l(20.0, 21.0).c(20.0, 21.5, 19.5, 22.0, 19.0, 22.0).l(6.0, 22.0).l(4.0, 20.0);
    p.circle(11.0, 11.0, 4.5);
    p.circle(11.0, 11.0, 2.0);
}

/// A maze: a square of walls with a way in at the top and a way out at the bottom, and the walls between them.
pub(in crate::stencil::families::tables::family_icons) fn maze(p: &mut Pen) {
    p.poly(&[(10.0, 2.0), (2.0, 2.0), (2.0, 22.0), (10.0, 22.0)]);
    p.poly(&[(14.0, 2.0), (22.0, 2.0), (22.0, 22.0), (14.0, 22.0)]);
    p.poly(&[(6.0, 2.0), (6.0, 10.0), (10.0, 10.0)]);
    p.line(18.0, 6.0, 10.0, 6.0);
    p.poly(&[(14.0, 6.0), (14.0, 14.0), (6.0, 14.0)]);
    p.poly(&[(6.0, 18.0), (18.0, 18.0), (18.0, 10.0)]);
    p.line(10.0, 18.0, 10.0, 22.0);
    p.line(22.0, 14.0, 18.0, 14.0);
}

/// A slot machine's cabinet, sign, window of three reels, lever and tray, which both slot machines share.
fn slot_cabinet(p: &mut Pen) {
    p.rounded(3.0, 4.0, 19.0, 22.0, 2.0);
    p.rounded(6.0, 1.5, 16.0, 4.0, 1.0);
    p.rounded(5.0, 7.0, 17.0, 13.0, 1.0);
    p.line(9.0, 7.0, 9.0, 13.0);
    p.line(13.0, 7.0, 13.0, 13.0);
    p.poly(&[(19.0, 14.0), (21.0, 14.0), (21.0, 6.0)]);
    p.circle(21.0, 4.5, 1.5);
    p.line(6.0, 18.0, 16.0, 18.0);
}

/// A slot machine showing a win: the cabinet with the same mark, a bar, on all three reels.
pub(in crate::stencil::families::tables::family_icons) fn slot_machine(p: &mut Pen) {
    slot_cabinet(p);
    for x in [6.0, 10.0, 14.0] {
        p.line(x, 10.0, x + 2.0, 10.0);
    }
}

/// A slot machine showing a loss: the cabinet with three marks that differ, a bar, a ring and a peak, and nothing in its tray.
pub(in crate::stencil::families::tables::family_icons) fn slot_machine_lose(p: &mut Pen) {
    slot_cabinet(p);
    p.line(6.0, 10.0, 8.0, 10.0);
    p.circle(11.0, 10.0, 1.3);
    p.poly(&[(14.0, 11.0), (15.0, 9.0), (16.0, 11.0)]);
    p.m(9.0, 16.0).q(11.0, 14.8, 13.0, 16.0);
}

/// A spinning top: its body with a band, the handle and its knob, and lines of its spin at either side.
pub(in crate::stencil::families::tables::family_icons) fn spin_top(p: &mut Pen) {
    p.m(12.0, 21.0)
        .c(9.0, 18.0, 4.0, 14.0, 4.0, 11.0)
        .c(4.0, 9.0, 8.0, 8.0, 12.0, 8.0)
        .c(16.0, 8.0, 20.0, 9.0, 20.0, 11.0)
        .c(20.0, 14.0, 15.0, 18.0, 12.0, 21.0)
        .close();
    p.line(12.0, 8.0, 12.0, 4.0);
    p.rounded(10.8, 2.5, 13.2, 4.0, 0.5);
    p.m(4.3, 12.0).c(8.0, 13.5, 16.0, 13.5, 19.7, 12.0);
    p.m(1.0, 15.0).q(2.0, 17.0, 4.0, 18.0);
    p.m(23.0, 15.0).q(22.0, 17.0, 20.0, 18.0);
}
