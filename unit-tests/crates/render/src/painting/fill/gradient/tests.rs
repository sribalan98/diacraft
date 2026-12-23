use super::*;

/// A linear gradient at `degrees` from black to `#C80064`, which turns with its shape.
fn linear(degrees: f64) -> GradientSpec {
    let stop = |pos: f64, r: u8, b: u8| Stop { pos, color: Rgba { r, g: 0, b, a: 255 } };
    let stops = vec![stop(0.0, 0, 0), stop(1.0, 200, 100)];
    GradientSpec { dir: 0, angle: degrees.to_radians(), stops, rotate_with_shape: true, square_bands: false }
}

/// `t` at the share (`u`, `v`) of `frame_box`, from its lower left, of a linear gradient at `degrees`.
fn t_at(degrees: f64, frame_box: Rect, u: f64, v: f64) -> f64 {
    t_of(&linear(degrees), frame_box, u, v)
}

/// The same for `spec`, read from the paint `build` made (through its transform, as a target does).
fn t_of(spec: &GradientSpec, frame_box: Rect, u: f64, v: f64) -> f64 {
    let GradFill::Paint { paint: Paint::Gradient(g), paint_transform } = build(spec, frame_box, Affine::IDENTITY) else {
        panic!("a linear gradient is a gradient paint")
    };
    let GradientKind::Linear { start, end } = g.kind else { panic!("{:?}", g.kind) };
    let p = Point::new(frame_box.x0 + u * frame_box.width(), frame_box.y0 + v * frame_box.height());
    let q = paint_transform.inverse() * p;
    (q - start).dot(end - start) / (end - start).hypot2()
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-9, "{what}: t {got}, expected {want}");
}

/// A box `w` by `h` away from the origin, so that a layout which forgot the box's place would show.
fn boxed(w: f64, h: f64) -> Rect {
    Rect::new(3.0, 5.0, 3.0 + w, 5.0 + h)
}

#[test]
fn grad_v5_a_linear_gradient_is_laid_out_in_the_unit_box() {
    // 2 by 1, 45 degrees.
    let b = boxed(2.0, 1.0);
    near(t_at(45.0, b, 0.5, 0.5), 0.5, "the centre");
    near(t_at(45.0, b, 0.5, 1.0), 0.146_446_609_406_726_24, "the middle of the top edge");
    near(t_at(45.0, b, 0.5, 0.0), 0.853_553_390_593_273_8, "the middle of the bottom edge");
    near(t_at(45.0, b, 0.0, 1.0), -0.207_106_781_186_547_5, "the top-left corner, which takes the first stop");
}

#[test]
fn grad_v14_at_sixty_degrees_on_a_box_four_times_as_wide_as_high() {
    // The page metric gave 0.151084744 and 0.348915256 at the two places.
    let b = boxed(4.0, 1.0);
    near(t_at(60.0, b, 0.5, 0.5), 0.5, "the centre");
    near(t_at(60.0, b, 0.0, 0.5), 0.25, "the middle of the left edge");
    near(t_at(60.0, b, 0.5, 1.0), 0.066_987_298_107_780_68, "the middle of the top edge");
    // At 0 and 90 degrees the two layouts agree.
    near(t_at(0.0, b, 0.0, 0.2), 0.0, "0 degrees, the left edge");
    near(t_at(0.0, b, 1.0, 0.8), 1.0, "0 degrees, the right edge");
    near(t_at(90.0, b, 0.2, 1.0), 0.0, "90 degrees, the top edge");
    near(t_at(90.0, b, 0.8, 0.0), 1.0, "90 degrees, the bottom edge");
}

#[test]
fn square_bands_reach_from_corner_to_corner_square_to_the_angle() {
    // Another program's gradient: on a 2 by 1 box at 45 degrees the top-left corner is 0 and the bottom-right 1, and the middle of
    // the top edge a third, as the bands are square to the angle on the page.
    let b = boxed(2.0, 1.0);
    let mut spec = linear(45.0);
    spec.square_bands = true;
    near(t_of(&spec, b, 0.0, 1.0), 0.0, "the top-left corner");
    near(t_of(&spec, b, 1.0, 0.0), 1.0, "the bottom-right corner");
    near(t_of(&spec, b, 0.5, 1.0), 1.0 / 3.0, "the middle of the top edge");
}

#[test]
fn a_box_with_no_extent_one_way_runs_its_stops_over_its_length() {
    // A straight line's stroke box has no height (or only rounding noise): there is no unit square, so the stops run from end to end as before.
    for height in [0.0, 1.0e-13] {
        let b = boxed(2.0, height);
        near(t_at(45.0, b, 0.0, 0.0), 0.0, "the left end");
        near(t_at(45.0, b, 1.0, 0.0), 1.0, "the right end");
    }
}
