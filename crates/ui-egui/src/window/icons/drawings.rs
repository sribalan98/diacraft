//! The icon base drawings outside the grouped sets, one function for each arm of the base match.

use super::{Base, P, Pen};

pub(super) fn page_portrait(pen: &Pen<'_>) {
    pen.rect((0.26, 0.08), (0.74, 0.92), pen.fill);
    pen.line((0.36, 0.34), (0.64, 0.34));
    pen.line((0.36, 0.5), (0.64, 0.5));
    pen.acc_rect((0.36, 0.66), (0.64, 0.8));
}

pub(super) fn page_landscape(pen: &Pen<'_>) {
    pen.rect((0.08, 0.26), (0.92, 0.74), pen.fill);
    pen.line((0.2, 0.4), (0.8, 0.4));
    pen.line((0.2, 0.52), (0.64, 0.52));
    pen.acc_rect((0.2, 0.6), (0.4, 0.66));
}

pub(super) fn printer(pen: &Pen<'_>) {
    pen.rect((0.28, 0.1), (0.72, 0.36), pen.fill);
    pen.rect((0.1, 0.34), (0.9, 0.7), pen.fill);
    pen.rect((0.28, 0.58), (0.72, 0.92), pen.fill);
    pen.line((0.36, 0.72), (0.64, 0.72));
    pen.line((0.36, 0.82), (0.56, 0.82));
    pen.acc_circle((0.8, 0.46), 0.04);
}

pub(super) fn swatches(pen: &Pen<'_>) {
    pen.acc_rect((0.1, 0.1), (0.46, 0.46));
    pen.rect((0.54, 0.1), (0.9, 0.46), pen.fill);
    pen.rect((0.1, 0.54), (0.46, 0.9), pen.fill);
    pen.rect((0.54, 0.54), (0.9, 0.9), pen.fill);
}

pub(super) fn bucket(pen: &Pen<'_>) {
    pen.poly(&[(0.18, 0.46), (0.5, 0.14), (0.82, 0.46), (0.5, 0.78)], pen.fill);
    pen.acc_circle((0.86, 0.72), 0.07);
    pen.acc_rect((0.1, 0.86), (0.9, 0.96));
}

pub(super) fn pen_line(pen: &Pen<'_>) {
    pen.line((0.1, 0.9), (0.6, 0.9));
    pen.poly(&[(0.66, 0.1), (0.9, 0.34), (0.36, 0.74), (0.2, 0.72), (0.22, 0.56)], pen.fill);
}

pub(super) fn shadow(pen: &Pen<'_>) {
    pen.acc_rect((0.3, 0.3), (0.92, 0.92));
    pen.rect((0.1, 0.1), (0.7, 0.7), pen.fill);
}

pub(super) fn align(pen: &Pen<'_>) {
    pen.line((0.14, 0.08), (0.14, 0.92));
    pen.acc_rect((0.22, 0.2), (0.84, 0.4));
    pen.acc_rect((0.22, 0.6), (0.58, 0.8));
}

pub(super) fn move_arrows(pen: &Pen<'_>) {
    pen.line((0.5, 0.1), (0.5, 0.9));
    pen.line((0.1, 0.5), (0.9, 0.5));
    pen.path(&[(0.4, 0.22), (0.5, 0.1), (0.6, 0.22)]);
    pen.path(&[(0.4, 0.78), (0.5, 0.9), (0.6, 0.78)]);
    pen.path(&[(0.22, 0.4), (0.1, 0.5), (0.22, 0.6)]);
    pen.path(&[(0.78, 0.4), (0.9, 0.5), (0.78, 0.6)]);
}

pub(super) fn front_back(pen: &Pen<'_>, base: Base) {
    let (a, b) = if base == Base::Front { (pen.fill, pen.acc) } else { (pen.acc, pen.fill) };
    pen.rect((0.1, 0.1), (0.62, 0.62), a);
    pen.rect((0.38, 0.38), (0.9, 0.9), b);
}

