//! Gradients, patterns and fill order.

use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A 2 by 2 inch square at (1, 1) with a linear red-to-blue gradient at `angle` radians (red is the first stop), and no outline.
fn gradient(angle: f64) -> ShapeBuilder {
    let sb = rect(1, 1.0, 1.0, 2.0, 2.0)
        .cell("LinePattern", "0")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientDir", "0")
        .cell("FillGradientAngle", &angle.to_string());
    stops(sb, &[("#FF0000", 0.0), ("#0000FF", 1.0)])
}

fn stops(mut sb: ShapeBuilder, list: &[(&str, f64)]) -> ShapeBuilder {
    for (i, (color, pos)) in list.iter().enumerate() {
        let row = RowKey::Ix(i as u32);
        sb = sb
            .row_cell("FillGradient", None, row.clone(), "GradientStopColor", color)
            .row_cell("FillGradient", None, row.clone(), "GradientStopColorTrans", "0")
            .row_cell("FillGradient", None, row, "GradientStopPosition", &pos.to_string());
    }
    sb
}

/// Whether the pixel is nearer red than blue, by a margin.
fn reddish(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(x, y);
    i32::from(p[0]) > i32::from(p[2]) + 100
}

fn bluish(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(x, y);
    i32::from(p[2]) > i32::from(p[0]) + 100
}

#[test]
fn a_gradient_angle_runs_clockwise_so_ninety_degrees_puts_the_first_stop_at_the_top() {
    // Low confidence: the angle grows clockwise as seen on the page. Counterclockwise would put red at the bottom.
    let half_turn = std::f64::consts::PI;
    let ninety = draw(&one_page(vec![gradient(half_turn / 2.0)]));
    assert!(reddish(&ninety, 2.0, 2.9) && bluish(&ninety, 2.0, 1.1), "90 degrees: red at the top, blue below");
    let zero = draw(&one_page(vec![gradient(0.0)]));
    assert!(reddish(&zero, 1.1, 2.0) && bluish(&zero, 2.9, 2.0), "0 degrees: red at the left, where both senses agree");
    let one_eighty = draw(&one_page(vec![gradient(half_turn)]));
    assert!(reddish(&one_eighty, 2.9, 2.0) && bluish(&one_eighty, 1.1, 2.0), "180 degrees: red at the right");
    let two_seventy = draw(&one_page(vec![gradient(1.5 * half_turn)]));
    assert!(reddish(&two_seventy, 2.0, 1.1) && bluish(&two_seventy, 2.0, 2.9), "270 degrees: red at the bottom");
}

#[test]
fn a_gradient_goes_through_its_stops_in_position_order_and_holds_the_end_colours() {
    // Three stops, the middle one listed last: they are sorted by position. Green sits in the middle.
    let sb = stops(
        rect(1, 1.0, 1.0, 2.0, 2.0).cell("LinePattern", "0").cell("FillGradientEnabled", "1").cell("FillGradientAngle", "0"),
        &[("#FF0000", 0.0), ("#0000FF", 1.0), ("#00FF00", 0.5)],
    );
    let pic = draw(&one_page(vec![sb]));
    assert!(pic.is(2.0, 2.0, (0, 255, 0), 40), "the middle is the middle stop, got {:?}", pic.at(2.0, 2.0));
    assert!(reddish(&pic, 1.02, 2.0) && bluish(&pic, 2.98, 2.0));
}

#[test]
fn a_gradient_that_is_not_enabled_paints_the_fill_colour_whatever_its_rows_say() {
    let sb = gradient(0.0).cell("FillGradientEnabled", "0").cell("FillForegnd", "#00FF00");
    let pic = draw(&one_page(vec![sb]));
    assert!(pic.is(1.2, 2.0, (0, 255, 0), 6) && pic.is(2.8, 2.0, (0, 255, 0), 6));
}

#[test]
fn a_gradient_paints_over_the_pattern_number() {
    // With the gradient on, pattern 1 does not decide: the gradient paints.
    let pic = draw(&one_page(vec![gradient(0.0).cell("FillPattern", "1").cell("FillForegnd", "#00FF00")]));
    assert!(reddish(&pic, 1.1, 2.0));
}

