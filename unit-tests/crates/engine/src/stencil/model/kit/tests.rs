use super::*;
use crate::stencil::group_master::Factor;

/// A point of a set at the default size of a box of `w` by `h` inches.
fn at(p: &Point, w: f64, h: f64) -> (f64, f64) {
    (p.x.value(w, h), p.y.value(w, h))
}

#[test]
fn the_sides_are_the_four_middles_and_grid3_has_three_on_each_side_facing_outward() {
    let middles: Vec<(f64, f64)> = SIDES.iter().map(|p| at(p, 1.0, 1.0)).collect();
    assert_eq!(middles, [(0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)]);
    assert_eq!(TIPS4.iter().map(|p| at(p, 1.0, 1.0)).collect::<Vec<_>>(), middles);
    let mut per_side = [0; 4];
    for p in &GRID3 {
        let (x, y) = at(p, 1.0, 1.0);
        let side = match (p.dx, p.dy) {
            (dx, dy) if dx == 0.0 && dy == 1.0 => 0,
            (dx, dy) if dx == -1.0 && dy == 0.0 => 1,
            (dx, dy) if dx == 0.0 && dy == -1.0 => 2,
            _ => 3,
        };
        per_side[side] += 1;
        // On the side it faces, at a quarter, a half or three quarters.
        let (on, along) = match side {
            0 => (y == 1.0, x),
            1 => (x == 0.0, y),
            2 => (y == 0.0, x),
            _ => (x == 1.0, y),
        };
        assert!(on && [0.25, 0.5, 0.75].contains(&along), "{p:?}");
    }
    assert_eq!(per_side, [3, 3, 3, 3]);
    let mut seen: Vec<String> = GRID3.iter().map(|p| format!("{:?}", at(p, 1.0, 1.0))).collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 12, "twelve different places");
}

#[test]
fn the_ring_is_on_the_ellipse_and_every_point_leaves_along_an_axis_away_from_the_centre() {
    assert_eq!(RING8.len(), 8);
    for (k, p) in RING8.iter().enumerate() {
        let (x, y) = at(p, 1.0, 1.0);
        let (rx, ry) = ring_point(k, 8);
        assert!((x - rx).abs() < 1e-9 && (y - ry).abs() < 1e-9, "point {k}: ({x}, {y}) against ({rx}, {ry})");
        assert!(((x - 0.5).powi(2) + (y - 0.5).powi(2) - 0.25).abs() < 1e-9, "point {k} is on the ellipse");
        assert_eq!(p.dx.abs() + p.dy.abs(), 1.0, "point {k} leaves along an axis");
        assert!((x - 0.5) * p.dx + (y - 0.5) * p.dy >= -1e-9, "point {k} faces away from the centre");
    }
    // On a box that is not a square the points are shares of it.
    let (x, y) = at(&RING8[2], 2.0, 1.0);
    assert_eq!((x, y), (0.0, 0.5));
}

#[test]
fn ring_point_is_total_and_stays_in_the_box() {
    assert_eq!(ring_point(0, 0), (0.5, 1.0));
    assert_eq!(ring_point(5, 0), (0.5, 1.0));
    for n in 1..=64 {
        for k in 0..n {
            let (x, y) = ring_point(k, n);
            assert!((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y), "{k}/{n}");
            assert!(((x - 0.5).powi(2) + (y - 0.5).powi(2) - 0.25).abs() < 1e-9, "{k}/{n} is on the unit ellipse");
        }
    }
    assert_eq!(ring_point(8, 8), ring_point(0, 8), "a k past n goes round again");
    assert_eq!(ring_point(0, 4), (0.5, 1.0));
    let left = ring_point(1, 4);
    assert!((left.0).abs() < 1e-9 && (left.1 - 0.5).abs() < 1e-9, "a quarter turn is the left middle: {left:?}");
}

#[test]
fn the_bar_has_five_on_each_long_side_and_one_at_each_end() {
    let all: Vec<(f64, f64)> = BAR.iter().map(|p| at(p, 6.0, 0.1)).collect();
    assert_eq!(all.iter().filter(|(_, y)| (*y - 0.1).abs() < 1e-12).count(), 5, "top");
    assert_eq!(all.iter().filter(|(_, y)| *y == 0.0).count(), 5, "bottom");
    assert_eq!(all.iter().filter(|(x, _)| *x == 0.0).count(), 1, "left end");
    assert_eq!(all.iter().filter(|(x, _)| *x == 6.0).count(), 1, "right end");
    for p in &BAR {
        let (x, y) = at(p, 6.0, 0.1);
        assert!((0.0..=6.0).contains(&x) && (-1e-12..=0.1 + 1e-12).contains(&y));
        assert_eq!(p.dx.abs() + p.dy.abs(), 1.0);
    }
}

