//! A value shown or stored in a unit raised to a large power.

use diacraft_units::{Quantity, Unit};

/// Whether `a` and `b` are finite, non-zero and equal to within a relative trillionth.
fn near(a: f64, b: f64) -> bool {
    a.is_finite() && b.is_finite() && (a / b - 1.0).abs() <= 1e-12
}

#[test]
fn a_value_at_a_large_power_shows_what_it_is() {
    // A mile to the 127th power: its factor overflows as one power, though the stored number and the shown one both fit.
    let base = Unit::Mile.base_per_unit();
    let low = base.powi(63);
    let high = base.powi(64);
    let stored = 1e308_f64;
    let q = Quantity::with_dim(stored, Unit::Mile, 127);
    let want = (stored / low) / high;
    assert!(want.is_finite() && want > 0.0, "{want:e}");
    let shown = q.shown();
    assert!(near(shown, want), "shown {shown:e}, wanted {want:e}");
    let in_mile = q.value_in(Unit::Mile).expect("a mile is shown in a mile");
    assert!(near(in_mile, want), "value_in {in_mile:e}, wanted {want:e}");

    // A negative power underflows as one power: the value times the factor to the power.
    let stored_tiny = 1e-250_f64;
    let foot = Quantity::with_dim(stored_tiny, Unit::Foot, -128);
    let half = 12f64.powi(64);
    let want_foot = (stored_tiny * half) * half;
    assert!(want_foot.is_finite() && want_foot > 0.0, "{want_foot:e}");
    let shown_foot = foot.shown();
    assert!(near(shown_foot, want_foot), "shown {shown_foot:e}, wanted {want_foot:e}");
    let in_foot = foot.value_in(Unit::Foot).expect("a foot is shown in a foot");
    assert!(near(in_foot, want_foot), "value_in {in_foot:e}, wanted {want_foot:e}");
}

#[test]
fn a_number_shown_at_a_large_power_is_stored_as_what_it_is() {
    // A number of miles to the 127th power: storing it multiplies by the factor twice, not by an overflowed power.
    let base = Unit::Mile.base_per_unit();
    let low = base.powi(63);
    let high = base.powi(64);
    let shown = 1e-308_f64;
    let want = (shown * low) * high;
    assert!(want.is_finite() && want > 0.0, "{want:e}");
    let q = Quantity::from_shown(shown, Unit::Mile, 127);
    assert!(near(q.stored, want), "stored {:e}, wanted {want:e}", q.stored);
    assert_eq!((q.unit, q.dim()), (Unit::Mile, 127));
    assert!((q.shown() / shown - 1.0).abs() < 1e-12, "round trip {}", q.shown());

    // A number shown in miles to the -128th power: dividing by the factor twice, not by an underflowed power.
    let shown_big = 1e308_f64;
    let want_stored = (shown_big / high) / high;
    assert!(want_stored.is_finite() && want_stored > 0.0, "{want_stored:e}");
    let q_neg = Quantity::from_shown(shown_big, Unit::Mile, -128);
    assert!(near(q_neg.stored, want_stored), "stored {:e}, wanted {want_stored:e}", q_neg.stored);
    assert_eq!((q_neg.unit, q_neg.dim()), (Unit::Mile, -128));
    assert!((q_neg.shown() / shown_big - 1.0).abs() < 1e-12, "round trip {}", q_neg.shown());
}