#[test]
fn a_legacy_gradient_pattern_number_paints_foreground_to_background() {
    // Pattern 28 is the foreground at the top edge fading down, and the stops are the two fill colours.
    let sb =
        rect(1, 1.0, 1.0, 2.0, 2.0).cell("LinePattern", "0").cell("FillPattern", "28").cell("FillForegnd", "#FF0000").cell("FillBkgnd", "#0000FF");
    let pic = draw(&one_page(vec![sb]));
    assert!(reddish(&pic, 2.0, 2.9) && bluish(&pic, 2.0, 1.1));
    let left =
        rect(1, 1.0, 1.0, 2.0, 2.0).cell("LinePattern", "0").cell("FillPattern", "25").cell("FillForegnd", "#FF0000").cell("FillBkgnd", "#0000FF");
    let pic = draw(&one_page(vec![left]));
    assert!(reddish(&pic, 1.1, 2.0) && bluish(&pic, 2.9, 2.0), "25: the foreground at the left edge");
}

#[test]
fn a_radial_gradient_has_its_first_stop_at_its_origin() {
    // Direction 3 is the centre; direction 2 the bottom-left corner.
    let centre = gradient(0.0).cell("FillGradientDir", "3");
    let pic = draw(&one_page(vec![centre]));
    assert!(reddish(&pic, 2.0, 2.0) && bluish(&pic, 1.05, 1.05), "red at the centre, blue at the corner");
    let corner = gradient(0.0).cell("FillGradientDir", "2");
    let pic = draw(&one_page(vec![corner]));
    assert!(reddish(&pic, 1.1, 1.1) && bluish(&pic, 2.9, 2.9), "red at the bottom left");
}

#[test]
fn a_rectangular_gradient_has_square_bands_from_its_origin() {
    // Direction 10 is the centre: the colour depends on the larger of the horizontal and vertical distances, so (2.9, 2.0) and (2.0, 2.9)
    // are alike and both far from (2.9, 2.9) only by a corner.
    let pic = draw(&one_page(vec![gradient(0.0).cell("FillGradientDir", "10")]));
    let a = pic.at(2.8, 2.0);
    let b = pic.at(2.0, 2.8);
    assert!((i32::from(a[0]) - i32::from(b[0])).abs() < 24, "{a:?} {b:?}");
    assert!(reddish(&pic, 2.0, 2.0) && bluish(&pic, 2.95, 2.0));
}

#[test]
fn a_gradient_follows_the_shape_when_it_turns_and_the_page_when_it_does_not() {
    // With RotateGradientWithShape 1 the frame is the shape's own, so turning the shape a quarter turn carries red from the left
    // edge of the shape to its bottom (counterclockwise). With 0 the frame is the page's and red stays on the left.
    let turned = |rotate: &str| {
        let sb = gradient(0.0)
            .cell("RotateGradientWithShape", rotate)
            .cell("PinX", "2")
            .cell("PinY", "2")
            .cell("LocPinX", "1")
            .cell("LocPinY", "1")
            .cell("Angle", &std::f64::consts::FRAC_PI_2.to_string());
        draw(&one_page(vec![sb]))
    };
    let follows = turned("1");
    assert!(reddish(&follows, 2.0, 1.1) && bluish(&follows, 2.0, 2.9), "the left edge of the shape is now at the bottom");
    let page = turned("0");
    assert!(reddish(&page, 1.1, 2.0) && bluish(&page, 2.9, 2.0), "the page's left is still red");
}

/// A gradient 4 inches wide with stops at `(colour, position text)` along x at angle 0.
fn gradient_along_x_4(list: &[(&str, &str)]) -> ShapeBuilder {
    let mut sb = rect(1, 0.0, 1.0, 4.0, 2.0)
        .cell("LinePattern", "0")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientDir", "0")
        .cell("FillGradientAngle", "0");
    for (i, (color, pos)) in list.iter().enumerate() {
        let row = RowKey::Ix(i as u32);
        sb = sb.row_cell("FillGradient", None, row.clone(), "GradientStopColor", color).row_cell(
            "FillGradient",
            None,
            row,
            "GradientStopPosition",
            pos,
        );
    }
    sb
}

