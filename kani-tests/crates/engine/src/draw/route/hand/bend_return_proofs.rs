//! Kani proofs that a bend whose middle leg collapsed gets its corners back at the same station ([`collapsed_fraction`], [`restore_bend`]). They
//! cover one route a unit long, level and upright, with the middle leg at any station from 0.01 to 0.99.

use super::{collapsed_fraction, restore_bend};

fn check_unit_bend(horizontal: bool) {
    let station: f64 = kani::any();
    kani::assume((0.01..=0.99).contains(&station));
    let point = |along, across| if horizontal { (along, across) } else { (across, along) };
    let start = point(0.0, 1.0);
    let corner = point(station, 1.0);
    let end = point(1.0, 1.0);
    let old = [start, corner, point(station, -1.0), point(1.0, -1.0)];
    let aligned = [start, end];

    let retained = collapsed_fraction(&old, &aligned).expect("the middle leg collapsed");
    assert_eq!(retained, station);
    let mut restored = aligned.to_vec();
    restore_bend(&mut restored, retained);
    assert_eq!(restored.as_slice(), [start, corner, corner, end]);

    // Neither a genuine one-leg route nor a bend whose ends still slant has a station to save.
    assert_eq!(collapsed_fraction(&aligned, &aligned), None);
    let diagonal = [start, old[3]];
    assert_eq!(collapsed_fraction(&old, &diagonal), None);
    let mut slant = diagonal.to_vec();
    restore_bend(&mut slant, retained);
    assert_eq!(slant.as_slice(), diagonal);

    kani::cover!(retained == 0.01, "first admitted station");
    kani::cover!(retained == 0.5, "midpoint station");
    kani::cover!(retained == 0.99, "last admitted station");
}

#[kani::proof]
#[kani::unwind(5)]
fn horizontal_collapse_restores_the_retained_station() {
    check_unit_bend(true);
}

#[kani::proof]
#[kani::unwind(5)]
fn vertical_collapse_restores_the_retained_station() {
    check_unit_bend(false);
}
