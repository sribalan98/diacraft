use super::*;

/// The Three Point rig lights a face turned square to the viewer by 0.88 and one tilted toward its upper left key by more, one away by less.
#[test]
fn the_stand_in_rig_lights_a_flat_face_by_88_hundredths() {
    let shading = Shading::stand_in();
    let share = |n: [f64; 3]| shading.light(n, 1.0).share;
    assert!((share([0.0, 0.0, 1.0]) - 0.8803).abs() < 1.0e-3, "{}", share([0.0, 0.0, 1.0]));
    let slope = std::f64::consts::FRAC_1_SQRT_2;
    assert!(share([-slope, 0.0, slope]) > share([0.0, 0.0, 1.0]));
    assert!(share([slope, 0.0, slope]) < share([0.0, 0.0, 1.0]));
    assert_eq!(share([f64::NAN, 0.0, 1.0]), 0.35);
}

/// Every rig and material gives every face a light that is a number, and a colour.
#[test]
fn every_rig_and_material_lights_every_face_with_a_number() {
    let faces = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], [f64::NAN, f64::INFINITY, 0.0]];
    for lighting in -1..=16 {
        for material in -1..=12 {
            for angle in [0.0, 90.0, 359.9, 1.0e300] {
                let shading = Shading::of(lighting, material, angle);
                for normal in faces {
                    let light = shading.light(normal, normal[2]);
                    assert!(!light.share.is_nan() && !light.gloss.is_nan(), "{lighting} {material} {angle} {normal:?}: {light:?}");
                    let _ = shading.colour(Rgba::rgb(10, 200, 250), light);
                }
            }
        }
    }
}