#[test]
fn the_stem_has_a_pair_at_each_even_step_down_the_middle_and_the_array_agrees_with_the_list() {
    let list = stem_points(4);
    assert_eq!(list.len(), 8);
    let ys: Vec<f64> = list.iter().step_by(2).map(|p| at(p, 1.0, 1.0).1).collect();
    assert_eq!(ys.iter().map(|y| (y * 10.0).round() / 10.0).collect::<Vec<_>>(), [0.8, 0.6, 0.4, 0.2]);
    for pair in list.chunks(2) {
        assert_eq!((pair[0].dx, pair[1].dx), (-1.0, 1.0), "one faces left and one right");
        assert_eq!(at(&pair[0], 2.0, 3.0), at(&pair[1], 2.0, 3.0), "on the same place of the stem");
        assert_eq!(at(&pair[0], 2.0, 3.0).0, 1.0, "down the middle");
    }
    let array = stem_array::<8>();
    for (a, b) in list.iter().zip(array.iter()) {
        assert_eq!((at(a, 1.0, 1.0), a.dx, a.dy), (at(b, 1.0, 1.0), b.dx, b.dy));
    }
    assert_eq!(stem_points(0).len(), 0);
    assert_eq!(stem_points(1_000).len(), MAX_STEMS * 2, "capped");
    assert_eq!(stem_array::<40>().len(), 40);
    // The share is in (0, 1) and grows down the stem as the height falls.
    for n in 1..=MAX_STEMS {
        let steps = stem_points(n);
        let shares: Vec<f64> = steps.iter().step_by(2).map(|p| at(p, 1.0, 1.0).1).collect();
        assert!(shares.iter().all(|y| *y > 0.0 && *y < 1.0));
        assert!(shares.windows(2).all(|w| w[0] > w[1]), "each step is lower than the one before: {shares:?}");
    }
}

#[test]
fn the_label_box_is_below_the_figure_and_wider_than_it() {
    let b = LABEL_BELOW;
    assert!(b.y + b.h <= 0.0, "it ends at or below the figure's bottom");
    assert!(b.x < 0.0 && b.x + b.w > 1.0, "it is wider than the figure, centred");
    assert!((b.x + b.w / 2.0 - 0.5).abs() < 1e-12);
}

#[test]
fn a_corner_radius_gives_way_on_a_small_box_and_a_coordinate_with_a_length_writes_it() {
    // The value is the one at the master's own scale, whatever factor the formula names.
    let corner = fr(0.15, 1.0);
    assert!((corner.value(1.6, 1.2) - 0.15).abs() < 1e-12);
    assert!((corner.value(0.4, 0.4) - 0.1).abs() < 1e-12, "a quarter of the shorter side when that is less");
    assert!((W.plus(fk(-0.2)).value(1.0, 1.0) - 0.8).abs() < 1e-12);
    assert!((fk(0.2).value(5.0, 5.0) - 0.2).abs() < 1e-12);
    // A fixed length and a corner radius are written times the factor of the page's drop scale: a shape reads its own, a member of a group the group's. A share of the box is not.
    let own = "IF(DropOnPageScale>0,DropOnPageScale,1)";
    let group = "IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)";
    assert_eq!(corner.formula(Factor::Shape), Some(format!("MIN(0.15*{own},MIN(Width,Height)*0.25)")));
    assert_eq!(W.plus(fr(0.15, -1.0)).formula(Factor::Shape), Some(format!("Width-MIN(0.15*{own},MIN(Width,Height)*0.25)")));
    assert_eq!(fr(0.15, -0.5).formula(Factor::Shape), Some(format!("-0.5*MIN(0.15*{own},MIN(Width,Height)*0.25)")));
    assert_eq!(W.plus(fk(-0.2)).formula(Factor::Shape), Some(format!("Width-0.2*{own}")));
    assert_eq!(W.plus(fk(-0.2)).formula(Factor::Group), Some(format!("Width-0.2*{group}")));
    assert_eq!(fk(0.2).formula(Factor::Shape), Some(format!("0.2*{own}")), "a fixed length alone is a length times the factor");
    assert_eq!(fk(-0.1).formula(Factor::Group), Some(format!("-0.1*{group}")));
    assert_eq!(fk(0.0).formula(Factor::Shape), None, "no length is the constant 0");
    assert_eq!(mix(0.5, -0.12).formula(Factor::Shape).as_deref(), Some("Width*0.5-Height*0.12"), "a share of the box follows the box");
    assert_eq!(fw(0.0).formula(Factor::Group), None);
    // The cell holds the value at the master's own scale.
    assert_eq!(fk(0.2).cell(1.0, 1.0, Factor::Shape).value.as_ref().and_then(|v| v.number()), Some(0.2));
    assert_eq!(fw(0.0).cell(1.0, 1.0, Factor::Shape).formula.text(), None, "0 is a plain constant");
}
