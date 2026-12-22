use super::super::tests::{H, POINT, diamond_points, doc_with, form_of, master_shape};
use super::*;

#[test]
fn a_scaled_end_keeps_the_masters_own_size_and_the_weight_and_size_class_do_not_change_it() {
    // Flags 1026 on a page of 1:1 with a master whose box is 0.1 inch tall: the box stays 0.1 inch tall, the drawing at its own size, whatever the weight and class.
    let big = 0.1;
    let points = [(big, big / 2.0), (-9.0 * big, 5.5 * big), (-19.0 * big, big / 2.0), (-9.0 * big, -4.5 * big)];
    let form = form_of(&doc_with(1026, master_shape(big, big, (big, big / 2.0), &points))).unwrap();
    for (size, weight) in [(0, 0.0), (2, 0.75 * POINT), (4, 3.0 * POINT), (6, 20.0 * POINT)] {
        assert_eq!(form.sizing(size, weight, 1.0), Ok(Sizing::By(1.0)), "class {size}, weight {weight}");
    }
    // On a page of 1:2 (half a paper inch to a drawing inch) it is half the size, whatever else.
    assert_eq!(form.sizing(2, 1.0, 0.5), Ok(Sizing::By(0.5)));
    let sized = form.sized(1.0).unwrap();
    assert!((sized.trim - 2.0).abs() < 1e-9, "the back is 20 boxes behind the pin: {}", sized.trim);
}

#[test]
fn an_unscaled_end_is_as_tall_as_the_weight_at_medium_size_and_the_class_share_elsewhere() {
    let form = form_of(&doc_with(2, master_shape(H, H, (H, H / 2.0), &diamond_points()))).unwrap();
    // At Medium the box is as tall as the weight: the factor is the weight over the box's height.
    let weight = 0.02;
    assert_eq!(form.sizing(2, weight, 1.0), Ok(Sizing::By(weight / H)));
    // At class n it is the weight times S(n) over S(2), the unit at the same weight: at 0.02 inch the units are 0.04, 0.055 and 0.075.
    let (s0, s2, s4) = (0.020 + weight, 0.035 + weight, 0.055 + weight);
    let by = |size: i64| match form.sizing(size, weight, 1.0) {
        Ok(Sizing::By(f)) => f * H / weight,
        other => panic!("{other:?}"),
    };
    assert!((by(0) - s0 / s2).abs() < 1e-12 && (by(2) - 1.0).abs() < 1e-12 && (by(4) - s4 / s2).abs() < 1e-12);
    // A class outside 0 to 6 is read as 2.
    assert!((by(9) - 1.0).abs() < 1e-12 && (by(-1) - 1.0).abs() < 1e-12);
    // A weight of 0 has a box of no height: nothing is drawn. The box of a master with no height cannot size an unscaled end.
    assert_eq!(form.sizing(2, 0.0, 1.0), Ok(Sizing::Nothing));
    let flat = form_of(&doc_with(2, master_shape(H, 0.0, (H, 0.0), &diamond_points()))).unwrap();
    assert_eq!(flat.sizing(2, weight, 1.0), Err(Refusal::Unusable));
    // A factor that is no number, or past what a drawing holds, is an end the line's size cannot draw.
    let tiny = form_of(&doc_with(2, master_shape(H, 1.0e-300, (H, 0.0), &diamond_points()))).unwrap();
    assert!(matches!(tiny.sizing(2, 1.0e300, 1.0), Err(Refusal::Unusable) | Ok(Sizing::By(_))));
    if let Ok(Sizing::By(factor)) = tiny.sizing(2, weight, 1.0) {
        assert!(tiny.sized(factor).is_none(), "a drawing past {MOST_REACH} inches is not drawn");
    }
}