#[test]
fn a_gradient_stop_that_is_not_a_finite_number_reads_as_zero_and_is_held_to_one() {
    // A position that is not a finite number reads as 0, after earlier row 0 by the stable sort; then every position is held to 0 to 1.
    for pos in ["NaN", "1E999", "-0.5"] {
        let pic = draw(&one_page(vec![gradient_along_x_4(&[("#FF0000", "0"), ("#00FF00", pos), ("#0000FF", "1")])]));
        assert!(pic.is(0.02, 2.0, (0, 255, 0), 12), "{pos}: nearly green just inside the left edge: {:?}", pic.at(0.02, 2.0));
        assert!(pic.is(2.0, 2.0, (0, 127, 127), 12), "{pos}: green to blue in the middle: {:?}", pic.at(2.0, 2.0));
        assert!(pic.is(3.98, 2.0, (0, 0, 255), 12), "{pos}: blue at the right edge: {:?}", pic.at(3.98, 2.0));
    }
    let high = draw(&one_page(vec![gradient_along_x_4(&[("#FF0000", "0"), ("#00FF00", "1.5"), ("#0000FF", "1")])]));
    assert!(high.is(0.02, 2.0, (255, 0, 0), 12), "1.5: red at the left edge: {:?}", high.at(0.02, 2.0));
    assert!(high.is(3.98, 2.0, (0, 255, 0), 12), "1.5: row 1 held at 1 and before row 2: {:?}", high.at(3.98, 2.0));
}

/// A 2 by 1 inch box at (1, 1) with a linear gradient at 45 degrees from black to `#C80064` (the box and stops).
fn unit_box_gradient() -> ShapeBuilder {
    stops(
        rect(1, 1.0, 1.0, 2.0, 1.0)
            .cell("LinePattern", "0")
            .cell("FillGradientEnabled", "1")
            .cell("FillGradientAngle", &std::f64::consts::FRAC_PI_4.to_string()),
        &[("#000000", 0.0), ("#C80064", 1.0)],
    )
}

/// Whether the pixel is within `tol` of the colour `t` of the way from black to `#C80064`.
fn at_t(pic: &Pic, x: f64, y: f64, t: f64, tol: f64) -> bool {
    let p = pic.at(x, y);
    (f64::from(p[0]) - 200.0 * t).abs() <= tol && f64::from(p[1]) <= tol && (f64::from(p[2]) - 100.0 * t).abs() <= tol
}

#[test]
fn grad_v5_a_gradient_at_an_angle_stretches_with_a_box_that_is_not_square() {
    // The layout is the unit square's, stretched to the box. The pixel just inside the middle of the top edge is at t 0.15, the one just inside
    // the middle of the bottom edge at 0.85, and the top-left corner holds the first stop. A layout square to the angle on the page gives 0.34 and 0.66.
    let pic = draw(&one_page(vec![unit_box_gradient()]));
    assert!(at_t(&pic, 2.005, 1.995, 0.151, 5.0), "middle of the top edge: {:?}", pic.at(2.005, 1.995));
    assert!(at_t(&pic, 2.005, 1.005, 0.849, 5.0), "middle of the bottom edge: {:?}", pic.at(2.005, 1.005));
    assert!(at_t(&pic, 1.005, 1.995, 0.0, 1.0), "the top-left corner is the first stop: {:?}", pic.at(1.005, 1.995));
}

