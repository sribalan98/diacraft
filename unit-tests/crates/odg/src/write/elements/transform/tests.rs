use super::*;

#[test]
fn terms_are_found_where_they_lie() {
    let text = " rotate (0.5) ,translate(1cm 2cm)  scale( 2 )";
    let terms = parse_terms(text).unwrap();
    let shown: Vec<(&str, Vec<&str>, &str)> =
        terms.iter().map(|t| (t.name.as_str(), t.args.iter().map(|&(a, b)| &text[a..b]).collect(), &text[t.whole.0..t.whole.1])).collect();
    assert_eq!(
        shown,
        [("rotate", vec!["0.5"], "rotate (0.5)"), ("translate", vec!["1cm", "2cm"], "translate(1cm 2cm)"), ("scale", vec!["2"], "scale( 2 )")]
    );
    assert!(parse_terms("").unwrap().is_empty());
}

#[test]
fn a_list_the_reader_cannot_read_is_none() {
    for bad in [
        "rotate",
        "rotate (",
        "rotate ()",
        "rotate (1 2)",
        "rotate (1cm)",
        "translate ()",
        "scale (1 2 3)",
        "skewX ()",
        "matrix (1 2 3 4 5cm)",
        "spin (1)",
        "rotate (nan)",
        "rotate (1) x",
    ] {
        assert!(parse_terms(bad).is_none(), "{bad}");
    }
    // A translation's coordinate with no unit is hundredths of a millimetre, as LibreOffice 26.8.2.2 reads it: a list the reader reads.
    for plain in ["translate (1)", "translate (1cm 2)", "matrix (1 2 3 4 5 6)", "matrix (0.5 -0.8 0.8 0.5 0 0)", "translate (-12.5 .5)"] {
        assert!(parse_terms(plain).is_some(), "{plain}");
    }
    for still_bad in ["translate (1e3)", "translate (+1)", "matrix (1 0 0 1 1e3 0)", "translate (1 cm)"] {
        assert!(parse_terms(still_bad).is_none(), "{still_bad}");
    }
    assert!(parse_terms(&"rotate (1) ".repeat(64)).is_some());
    assert!(parse_terms(&"rotate (1) ".repeat(65)).is_none());
}

#[test]
fn each_term_is_read_with_the_arguments_the_reader_asks_of_it_and_a_map_that_overflows_is_no_list() {
    // Arguments: both of a two-argument scale, six of a matrix, each a number or a length as the reader asks.
    for good in ["scale (2 3)", "scale (2)", "matrix (1 0 0 1 5cm 3cm)", "skewY (0.1)", "translate (1cm)", "translate (1cm 2cm)"] {
        assert!(parse_terms(good).is_some(), "{good}");
    }
    for bad in [
        "scale (2 x)",
        "scale (x 2)",
        "scale (x)",
        "matrix (1 0 0 1 x 3cm)",
        "matrix (1 0 0 1 5cm y)",
        "matrix (x 0 0 1 5cm 3cm)",
        "matrix (1 0 0 x 5cm 3cm)",
        "matrix (1 0 0 1 x y)",
        "matrix (1 0 0 1 5cm)",
        "matrix (1 0 0 1 5cm 3cm 1)",
        "translate (1cm 2cm 3cm)",
        "skewY (1 2)",
        "skewY (x)",
        "translate (x)",
        "translate (1cm x)",
        "translate (x 1cm)",
    ] {
        assert!(parse_terms(bad).is_none(), "{bad}");
    }
    // The reader refuses a list whose composed map is not finite: a product that overflows, in any of the six places.
    for overflow in [
        "scale (1e200) scale (1e200)",
        "scale (1e200 1) scale (1e200 1)",
        "scale (1 1e200) scale (1 1e200)",
        "translate (10000000000in 0in) scale (1e300 1e300)",
        "translate (0in 10000000000in) scale (1e300 1e300)",
        "matrix (1e200 0 0 1 0cm 0cm) matrix (1e200 0 0 1 0cm 0cm)",
        "matrix (0 1e200 1e200 0 0cm 0cm) matrix (0 1e200 1e200 0 0cm 0cm)",
        "matrix (1 0 0 1e200 0cm 0cm) matrix (1 0 0 1e200 0cm 0cm)",
        "matrix (1 0 0 1 10000000000in 0in) matrix (1e300 0 0 1e300 0cm 0cm)",
        "matrix (1 0 0 1 0in 10000000000in) matrix (1e300 0 0 1e300 0cm 0cm)",
    ] {
        assert!(parse_terms(overflow).is_none(), "{overflow}");
    }
    for fine in ["scale (1e100) scale (1e100)", "rotate (1e300) scale (1e150 1e150)", "translate (1000in 1000in) translate (1000in 1000in)"] {
        assert!(parse_terms(fine).is_some(), "{fine}");
    }
}

