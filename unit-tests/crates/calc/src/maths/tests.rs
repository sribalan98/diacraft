use super::*;

/// The digits `libm` gives, which are in the stencil files: a version of the crate that gives others must be seen, since the index is then written again.
#[test]
fn inside_portably_the_digits_are_the_crates_and_outside_they_are_the_systems() {
    let inside = portably(|| [sin(0.1), cos(1.396751086952158), atan2(-0.337, 0.349), pow(1.1, 2.0), pow(2.0, 0.5), log10(1000.0)]);
    assert_eq!(
        inside.map(f64::to_bits),
        [libm::sin(0.1), libm::cos(1.396751086952158), libm::atan2(-0.337, 0.349), 1.1 * 1.1, libm::pow(2.0, 0.5), 3.0].map(f64::to_bits)
    );
    assert_eq!(sin(0.1).to_bits(), 0.1_f64.sin().to_bits());
    // The way back is kept when the work panics.
    assert!(std::panic::catch_unwind(|| portably(|| panic!("work"))).is_err());
    assert!(!portable::on());
    portably(|| {
        portably(|| ());
        assert!(portable::on(), "the inner work puts back the outer's");
    });
}

#[test]
fn a_sine_with_its_cosine_and_a_length_are_the_crates_inside_portably() {
    let (s, c, l) = portably(|| {
        let (s, c) = sin_cos(1.396751086952158);
        (s, c, hypot(-0.337, 0.349))
    });
    let (of_crate_s, of_crate_c) = libm::sincos(1.396751086952158);
    assert_eq!([s, c, l].map(f64::to_bits), [of_crate_s, of_crate_c, libm::hypot(-0.337, 0.349)].map(f64::to_bits));
    assert_eq!(sin_cos(0.1).0.to_bits(), 0.1_f64.sin().to_bits());
    assert_eq!(hypot(3.0, 4.0).to_bits(), 5.0_f64.to_bits());
}