pub(super) fn group(pen: &Pen<'_>) {
    pen.dashed((0.06, 0.06), (0.94, 0.94));
    pen.rect((0.18, 0.2), (0.48, 0.5), pen.fill);
    pen.rect((0.52, 0.5), (0.82, 0.8), pen.fill);
}

pub(super) fn swap(pen: &Pen<'_>) {
    pen.line((0.12, 0.34), (0.82, 0.34));
    pen.path(&[(0.68, 0.2), (0.84, 0.34), (0.68, 0.48)]);
    pen.line((0.88, 0.7), (0.18, 0.7));
    pen.path(&[(0.32, 0.56), (0.16, 0.7), (0.32, 0.84)]);
}

pub(super) fn magnifier(pen: &Pen<'_>) {
    pen.circle((0.42, 0.42), 0.28, pen.fill);
    pen.line((0.62, 0.62), (0.9, 0.9));
}

pub(super) fn layers(pen: &Pen<'_>) {
    pen.poly(&[(0.5, 0.08), (0.94, 0.3), (0.5, 0.52), (0.06, 0.3)], pen.fill);
    pen.path(&[(0.06, 0.5), (0.5, 0.72), (0.94, 0.5)]);
    pen.path(&[(0.06, 0.7), (0.5, 0.92), (0.94, 0.7)]);
}

pub(super) fn select(pen: &Pen<'_>) {
    pen.dashed((0.08, 0.08), (0.7, 0.7));
    pen.poly(&[(0.42, 0.4), (0.42, 0.9), (0.55, 0.78), (0.64, 0.96), (0.72, 0.92), (0.63, 0.74), (0.8, 0.74)], pen.fill);
}

pub(super) fn picture(pen: &Pen<'_>) {
    pen.rect((0.08, 0.16), (0.92, 0.84), pen.fill);
    pen.acc_circle((0.32, 0.38), 0.08);
    pen.path(&[(0.12, 0.78), (0.4, 0.5), (0.58, 0.68), (0.72, 0.54), (0.9, 0.76)]);
}

pub(super) fn chart(pen: &Pen<'_>) {
    pen.path(&[(0.1, 0.1), (0.1, 0.9), (0.92, 0.9)]);
    pen.acc_rect((0.22, 0.52), (0.36, 0.86));
    pen.acc_rect((0.45, 0.3), (0.59, 0.86));
    pen.acc_rect((0.68, 0.42), (0.82, 0.86));
}

pub(super) fn container(pen: &Pen<'_>) {
    pen.dashed((0.06, 0.12), (0.94, 0.88));
    pen.rect((0.18, 0.4), (0.42, 0.72), pen.fill);
    pen.rect((0.56, 0.4), (0.8, 0.72), pen.fill);
    pen.acc_rect((0.06, 0.12), (0.94, 0.26));
}

pub(super) fn callout_bubble(pen: &Pen<'_>) {
    pen.poly(&[(0.08, 0.14), (0.92, 0.14), (0.92, 0.66), (0.5, 0.66), (0.26, 0.92), (0.3, 0.66), (0.08, 0.66)], pen.fill);
    pen.line((0.24, 0.32), (0.76, 0.32));
    pen.line((0.24, 0.48), (0.6, 0.48));
}

pub(super) fn link(pen: &Pen<'_>) {
    pen.rect((0.06, 0.34), (0.54, 0.66), pen.fill);
    pen.rect((0.46, 0.34), (0.94, 0.66), pen.fill);
    pen.acc_line((0.36, 0.5), (0.64, 0.5));
}

pub(super) fn palette(pen: &Pen<'_>) {
    let o = pen.ellipse_pts((0.5, 0.5), 0.42, 0.38, 0.0, std::f32::consts::TAU);
    pen.poly(&o, pen.fill);
    pen.acc_circle((0.32, 0.42), 0.07);
    pen.acc_circle((0.5, 0.28), 0.07);
    pen.acc_circle((0.68, 0.42), 0.07);
}

pub(super) fn resize(pen: &Pen<'_>) {
    pen.rect((0.14, 0.14), (0.7, 0.7), pen.fill);
    pen.acc_line((0.48, 0.92), (0.92, 0.48));
    pen.path(&[(0.92, 0.7), (0.92, 0.48), (0.7, 0.48)]);
}

