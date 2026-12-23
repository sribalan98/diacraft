use super::*;

#[test]
fn hsl_gives_the_primaries() {
    assert_eq!(hsl_to_rgb(0.0, 1.0, 0.5), [1.0, 0.0, 0.0]);
    assert_eq!(hsl_to_rgb(120.0, 1.0, 0.5), [0.0, 1.0, 0.0]);
    assert_eq!(hsl_to_rgb(240.0, 1.0, 0.5), [0.0, 0.0, 1.0]);
    assert_eq!(hsl_to_rgb(-120.0, 1.0, 0.5), [0.0, 0.0, 1.0]);
    for n in [0.0, 0.5, 1.0] {
        let [r, g, b] = hsl_to_rgb(f64::NAN, n, n);
        assert!([r, g, b].iter().all(|c| (0.0..=1.0).contains(c)));
    }
}

#[test]
fn a_byte_is_rounded_and_held() {
    assert_eq!([to_u8(-3.0), to_u8(0.4), to_u8(0.5), to_u8(254.5), to_u8(1e300), to_u8(f64::NAN), to_u8(f64::INFINITY)], [0, 0, 1, 255, 255, 0, 255]);
}