#[test]
fn a_line_gradient_is_laid_out_in_the_unit_box_too() {
    // The same layout for the stroke's gradient (the same layouts), over the box of the stroked path.
    let sb = rect(1, 1.0, 1.0, 2.0, 1.0)
        .cell("FillPattern", "0")
        .cell("LineWeight", "0.1")
        .cell("LineGradientEnabled", "1")
        .cell("LineGradientAngle", &std::f64::consts::FRAC_PI_4.to_string())
        .row_cell("LineGradient", None, RowKey::Ix(0), "GradientStopColor", "#000000")
        .row_cell("LineGradient", None, RowKey::Ix(0), "GradientStopPosition", "0")
        .row_cell("LineGradient", None, RowKey::Ix(1), "GradientStopColor", "#C80064")
        .row_cell("LineGradient", None, RowKey::Ix(1), "GradientStopPosition", "1");
    let pic = draw(&one_page(vec![sb]));
    assert!(at_t(&pic, 2.005, 2.005, 0.145, 5.0), "middle of the top edge: {:?}", pic.at(2.005, 2.005));
    assert!(at_t(&pic, 2.005, 0.995, 0.855, 5.0), "middle of the bottom edge: {:?}", pic.at(2.005, 0.995));
}

#[test]
fn a_hatch_paints_marks_over_a_ground() {
    // Pattern 6 is spaced horizontal lines; the marks are the foreground and what lies between them the background.
    let sb =
        rect(1, 1.0, 1.0, 2.0, 2.0).cell("LinePattern", "0").cell("FillPattern", "6").cell("FillForegnd", "#FF0000").cell("FillBkgnd", "#0000FF");
    let pic = draw(&one_page(vec![sb]));
    let column: Vec<[u8; 4]> = (0..200).map(|i| pic.at(2.0, 1.0 + f64::from(i) * 0.01 + 0.005)).collect();
    assert!(column.iter().any(|p| i32::from(p[0]) > i32::from(p[2]) + 40), "foreground marks");
    assert!(column.iter().any(|p| i32::from(p[2]) > i32::from(p[0]) + 100), "background between them");
}

#[test]
fn a_transparent_fill_lets_what_is_behind_show_through() {
    let back = rect(1, 1.0, 1.0, 2.0, 2.0).cell("FillForegnd", "#0000FF");
    let front = rect(2, 1.5, 1.5, 2.0, 2.0).cell("FillForegnd", "#FF0000").cell("FillForegndTrans", "0.5");
    let pic = draw(&one_page(vec![back, front]));
    let p = pic.at(2.0, 2.0);
    assert!(p[0] > 100 && p[2] > 100, "half red over blue: {p:?}");
}

#[test]
fn a_fill_pattern_outside_the_table_paints_the_foreground_and_says_so() {
    // A fraction, or a number the lists have no row for, paints solid foreground (for any number but 0), with the cell kept and a warning. A fraction was rounded to the
    // number beside it: 2.5 drew as the hatch 3, 0.4 as 0 (no fill at all) and 40.6 as the gradient 41.
    for text in ["2.5", "0.4", "24.5", "40.6", "41", "100", "-1"] {
        let sb = rect(1, 1.0, 1.0, 2.0, 2.0)
            .cell("LinePattern", "0")
            .cell("FillPattern", text)
            .cell("FillForegnd", "#FF0000")
            .cell("FillBkgnd", "#0000FF");
        let pic = draw(&one_page(vec![sb]));
        for (x, y) in [(1.2, 1.2), (2.0, 2.0), (2.8, 1.5), (1.5, 2.8)] {
            assert!(pic.is_red(x, y), "{text}: solid foreground at ({x}, {y}), got {:?}", pic.at(x, y));
        }
        assert!(pic.r.skipped.iter().any(|s| s.kind == diacraft_render::SkipKind::PatternOutsideTable), "{text}: said so, got {:?}", pic.r.skipped);
    }
    // The table's own numbers say nothing of it: 1 is solid, 6 a hatch, 40 a gradient, 254 the custom pattern; 0 paints nothing.
    for text in ["0", "1", "6", "40"] {
        let sb = rect(1, 1.0, 1.0, 2.0, 2.0)
            .cell("LinePattern", "0")
            .cell("FillPattern", text)
            .cell("FillForegnd", "#FF0000")
            .cell("FillBkgnd", "#0000FF");
        let pic = draw(&one_page(vec![sb]));
        assert!(pic.r.skipped.iter().all(|s| s.kind != diacraft_render::SkipKind::PatternOutsideTable), "{text}: {:?}", pic.r.skipped);
    }
}