pub(super) fn gear(pen: &Pen<'_>) {
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        pen.line((0.5 + 0.3 * a.cos(), 0.5 + 0.3 * a.sin()), (0.5 + 0.44 * a.cos(), 0.5 + 0.44 * a.sin()));
    }
    pen.circle((0.5, 0.5), 0.3, pen.fill);
    pen.acc_circle((0.5, 0.5), 0.1);
}

pub(super) fn window(pen: &Pen<'_>) {
    pen.rect((0.08, 0.14), (0.92, 0.86), pen.fill);
    pen.acc_rect((0.08, 0.14), (0.92, 0.3));
}

pub(super) fn eye(pen: &Pen<'_>) {
    let top = pen.ellipse_pts((0.5, 0.78), 0.44, 0.5, std::f32::consts::PI * 1.2, std::f32::consts::PI * 1.8);
    pen.path(&top);
    let bottom = pen.ellipse_pts((0.5, 0.22), 0.44, 0.5, std::f32::consts::PI * 0.2, std::f32::consts::PI * 0.8);
    pen.path(&bottom);
    pen.acc_circle((0.5, 0.5), 0.12);
}

pub(super) fn fit(pen: &Pen<'_>) {
    for (cx, cy) in [(0.1, 0.1), (0.9, 0.1), (0.1, 0.9), (0.9, 0.9)] {
        let (dx, dy) = (if cx < 0.5 { 0.24 } else { -0.24 }, if cy < 0.5 { 0.24 } else { -0.24 });
        pen.path(&[(cx + dx, cy), (cx, cy), (cx, cy + dy)]);
    }
    pen.acc_rect((0.34, 0.34), (0.66, 0.66));
}

pub(super) fn spelling(pen: &Pen<'_>) {
    pen.text((0.4, 0.34), "abc", 0.4, pen.ink);
    pen.acc_path(&[(0.14, 0.74), (0.36, 0.92), (0.86, 0.5)]);
}

pub(super) fn book(pen: &Pen<'_>) {
    pen.poly(&[(0.5, 0.2), (0.5, 0.9), (0.08, 0.82), (0.08, 0.12)], pen.fill);
    pen.poly(&[(0.5, 0.2), (0.5, 0.9), (0.92, 0.82), (0.92, 0.12)], pen.fill);
}

pub(super) fn globe(pen: &Pen<'_>) {
    let o = pen.ellipse_pts((0.5, 0.5), 0.4, 0.4, 0.0, std::f32::consts::TAU);
    pen.poly(&o, pen.fill);
    pen.line((0.1, 0.5), (0.9, 0.5));
    let m = pen.ellipse_pts((0.5, 0.5), 0.18, 0.4, 0.0, std::f32::consts::TAU);
    pen.acc_path(&m);
}

pub(super) fn ruler(pen: &Pen<'_>) {
    pen.rect((0.06, 0.34), (0.94, 0.7), pen.fill);
    for i in 0..6 {
        let x = 0.16 + 0.14 * i as f32;
        pen.line((x, 0.34), (x, if i % 2 == 0 { 0.54 } else { 0.46 }));
    }
}

pub(super) fn grid(pen: &Pen<'_>) {
    pen.rect((0.1, 0.1), (0.9, 0.9), pen.fill);
    pen.line((0.37, 0.1), (0.37, 0.9));
    pen.line((0.63, 0.1), (0.63, 0.9));
    pen.line((0.1, 0.37), (0.9, 0.37));
    pen.line((0.1, 0.63), (0.9, 0.63));
}

pub(super) fn magnet(pen: &Pen<'_>) {
    let arc = pen.ellipse_pts((0.5, 0.5), 0.32, 0.34, std::f32::consts::PI, std::f32::consts::TAU);
    pen.path(&arc);
    pen.line((0.18, 0.5), (0.18, 0.82));
    pen.line((0.82, 0.5), (0.82, 0.82));
    pen.acc_rect((0.1, 0.78), (0.26, 0.92));
    pen.acc_rect((0.74, 0.78), (0.9, 0.92));
}

