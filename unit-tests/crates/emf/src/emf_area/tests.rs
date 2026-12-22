use super::*;

#[test]
fn an_area_has_the_png_s_pixels() {
    let a = EmfArea { left: 0.0, bottom: 0.0, right: 2.0, top: 1.0 };
    assert_eq!(a.pixels(), Some((192.0, 96.0)));
    let b = EmfArea { left: 0.0, bottom: 0.0, right: 2.0 + 1.0e-9, top: 0.001 };
    assert_eq!(b.pixels(), Some((192.0, 1.0)));
    assert_eq!(EmfArea { left: f64::NAN, bottom: 0.0, right: 1.0, top: 1.0 }.pixels(), None);
}
