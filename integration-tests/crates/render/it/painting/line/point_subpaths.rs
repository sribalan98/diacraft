//! A subpath whose segments have no length draws nothing, whatever the cap: a stroker that follows SVG would paint its caps as a dot.

use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// A line 3 inches long from (0.5, 2), 0.06 inch wide, with three subpaths that go nowhere half an inch above it, at x 1.5, 2.0 and 2.5: a line
/// to its own start, two such lines, and a path of one point that is closed.
fn dotted(cap: u32) -> ShapeBuilder {
    geometry_of(
        shape_at(1, 0.5, 2.0, 3.0, 1.0),
        vec![
            ("MoveTo", vec![("X", 0.0), ("Y", 0.0)]),
            ("LineTo", vec![("X", 3.0), ("Y", 0.0)]),
            ("MoveTo", vec![("X", 1.0), ("Y", 0.5)]),
            ("LineTo", vec![("X", 1.0), ("Y", 0.5)]),
            ("MoveTo", vec![("X", 1.5), ("Y", 0.5)]),
            ("LineTo", vec![("X", 1.5), ("Y", 0.5)]),
            ("LineTo", vec![("X", 1.5), ("Y", 0.5)]),
            ("MoveTo", vec![("X", 2.0), ("Y", 0.5)]),
            ("LineTo", vec![("X", 2.0), ("Y", 0.5)]),
            ("LineTo", vec![("X", 2.0), ("Y", 0.5)]),
        ],
    )
    .cell("FillPattern", "0")
    .cell("LineWeight", "0.06")
    .cell("LineColor", "#000000")
    .cell("LineCap", &cap.to_string())
}

#[test]
fn a_subpath_that_goes_nowhere_paints_no_dot() {
    for cap in [0, 2] {
        let pic = draw(&one_page(vec![dotted(cap)]));
        assert!(pic.is_dark(2.0, 2.0), "cap {cap}: the line itself is drawn");
        for x in [1.5, 2.0, 2.5] {
            assert!(pic.is_white(x, 2.5), "cap {cap}: a dot at {x}: {:?}", pic.at(x, 2.5));
        }
    }
}

#[test]
fn a_subpath_that_goes_nowhere_casts_no_glow() {
    let glowing = dotted(0).cell("GlowSize", "0.1").cell("GlowColor", "#FF0000").cell("GlowColorTrans", "0");
    let pic = draw(&one_page(vec![glowing]));
    assert!(!pic.is_white(2.0, 2.07), "the line itself glows: {:?}", pic.at(2.0, 2.07));
    // A glow lies only outside what casts it: 0.05 inch above each point is outside a cap's dot and inside its glow.
    for x in [1.5, 2.0, 2.5] {
        assert!(pic.is_white(x, 2.55), "a glow at {x}: {:?}", pic.at(x, 2.55));
    }
}
