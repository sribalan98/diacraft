//! **The angle of a group**: the file says a turn as a number in (-pi, pi], and a drawing may hold the same turn as another number. The group has its own number again.

use std::f64::consts::PI;

use super::{Trip, cells, drawing, rect, shape, value};

/// A group of 4 by 4 inches with the angle and the flip given, which holds `members`.
fn group(id: u32, (x, y): (f64, f64), angle: f64, flip_x: f64, members: &str) -> String {
    let frame = [
        ("PinX", x, ""),
        ("PinY", y, ""),
        ("Width", 4.0, ""),
        ("Height", 4.0, ""),
        ("LocPinX", 2.0, ""),
        ("LocPinY", 2.0, ""),
        ("Angle", angle, ""),
        ("FlipX", flip_x, ""),
    ];
    shape(id, r#"Type="Group""#, &format!("{}<Shapes>{members}</Shapes>", cells(&frame)))
}

fn close(trip: &Trip, id: u32, angle: f64) {
    let read = value(&trip.after(), id, "Angle");
    assert!((read - angle).abs() < 1e-9, "the group {id} has the angle {read}, and had {angle}");
}

/// A half turn the other way round, more than a half turn either way, and a whole turn, on the page.
#[test]
fn a_group_keeps_an_angle_past_a_half_turn() {
    for angle in [-PI, 4.0, -4.0, 2.0 * PI, 7.0] {
        let trip = Trip::of(&drawing(&group(1, (4.0, 5.0), angle, 0.0, &rect(2, 2.0, 1.5))));
        close(&trip, 1, angle);
        trip.same();
    }
}

/// The same of a group in a group: one that is upright, turned, turned past a half turn, or flipped.
#[test]
fn a_group_in_a_group_keeps_an_angle_past_a_half_turn() {
    for (outer, flip) in [(0.0, 0.0), (0.5, 0.0), (4.0, 0.0), (0.0, 1.0), (-PI, 1.0)] {
        for inner in [-PI, 4.0] {
            let trip = Trip::of(&drawing(&group(1, (4.0, 5.0), outer, flip, &group(2, (2.0, 2.0), inner, 0.0, &rect(3, 2.0, 1.5)))));
            close(&trip, 2, inner);
            if outer != 0.0 {
                close(&trip, 1, outer);
            }
            trip.same();
        }
    }
}