/// The mean of the red channel over the middle row of pixels of `pic`, 0 to 255.
fn mean_red_of_middle_row(pic: &Pic) -> f64 {
    let (w, h) = (pic.r.width as usize, pic.r.height as usize);
    let row = h / 2;
    let sum: u64 = (0..w).map(|x| u64::from(pic.r.rgba_premul[(row * w + x) * 4])).sum();
    sum as f64 / w as f64
}

#[test]
fn a_hatch_too_wide_for_its_count_of_lines_still_darkens_its_fill() {
    // Pattern 7 is a vertical line every 6 points (a twelfth of an inch). A fill 300 inches wide has 3,601 of them and shows them; one 400 inches
    // wide would have 4,801, past the 4,096 a hatch draws, and its fill must not come out as the plain ground with only "fill pattern 7" said of it.
    let hatched = |width: f64| {
        let sb = rect(1, 0.0, 0.0, width, 2.0)
            .cell("LinePattern", "0")
            .cell("FillPattern", "7")
            .cell("FillForegnd", "#000000")
            .cell("FillBkgnd", "#FFFFFF");
        let doc = base().page(1, page(width, 2.0).shape(sb)).build();
        let mut renderer = diacraft_render::Renderer::new();
        renderer.set_limits(diacraft_render::Limits::unlimited_time());
        let view = diacraft_render::View::fit_page(&doc, 1, 40.0).expect("the page has a size");
        let r = renderer.render(&doc, 1, &view);
        let page_h = f64::from(view.height) / 40.0;
        Pic { r, ppi: 40.0, page_h }
    };
    let narrow = hatched(300.0);
    assert!(mean_red_of_middle_row(&narrow) < 250.0, "300 inches: the lines darken the fill, {}", mean_red_of_middle_row(&narrow));
    let wide = hatched(400.0);
    assert!(
        mean_red_of_middle_row(&wide) < 250.0,
        "400 inches: the fill is the plain ground, {}, and the frame said only {:?}",
        mean_red_of_middle_row(&wide),
        wide.r.skipped
    );
}

#[test]
fn a_hatch_within_the_cap_keeps_its_note_words_and_one_past_it_says_it_is_an_even_tint() {
    let within =
        rect(1, 0.0, 0.0, 2.0, 2.0).cell("LinePattern", "0").cell("FillPattern", "7").cell("FillForegnd", "#000000").cell("FillBkgnd", "#FFFFFF");
    let pic = draw(&one_page(vec![within]));
    let notes: Vec<&diacraft_render::Skipped> = pic.r.skipped.iter().filter(|s| s.kind == diacraft_render::SkipKind::PatternApproximate).collect();
    assert_eq!(notes.len(), 1, "{:?}", pic.r.skipped);
    assert_eq!(notes[0].count, 1);
    assert_eq!(notes[0].first, "shape 1: fill pattern 7");

    let past =
        rect(1, 0.0, 0.0, 400.0, 2.0).cell("LinePattern", "0").cell("FillPattern", "7").cell("FillForegnd", "#000000").cell("FillBkgnd", "#FFFFFF");
    let doc = base().page(1, page(400.0, 2.0).shape(past)).build();
    let mut renderer = diacraft_render::Renderer::new();
    renderer.set_limits(diacraft_render::Limits::unlimited_time());
    let view = diacraft_render::View::fit_page(&doc, 1, 40.0).expect("the page has a size");
    let r = renderer.render(&doc, 1, &view);
    let notes: Vec<&diacraft_render::Skipped> = r.skipped.iter().filter(|s| s.kind == diacraft_render::SkipKind::PatternApproximate).collect();
    assert_eq!(notes.len(), 1, "{:?}", r.skipped);
    assert_eq!(notes[0].count, 1);
    assert_eq!(notes[0].first, "shape 1: fill pattern 7 drawn as an even tint (too many lines in view)");
}