#[test]
fn the_last_translation_moves_and_nothing_else_does() {
    let cm = |n: f64| n / 2.54;
    // The shear and the turn stay as written.
    assert_eq!(
        translated("skewX (0.2) rotate (0.3) translate (5cm 4cm)", cm(1.0), 0.0, LenUnit::Cm).as_deref(),
        Some("skewX (0.2) rotate (0.3) translate (6cm 4cm)")
    );
    // Each coordinate in its own unit; a single coordinate gains its pair.
    assert_eq!(translated("translate (1in 25.4mm)", 1.0, 1.0, LenUnit::Cm).as_deref(), Some("translate (2in 50.8mm)"));
    assert_eq!(translated("translate (1cm)", cm(1.0), cm(2.0), LenUnit::Cm).as_deref(), Some("translate (2cm 2cm)"));
    // A matrix's e and f.
    assert_eq!(translated("matrix (1 0 0 1 1cm 2cm)", cm(1.0), cm(1.0), LenUnit::Cm).as_deref(), Some("matrix (1 0 0 1 2cm 3cm)"));
    // No translation last: one is added, in the page's unit; and the same for an empty list.
    assert_eq!(translated("rotate (0.5)", cm(1.0), 0.0, LenUnit::Cm).as_deref(), Some("rotate (0.5) translate (1cm 0cm)"));
    assert_eq!(translated("", cm(1.0), 0.0, LenUnit::Mm).as_deref(), Some("translate (10mm 0mm)"));
    assert_eq!(translated("rotate (", 1.0, 1.0, LenUnit::Cm), None);
    // A plain number (hundredths of a millimetre) moves and stays a plain number; a coordinate with a unit beside it keeps its unit.
    assert_eq!(translated("matrix (1 0 0 1 2000 3000)", cm(1.0), cm(-0.5), LenUnit::Cm).as_deref(), Some("matrix (1 0 0 1 3000 2500)"));
    assert_eq!(translated("matrix (1 0 0 1 2cm 3000)", cm(1.0), cm(1.0), LenUnit::Cm).as_deref(), Some("matrix (1 0 0 1 3cm 4000)"));
    assert_eq!(translated("translate (2000)", 0.0, cm(1.5), LenUnit::Cm).as_deref(), Some("translate (2000 1500)"));
    assert_eq!(translated("matrix (0.5 -0.8 0.8 0.5 0 0)", cm(0.25), 0.0, LenUnit::Cm).as_deref(), Some("matrix (0.5 -0.8 0.8 0.5 250 0)"));
}

/// The list of a flipped and turned frame is read as the turn written and as a flip, and its size and place are the frame's.
#[test]
fn a_flipped_and_turned_shape_is_read_as_the_turn_written_and_a_flip() {
    let (w, h) = (6.0 / 2.54, 3.0 / 2.54);
    for angle in [0.0_f64, 0.5235987755982988, -1.2, 3.0] {
        let (s, c) = angle.sin_cos();
        // The frame's centre taken through the flip and the turn, as the writer places it, and the place wanted for it.
        let (hx, hy) = (w / 2.0 * c - h / 2.0 * s, -w / 2.0 * s - h / 2.0 * c);
        let centre = (7.0 / 2.54, 9.0 / 2.54);
        let text = turned_flipped(angle, centre.0 - hx, centre.1 - hy, LenUnit::Cm).unwrap();
        assert!(text.starts_with("scale (1 -1) rotate ("), "{text}");
        let read = crate::read::frame_read(0.0, 0.0, w, h, Some(&text)).unwrap();
        assert!(read.flipped && !read.sheared, "{angle}: {read:?}");
        assert!((read.angle - angle).abs() < 1e-9, "{angle}: {read:?}");
        assert!((read.size.0 - w).abs() < 1e-9 && (read.size.1 - h).abs() < 1e-9, "{angle}: {read:?}");
        // The list gives its length in a unit the writer rounds: the centre is where it was put within a ten-thousandth of an inch.
        assert!((read.centre.0 - centre.0).abs() < 1e-4 && (read.centre.1 - centre.1).abs() < 1e-4, "{angle}: {read:?}");
    }
    assert_eq!(turned_flipped(f64::NAN, 1.0, 1.0, LenUnit::Cm), None);
}

#[test]
fn a_turned_shape_is_written_in_libreoffices_form() {
    assert_eq!(turned(0.5235987755982988, 5.0 / 2.54, 10.0 / 2.54, LenUnit::Cm).as_deref(), Some("rotate (0.5235987755982988) translate (5cm 10cm)"));
    assert_eq!(turned(f64::NAN, 1.0, 1.0, LenUnit::Cm), None);
    assert!(has_more_than_a_turn(&parse_terms("skewX (1) translate (1cm 1cm)").unwrap()));
    assert!(!has_more_than_a_turn(&parse_terms("rotate (1) translate (1cm 1cm)").unwrap()));
}

#[test]
fn a_list_flips_the_frame_when_its_determinant_is_negative() {
    let flips = |text: &str| flips_the_frame(text, &parse_terms(text).unwrap());
    for flipping in [
        "scale (1 -1)",
        "scale (-1 1) translate (1cm 1cm)",
        "matrix (1 0 0 -1 0cm 0cm)",
        "matrix (0 1 1 0 0cm 0cm)",
        "matrix (1 2 3 1 0cm 0cm)",
        "matrix (-2 1 1 1 0cm 0cm)",
        "matrix (4 1 3 0.5 0cm 0cm)",
        "rotate (0.3) scale (2 -2)",
        "scale (-1 1) scale (1 -1) scale (1 -1)",
        "scale (1 -1) matrix (1 0 0 1 2cm 2cm) scale (-1 1) scale (1 -1)",
    ] {
        assert!(flips(flipping), "{flipping}");
    }
    for turning in [
        "rotate (0.5) translate (1cm 2cm)",
        "scale (-1)",
        "scale (2 3)",
        "scale (-1 -1)",
        "scale (0 1)",
        "scale (1 0)",
        "scale (-1 0)",
        "skewX (0.2)",
        "matrix (1 0 0 1 3cm 2cm)",
        "matrix (0 1 -1 0 0cm 0cm)",
        "matrix (2 1 1 1 0cm 0cm)",
        "matrix (1 10 0.1 2 0cm 0cm)",
        "matrix (0.5 1 1 4 0cm 0cm)",
        "matrix (1 1 1 1 0cm 0cm)",
        "scale (1 -1) scale (1 -1)",
        "scale (-1 1) matrix (1 0 0 -1 0cm 0cm)",
        "",
    ] {
        assert!(!flips(turning), "{turning}");
    }
}