pub(super) fn database(pen: &Pen<'_>) {
    let top = pen.ellipse_pts((0.5, 0.24), 0.36, 0.12, 0.0, std::f32::consts::TAU);
    pen.poly(&top, pen.fill);
    pen.line((0.14, 0.24), (0.14, 0.78));
    pen.line((0.86, 0.24), (0.86, 0.78));
    pen.path(&pen.ellipse_pts((0.5, 0.5), 0.36, 0.12, 0.0, std::f32::consts::PI));
    pen.path(&pen.ellipse_pts((0.5, 0.78), 0.36, 0.12, 0.0, std::f32::consts::PI));
}

pub(super) fn table(pen: &Pen<'_>) {
    pen.rect((0.08, 0.14), (0.92, 0.86), pen.fill);
    pen.acc_rect((0.08, 0.14), (0.92, 0.32));
    pen.line((0.5, 0.14), (0.5, 0.86));
    pen.line((0.08, 0.59), (0.92, 0.59));
}

pub(super) fn turn_left_right(pen: &Pen<'_>, base: Base) {
    // A box and an arc over it that ends in the head of an arrow: right runs the arc clockwise, left is its mirror image.
    let mirror = |q: P| if base == Base::TurnLeft { (1.0 - q.0, q.1) } else { q };
    pen.rect((0.28, 0.54), (0.72, 0.92), pen.fill);
    let arc = pen.ellipse_pts((0.5, 0.5), 0.38, 0.34, -2.8, -0.35);
    let tip = arc.last().copied().unwrap_or((0.85, 0.38));
    let arc: Vec<P> = arc.into_iter().map(mirror).collect();
    pen.acc_path(&arc);
    pen.acc_path(&[mirror((tip.0 - 0.17, tip.1)), mirror(tip), mirror((tip.0, tip.1 - 0.17))]);
}

pub(super) fn align_center(pen: &Pen<'_>) {
    pen.line((0.5, 0.08), (0.5, 0.92));
    pen.acc_rect((0.16, 0.2), (0.84, 0.4));
    pen.acc_rect((0.3, 0.6), (0.7, 0.8));
}

pub(super) fn align_right(pen: &Pen<'_>) {
    pen.line((0.86, 0.08), (0.86, 0.92));
    pen.acc_rect((0.16, 0.2), (0.78, 0.4));
    pen.acc_rect((0.42, 0.6), (0.78, 0.8));
}

pub(super) fn align_top(pen: &Pen<'_>) {
    pen.line((0.08, 0.14), (0.92, 0.14));
    pen.acc_rect((0.2, 0.22), (0.4, 0.84));
    pen.acc_rect((0.6, 0.22), (0.8, 0.58));
}

pub(super) fn align_middle(pen: &Pen<'_>) {
    pen.line((0.08, 0.5), (0.92, 0.5));
    pen.acc_rect((0.2, 0.16), (0.4, 0.84));
    pen.acc_rect((0.6, 0.3), (0.8, 0.7));
}

pub(super) fn align_bottom(pen: &Pen<'_>) {
    pen.line((0.08, 0.86), (0.92, 0.86));
    pen.acc_rect((0.2, 0.16), (0.4, 0.78));
    pen.acc_rect((0.6, 0.42), (0.8, 0.78));
}

pub(super) fn flip_h(pen: &Pen<'_>) {
    pen.dashed_line((0.5, 0.06), (0.5, 0.94));
    pen.poly(&[(0.4, 0.2), (0.4, 0.8), (0.08, 0.8)], pen.fill);
    pen.poly(&[(0.6, 0.2), (0.6, 0.8), (0.92, 0.8)], pen.acc);
}

pub(super) fn flip_v(pen: &Pen<'_>) {
    pen.dashed_line((0.06, 0.5), (0.94, 0.5));
    pen.poly(&[(0.2, 0.4), (0.8, 0.4), (0.2, 0.08)], pen.fill);
    pen.poly(&[(0.2, 0.6), (0.8, 0.6), (0.2, 0.92)], pen.acc);
}
