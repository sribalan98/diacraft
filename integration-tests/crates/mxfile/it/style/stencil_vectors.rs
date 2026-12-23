//! The vectors of the inline stencils: S-R14 to S-R16 (and the read-back half of V24, DiaCraft's own stencils),
//! M-STENCIL (the `background` figure included), a stencil's `connections` and the read-back half of V28, and the budget of a hostile one.
//!
//! Every stencil is written here by hand from the specs and encoded by the tests' own encoder (S-R14's forward steps, the compressed page's).

use diacraft_mxfile::Read;
use diacraft_testkit::mxfile::{base64, deflate_raw, encode};

use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells, top, vtx, warning};
use crate::model::text_vectors::oracle;

const CONNECTED: &str = "<shape w=\"10\" h=\"10\"><connections><constraint x=\"0\" y=\"0.25\" perimeter=\"0\"/><constraint x=\"1\" y=\"0.75\" name=\"E\"/></connections><foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fill/></foreground></shape>";

/// A stencil to read: what it is, what its foreground holds and whether each section read has `NoFill` and `NoLine`.
type Panel = (&'static str, String, &'static [(bool, bool)]);

/// A vertex of `w` by `h` px at (0, 0) whose shape is the stencil of `xml`, with `more` of style behind it.
fn cell(id: &str, xml: &str, more: &str, w: f64, h: f64) -> String {
    vtx(id, "1", &format!("shape=stencil({});{more}", encode(xml)), 0.0, 0.0, w, h)
}

/// A read of one stencil cell of `w` by `h` px.
fn read_stencil(xml: &str, w: f64, h: f64) -> Read {
    read_cells(&cell("2", xml, "", w, h))
}

/// A stencil of 10 by 10 whose `foreground` holds `foreground`.
fn shape_of(foreground: &str) -> String {
    format!("<shape w=\"10\" h=\"10\"><foreground>{foreground}</foreground></shape>")
}

/// The cached values of every formula of a read are the evaluator's.
fn holds(read: &Read) {
    let (differed, unsupported) = oracle(&read.doc);
    assert!(differed.is_empty() && unsupported.is_empty(), "{differed:?} {unsupported:?}");
}

/// The sections of the only shape: whether each has `NoFill` and `NoLine`.
fn flags(read: &Read) -> Vec<(bool, bool)> {
    S(&only(read)).geo().iter().map(|g| (g.flag("NoFill"), g.flag("NoLine"))).collect()
}

/// The points of section `n` of the only shape, in draw.io's frame as shares of the box.
fn points(read: &Read, n: usize) -> Vec<(f64, f64)> {
    S(&only(read)).geo()[n].draw()
}

fn near(got: &[(f64, f64)], want: &[(f64, f64)], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g.0 - w.0).abs() < 1e-6 && (g.1 - w.1).abs() < 1e-6, "{what}: {got:?} against {want:?}");
    }
}

/// The stand-in's outline: the box, one section of five rows.
fn is_box(read: &Read, what: &str) {
    assert_eq!(flags(read), [(false, false)], "{what}");
    near(&points(read, 0), &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], what);
}

fn no_stub(read: &Read) {
    assert!(!read.report.warnings.contains_key("drawio_not_read_yet"), "{:?}", read.report.warnings.get("drawio_not_read_yet"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------------ V17

#[test]
fn v17_a_rect_stencil_is_a_filled_and_stroked_rectangle_over_the_top_half_of_the_cell() {
    let read = read_stencil(&shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"5\"/><fillstroke/>"), 100.0, 100.0);
    assert_eq!(flags(&read), [(false, false)]);
    assert_eq!(S(&only(&read)).geo()[0].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    near(&points(&read, 0), &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5), (0.0, 0.0)], "the top half");
    let shape = only(&read);
    let rows = S(&shape).geo()[0].rows();
    assert_eq!(
        (rows[2].formulas.get("X").map(String::as_str), rows[2].formulas.get("Y").map(String::as_str)),
        (Some("Width"), Some("Height*0.5")),
        "points are formulas of the box, so that a resize keeps the shape"
    );
    assert_eq!(warning(&read, "drawio_stencil_style_dropped").0, 0);
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0);
    no_stub(&read);
    holds(&read);
}

#[test]
fn v17_a_stencil_that_inflates_past_four_mebibytes_is_the_stand_in() {
    // Text that DEFLATE cannot squeeze, so that the cap that stops it is the size and not the ratio.
    let mut state = 12_345u32;
    let filler: String = (0..5 * (1 << 20))
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            char::from(b'a' + u8::try_from((state >> 16) % 26).unwrap_or(0))
        })
        .collect();
    let xml =
        format!("<shape w=\"10\" h=\"10\"><!--{filler}--><foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"5\"/><fillstroke/></foreground></shape>");
    let read = read_cells(&format!("{}{}", cell("2", &xml, "", 100.0, 100.0), vtx("3", "1", "", 200.0, 0.0, 10.0, 10.0)));
    assert_eq!(warning(&read, "drawio_stencil_too_large").0, 1);
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0);
    assert_eq!(top(&read).len(), 2, "the page is open and the other cell is read");
    let first = &top(&read)[0];
    let s = S(first);
    assert_eq!(s.geo().len(), 1, "the box");
    near(&s.geo()[0].draw(), &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], "the stand-in");
    assert!(!s.user().contains_key("drawio_shape"), "a truncated stencil text is no shape name to write back");
    no_stub(&read);
}

#[test]
fn a_stencil_bomb_past_the_ratio_is_the_stand_in_too_and_not_the_refusal_of_the_open() {
    let xml = format!("<shape><!--{}--></shape>", "a".repeat(5 * (1 << 20)));
    let read = read_stencil(&xml, 50.0, 50.0);
    assert_eq!(warning(&read, "drawio_stencil_too_large").0, 1);
    is_box(&read, "a bomb");
}

#[test]
fn a_stencil_under_four_mebibytes_of_xml_whose_encoded_text_is_larger_is_read() {
    // 1.8 MiB of spaces is `%20` three times over: 5.4 MiB once inflated, and under the 4 MiB budget of the XML (S-R16 counts the decoded XML).
    let xml = format!(
        "<shape w=\"10\" h=\"10\"><!--{}--><foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><stroke/></foreground></shape>",
        " x".repeat(9 * (1 << 17))
    );
    let read = read_stencil(&xml, 100.0, 100.0);
    assert_eq!(warning(&read, "drawio_stencil_too_large").0, 0);
    assert_eq!(flags(&read), [(true, false)]);
}

#[test]
fn a_stencil_of_more_than_a_hundred_thousand_elements_is_the_stand_in() {
    let many = "<line x=\"1\" y=\"1\"/>".repeat(100_001);
    let read = read_stencil(&shape_of(&format!("<path><move/>{many}</path><fill/>")), 100.0, 100.0);
    assert_eq!(warning(&read, "drawio_stencil_too_large").0, 1);
    is_box(&read, "too many elements");
    // Exactly the cap is read: shape, foreground, path, fill, a move and 99,995 lines.
    let at = "<line x=\"1\" y=\"1\"/>".repeat(99_995);
    let read = read_stencil(&shape_of(&format!("<path><move/>{at}</path><fill/>")), 100.0, 100.0);
    assert_eq!(warning(&read, "drawio_stencil_too_large").0, 0);
    assert_eq!(S(&only(&read)).geo()[0].rows().len(), 99_996, "the move and the lines");
}

#[test]
fn a_stencil_that_would_pass_the_models_caps_is_the_stand_in_and_the_page_opens() {
    // 10,000 figures are 10,000 sections, more than a sheet holds.
    let figures = "<rect x=\"0\" y=\"0\" w=\"1\" h=\"1\"/><fill/>".repeat(10_000);
    let read = read_stencil(&shape_of(&figures), 100.0, 100.0);
    assert_eq!(warning(&read, "drawio_stencil_too_large").0, 1);
    is_box(&read, "too many sections");
    // 80,001 arcs, each counted for four rows, are past the 320,000 rows a section holds.
    let arcs = "<arc/>".repeat(80_001);
    let read = read_stencil(&shape_of(&format!("<path><move/>{arcs}</path><stroke/>")), 100.0, 100.0);
    assert_eq!(warning(&read, "drawio_stencil_too_large").0, 1);
    is_box(&read, "too many rows");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------- failing steps

#[test]
fn a_stencil_that_fails_a_step_is_the_stand_in_and_the_page_stays_open() {
    let broken = [
        ("Base64", "shape=stencil(@@@@)".to_owned()),
        ("DEFLATE", "shape=stencil(AAAA)".to_owned()),
        ("XML", format!("shape=stencil({})", encode("<shape><foreground></shape>"))),
        ("root", format!("shape=stencil({})", encode("<mxGraphModel/>"))),
        ("empty", "shape=stencil()".to_owned()),
        ("URI", format!("shape=stencil({})", base64(&deflate_raw(b"%G", 9)))),
        ("no size", format!("shape=stencil({})", encode("<shape w=\"0\" h=\"10\"/>"))),
    ];
    for (what, style) in broken {
        let read = read_cells(&format!("{}{}", vtx("2", "1", &style, 0.0, 0.0, 100.0, 100.0), vtx("3", "1", "", 200.0, 0.0, 10.0, 10.0)));
        assert_eq!(top(&read).len(), 2, "{what}: the page is open");
        let (count, cases) = warning(&read, "drawio_shape_approximated");
        assert_eq!(count, 1, "{what}");
        assert!(cases.iter().any(|c| c.starts_with("stencil ")), "{what}: {cases:?}");
        assert_eq!(warning(&read, "drawio_stencil_too_large").0, 0, "{what}");
        assert_eq!(S(&top(&read)[0]).geo().len(), 1, "{what}: the box");
        no_stub(&read);
    }
}

#[test]
fn a_stencil_with_a_document_type_refuses_the_open_as_a_page_with_one_does() {
    let xml = "<!DOCTYPE shape [<!ENTITY a \"b\">]><shape/>";
    let file = crate::model::mapping_vectors::shapes_model::model("pageWidth=\"850\" pageHeight=\"1100\"", &cell("2", xml, "", 10.0, 10.0));
    let error = diacraft_mxfile::read(file.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap_err();
    assert_eq!(error.class, "drawio_entity_refused");
}

#[test]
fn an_inflated_stencil_that_was_never_uri_encoded_or_is_zlib_wrapped_is_read_as_a_compressed_page_is() {
    let xml = shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fill/>");
    for payload in [
        base64(&deflate_raw(xml.as_bytes(), 9)),
        base64(&diacraft_testkit::mxfile::deflate_zlib(diacraft_testkit::mxfile::uri_encode(&xml).as_bytes(), 9)),
    ] {
        let read = read_cells(&vtx("2", "1", &format!("shape=stencil({payload})"), 0.0, 0.0, 100.0, 100.0));
        assert_eq!(flags(&read), [(false, true)]);
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------- read back

#[test]
fn v24_read_back_the_two_parts_of_diacrafts_own_stencil() {
    let xml = "<shape name=\"DiaCraft\" w=\"100\" h=\"50\" aspect=\"variable\" strokewidth=\"inherit\"><background><path><move x=\"0\" y=\"50\"/><line x=\"50\" y=\"0\"/><curve x1=\"60\" y1=\"0\" x2=\"100\" y2=\"20\" x3=\"100\" y3=\"50\"/><close/></path></background><foreground><fillstroke/><path><move x=\"0\" y=\"25\"/><arc rx=\"50\" ry=\"25\" x-axis-rotation=\"0\" large-arc-flag=\"0\" sweep-flag=\"1\" x=\"100\" y=\"25\"/></path><stroke/></foreground></shape>";
    let read = read_stencil(xml, 100.0, 50.0);
    assert_eq!(flags(&read), [(false, false), (true, false)], "the first filled and lined, the second with NoFill 1");
    assert_eq!(S(&only(&read)).geo()[0].kinds(), ["MoveTo", "LineTo", "RelCubBezTo", "LineTo"], "move, line, the curve and the close");
    near(&points(&read, 0), &[(0.0, 1.0), (0.5, 0.0), (0.0, 1.0)], "the start, the line and the close back to the start");
    // The cubic of (60, 0), (100, 20) and (100, 50), as shares of the box, y up.
    let curve = &S(&only(&read)).geo()[0].rows()[2];
    for (name, share) in [("A", 0.6), ("B", 1.0), ("C", 1.0), ("D", 0.6), ("X", 1.0), ("Y", 0.0)] {
        close(curve.cells[name], share, name);
    }
    let shape = only(&read);
    assert_eq!(S(&shape).geo()[1].kinds(), ["MoveTo", "EllipticalArcTo"]);
    near(&points(&read, 1), &[(0.0, 0.5), (1.0, 0.5)], "the ends of the arc");
    let arc = &S(&shape).geo()[1].rows()[1];
    // Sweep 1 from the left end runs over the top: the point on the way is the top middle, (50, 0) px.
    close(arc.cells["A"], 0.5, "A");
    close(arc.cells["B"], 0.5, "B (the top of the box, 0.5 in up)");
    close(arc.cells["C"], 0.0, "C");
    close(arc.cells["D"], 2.0, "D: 50 by 25 px");
    assert!(arc.formulas["D"].contains("Width") && arc.formulas["D"].contains("Height"), "{:?}", arc.formulas);
    holds(&read);
}

#[test]
fn v24_with_the_first_part_stroked_only_there_is_no_background_and_two_sections() {
    let xml = "<shape name=\"DiaCraft\" w=\"100\" h=\"50\" aspect=\"variable\" strokewidth=\"inherit\"><foreground><path><move x=\"0\" y=\"50\"/><line x=\"50\" y=\"0\"/><close/></path><stroke/><path><move x=\"0\" y=\"25\"/><line x=\"100\" y=\"25\"/></path><stroke/></foreground></shape>";
    let read = read_stencil(xml, 100.0, 50.0);
    assert_eq!(flags(&read), [(true, false), (true, false)]);
}

#[test]
fn v28_read_back_the_house_and_the_line() {
    let xml = "<shape name=\"DiaCraft\" w=\"100\" h=\"100\" aspect=\"variable\" strokewidth=\"inherit\"><background><path><move x=\"50\" y=\"0\"/><line x=\"100\" y=\"40\"/><line x=\"100\" y=\"100\"/><line x=\"0\" y=\"100\"/><line x=\"0\" y=\"40\"/><close/></path></background><foreground><fillstroke/><path><move x=\"0\" y=\"50\"/><line x=\"100\" y=\"50\"/></path><stroke/></foreground></shape>";
    let read = read_stencil(xml, 100.0, 100.0);
    assert_eq!(flags(&read), [(false, false), (true, false)]);
    let shape = only(&read);
    let rows = S(&shape).geo()[0].rows();
    let want = [(0.5, 1.0), (1.0, 0.6), (1.0, 0.0), (0.0, 0.0), (0.0, 0.6), (0.5, 1.0)];
    assert_eq!(rows.len(), want.len());
    for (row, (x, y)) in rows.iter().zip(want) {
        assert!((row.cells["X"] - x).abs() < 0.01 && (row.cells["Y"] - y).abs() < 0.01, "{:?}", row.cells);
    }
    assert_eq!(S(&shape).geo()[0].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    near(&points(&read, 1), &[(0.0, 0.5), (1.0, 0.5)], "the line");
    no_stub(&read);
    holds(&read);
}

// ----------------------------------------------------------------------------------------------------------------------------------------------------------------- background

#[test]
fn a_background_figure_is_painted_by_the_first_paint_of_the_foreground_and_is_the_first_section() {
    let background = "<background><rect x=\"0\" y=\"0\" w=\"10\" h=\"5\"/></background>";
    let stencil = |fg: &str| format!("<shape w=\"10\" h=\"10\">{background}<foreground>{fg}</foreground></shape>");
    let read = read_stencil(&stencil("<fillstroke/><ellipse x=\"0\" y=\"5\" w=\"10\" h=\"5\"/><stroke/>"), 100.0, 100.0);
    assert_eq!(flags(&read), [(false, false), (true, false)]);
    near(&points(&read, 0)[2..3], &[(1.0, 0.5)], "the rect first");
    let read = read_stencil(&stencil("<stroke/>"), 100.0, 100.0);
    assert_eq!(flags(&read), [(true, false)], "the paint of the foreground is the background's");
    // A foreground that starts with no paint: the background figure is drawn with `fillstroke`.
    let read = read_stencil(&stencil("<ellipse x=\"0\" y=\"5\" w=\"10\" h=\"5\"/><stroke/>"), 100.0, 100.0);
    assert_eq!(flags(&read), [(false, false), (true, false)]);
    let read = read_stencil(&stencil(""), 100.0, 100.0);
    assert_eq!(flags(&read), [(false, false)]);
}

#[test]
fn a_figure_with_no_paint_after_it_draws_nothing() {
    let read = read_stencil(&shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"5\"/><ellipse x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fill/>"), 100.0, 100.0);
    assert_eq!(flags(&read), [(false, true)], "one section, the ellipse's");
    assert_eq!(S(&only(&read)).geo()[0].kinds(), ["Ellipse"]);
    // A stencil that draws nothing has no Geometry section, as draw.io draws nothing.
    let read = read_stencil("<shape w=\"10\" h=\"10\"/>", 100.0, 100.0);
    assert!(flags(&read).is_empty());
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0);
}

// --------------------------------------------------------------------------------------------------------------------------------------------------------------------- rows

#[test]
fn a_quad_is_one_quadratic_row_and_an_ellipse_is_an_ellipse_row() {
    let read = read_stencil(
        &shape_of(
            "<path><move x=\"0\" y=\"10\"/><quad x1=\"5\" y1=\"0\" x2=\"10\" y2=\"10\"/></path><stroke/><ellipse x=\"2\" y=\"2\" w=\"6\" h=\"4\"/><fillstroke/>",
        ),
        100.0,
        100.0,
    );
    assert_eq!(S(&only(&read)).geo()[0].kinds(), ["MoveTo", "RelQuadBezTo"]);
    let quad = &S(&only(&read)).geo()[0].rows()[1];
    for (name, share) in [("A", 0.5), ("B", 1.0), ("X", 1.0), ("Y", 0.0)] {
        close(quad.cells[name], share, name);
    }
    let shape = only(&read);
    let rows = S(&shape).geo()[1].rows();
    assert_eq!(rows.len(), 1);
    let c = &rows[0].cells;
    close(c["X"], 0.5, "centre x");
    close(c["Y"], 0.6, "centre y, up");
    close(c["A"], 0.8, "the right point");
    close(c["B"], 0.6, "the right point");
    close(c["C"], 0.5, "the top point");
    close(c["D"], 0.8, "the top point");
    holds(&read);
}

#[test]
fn a_roundrect_has_corners_of_the_arcsize_that_a_resize_keeps_round() {
    let read = read_stencil(&shape_of("<roundrect x=\"0\" y=\"0\" w=\"10\" h=\"10\" arcsize=\"20\"/><fillstroke/>"), 200.0, 100.0);
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 1);
    assert_eq!(
        g[0].kinds(),
        ["MoveTo", "LineTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo", "LineTo", "EllipticalArcTo"]
    );
    let rows = g[0].rows();
    // The radius is 20% of the shorter side: 0.2 in of a box 2 by 1 in.
    close(rows[0].cells["X"], 0.2, "the start, past the top-left corner");
    close(rows[0].cells["Y"], 1.0, "on the top");
    close(rows[1].cells["X"], 1.8, "up to the top-right corner");
    close(rows[2].cells["X"], 2.0, "the arc ends on the right side");
    close(rows[2].cells["Y"], 0.8, "0.2 below the top");
    close(rows[2].cells["D"], 1.0, "a circle");
    assert!(rows[0].formulas["X"].contains("MIN("), "{:?}", rows[0].formulas);
    holds(&read);
}

#[test]
fn an_arc_is_svgs_endpoint_form_with_radii_scaled_up_and_a_zero_radius_a_line() {
    let arc = |attrs: &str| shape_of(&format!("<path><move x=\"0\" y=\"5\"/><arc {attrs} x=\"10\" y=\"5\"/></path><stroke/>"));
    // Radii too small for the ends are scaled up: 1 by 1 to 5 by 5, so the way over is the top middle.
    let read = read_stencil(&arc("rx=\"1\" ry=\"1\" large-arc-flag=\"0\" sweep-flag=\"1\""), 100.0, 100.0);
    let shape = only(&read);
    let row = &S(&shape).geo()[0].rows()[1];
    close(row.cells["A"], 0.5, "A");
    close(row.cells["B"], 1.0, "B: the top of the box");
    close(row.cells["D"], 1.0, "D");
    // Sweep 0 runs under.
    let read = read_stencil(&arc("rx=\"5\" ry=\"5\" large-arc-flag=\"0\" sweep-flag=\"0\""), 100.0, 100.0);
    close(S(&only(&read)).geo()[0].rows()[1].cells["B"], 0.0, "B: the bottom of the box");
    // A zero radius is a line.
    let read = read_stencil(&arc("rx=\"0\" ry=\"5\""), 100.0, 100.0);
    assert_eq!(S(&only(&read)).geo()[0].kinds(), ["MoveTo", "LineTo"]);
    // The same two points: nothing is drawn.
    let read = read_stencil(&shape_of("<path><move x=\"0\" y=\"5\"/><arc rx=\"5\" ry=\"5\" x=\"0\" y=\"5\"/></path><stroke/>"), 100.0, 100.0);
    assert_eq!(S(&only(&read)).geo()[0].kinds(), ["MoveTo"]);
    holds(&read);
}

#[test]
fn a_nearly_whole_arc_is_cut_in_two_so_that_the_three_points_of_each_row_are_apart() {
    let xml =
        shape_of("<path><move x=\"5\" y=\"0\"/><arc rx=\"5\" ry=\"5\" large-arc-flag=\"1\" sweep-flag=\"1\" x=\"5.001\" y=\"0\"/></path><stroke/>");
    let read = read_stencil(&xml, 100.0, 100.0);
    assert_eq!(S(&only(&read)).geo()[0].kinds(), ["MoveTo", "EllipticalArcTo", "EllipticalArcTo"]);
    holds(&read);
}

#[test]
fn a_turned_arc_under_a_stretched_box_keeps_its_points() {
    let xml = shape_of(
        "<path><move x=\"1\" y=\"5\"/><arc rx=\"4\" ry=\"2\" x-axis-rotation=\"30\" large-arc-flag=\"0\" sweep-flag=\"1\" x=\"9\" y=\"5\"/></path><stroke/>",
    );
    let read = read_stencil(&xml, 200.0, 100.0);
    let shape = only(&read);
    let row = &S(&shape).geo()[0].rows()[1];
    assert!(row.cells["D"] > 1.0 && row.cells["D"].is_finite(), "{:?}", row.cells);
    close(row.cells["X"], 1.8, "the end");
    holds(&read);
}

#[test]
fn aspect_fixed_scales_by_the_smaller_ratio_and_centres() {
    let xml = "<shape w=\"10\" h=\"10\" aspect=\"fixed\"><foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fill/></foreground></shape>";
    let read = read_stencil(xml, 200.0, 100.0);
    near(&points(&read, 0), &[(0.25, 0.0), (0.75, 0.0), (0.75, 1.0), (0.25, 1.0), (0.25, 0.0)], "a square in the middle of a wide box");
    let shape = only(&read);
    let rows = S(&shape).geo()[0].rows();
    assert!(rows[0].formulas["X"].contains("MIN("), "{:?}", rows[0].formulas);
    holds(&read);
}

#[test]
fn a_stencil_is_turned_by_its_direction_as_the_tables_outlines_are() {
    // The table's triangle, written as a stencil: (0, 0), (1, 0.5), (0, 1) of the box.
    let xml = shape_of("<path><move x=\"0\" y=\"0\"/><line x=\"10\" y=\"5\"/><line x=\"0\" y=\"10\"/><close/></path><fillstroke/>");
    for direction in ["south", "west", "north", "east"] {
        let stencil = read_cells(&cell("2", &xml, &format!("direction={direction};"), 100.0, 50.0));
        let table = read_cells(&vtx("2", "1", &format!("shape=triangle;direction={direction};"), 0.0, 0.0, 100.0, 50.0));
        near(&points(&stencil, 0), &points(&table, 0), direction);
        holds(&stencil);
    }
    // And a fixed stencil, turned a quarter, is centred in the turned frame.
    let fixed = "<shape w=\"10\" h=\"20\" aspect=\"fixed\"><foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"20\"/><fill/></foreground></shape>";
    let read = read_cells(&cell("2", fixed, "direction=south;", 200.0, 100.0));
    // Built 100 wide by 200 high, turned a quarter: 2 by 1 in, which fills the box of 200 by 100 px exactly.
    near(&points(&read, 0), &[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0), (1.0, 0.0)], "turned fixed");
    holds(&read);
}

#[test]
fn a_groups_flip_mirrors_its_stencil() {
    let xml = shape_of("<path><move x=\"0\" y=\"0\"/><line x=\"10\" y=\"5\"/><line x=\"0\" y=\"10\"/><close/></path><fillstroke/>");
    let group = format!("{}{}", cell("g", &xml, "flipH=1;", 100.0, 100.0), vtx("c", "g", "", 10.0, 10.0, 10.0, 10.0));
    let read = read_cells(&group);
    near(&points(&read, 0)[..2], &[(1.0, 0.0), (0.0, 0.5)], "mirrored");
    // A shape that is no group has its mirror in its `FlipX` cell and its outline as written.
    let read = read_cells(&cell("2", &xml, "flipH=1;", 100.0, 100.0));
    near(&points(&read, 0)[..2], &[(0.0, 0.0), (1.0, 0.5)], "not mirrored twice");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------- dropped content

#[test]
fn colours_and_other_style_of_a_stencil_are_dropped_and_counted_once_a_shape() {
    let xml = shape_of(
        "<strokecolor color=\"#ff0000\"/><fillcolor color=\"#00ff00\"/><dashed dashed=\"1\"/><strokewidth width=\"4\"/><text str=\"x\" x=\"1\" y=\"1\"/><image src=\"a.png\"/><include-shape name=\"mxgraph.x\"/><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fillstroke/>",
    );
    let cells = format!("{}{}", cell("2", &xml, "fillColor=#0000ff;", 100.0, 100.0), cell("3", &xml, "", 100.0, 100.0));
    let read = read_cells(&cells);
    let (count, cases) = warning(&read, "drawio_stencil_style_dropped");
    assert_eq!(count, 2, "once for each shape, not for each element: {cases:?}");
    let shape = &top(&read)[0];
    assert_eq!(S(shape).t("FillForegnd").as_deref(), Some("#0000FF"), "a section takes the shape's own colour");
    assert_eq!(S(shape).geo().len(), 1);
    // A strokewidth of the root that is not the cell's own is dropped too, `inherit` and 1 are not.
    for (attr, counted) in [("strokewidth=\"inherit\"", 0), ("strokewidth=\"1\"", 0), ("strokewidth=\"3\"", 1)] {
        let xml = format!("<shape w=\"10\" h=\"10\" {attr}><foreground><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fill/></foreground></shape>");
        assert_eq!(warning(&read_stencil(&xml, 10.0, 10.0), "drawio_stencil_style_dropped").0, counted, "{attr}");
    }
}

#[test]
fn save_and_restore_alone_drop_nothing() {
    let read = read_stencil(&shape_of("<save/><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fill/><restore/>"), 10.0, 10.0);
    assert_eq!(warning(&read, "drawio_stencil_style_dropped").0, 0);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------- connections

fn connections(shape: &diacraft_doc::Shape) -> Vec<(f64, f64)> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Connection")
        .flat_map(|s| s.rows.iter())
        .map(|row| {
            let n = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN);
            (n("X"), n("Y"))
        })
        .collect()
}

#[test]
fn a_stencils_connections_give_the_connection_rows_unless_the_cell_has_its_own_points() {
    let read = read_stencil(CONNECTED, 100.0, 100.0);
    assert_eq!(connections(&only(&read)), [(0.0, 0.75), (1.0, 0.25)], "in place of the four");
    let read = read_cells(&cell("2", CONNECTED, "points=[[0.5,0]];", 100.0, 100.0));
    assert_eq!(connections(&only(&read)), [(0.5, 1.0)], "the cell's own points");
    let read = read_cells(&cell("2", CONNECTED, "points=[];", 100.0, 100.0));
    assert!(connections(&only(&read)).is_empty());
    let read = read_cells(&cell("2", CONNECTED, "connectable=0;", 100.0, 100.0));
    assert!(connections(&only(&read)).is_empty());
    // A stencil with no connections has the standard four.
    let read = read_stencil(&shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fill/>"), 100.0, 100.0);
    assert_eq!(connections(&only(&read)).len(), 4);
    holds(&read_stencil(CONNECTED, 100.0, 100.0));
}

#[test]
fn a_fixed_end_of_a_connector_at_a_stencils_point_is_glued_to_that_row() {
    let edge = "<mxCell id=\"e\" style=\"exitX=1;exitY=0.75;exitPerimeter=0;\" edge=\"1\" parent=\"1\" source=\"2\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"300\" y=\"75\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    let read = read_cells(&format!("{}{edge}", cell("2", CONNECTED, "", 100.0, 100.0)));
    let page = read.doc.pages.get(0).unwrap();
    let shape = top(&read).into_iter().find(|s| !s.sheet.cells.contains_key("BeginX")).unwrap();
    assert_eq!(connections(&shape).len(), 2, "the end is at a row the shape has, and none is added");
    let glue = page.connects.iter().next().unwrap();
    assert_eq!(glue.to_part, Some(101), "the second row");
}

// ---------------------------------------------------------------------------------------------------------------------------------------------------------- once a page

#[test]
fn a_thousand_cells_sharing_one_stencil_text_decode_it_once_a_page() {
    let xml = shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"5\"/><fillstroke/>");
    let style = format!("shape=stencil({});", encode(&xml));
    let cells = |n: u32| -> String {
        (0..n).map(|i| vtx(&format!("c{i}"), "1", &style, f64::from(i % 40) * 20.0, f64::from(i / 40) * 20.0, 10.0, 10.0)).collect()
    };
    let one = read_cells(&cells(1));
    let many = read_cells(&cells(1_000));
    assert!(one.report.work.inflated > 0);
    assert_eq!(many.report.work.inflated, one.report.work.inflated, "one inflate for the page");
    assert_eq!(many.report.work.base64_chars, one.report.work.base64_chars);
    assert_eq!(top(&many).len(), 1_000);
    assert!(top(&many).iter().all(|s| S(s).geo().len() == 1));
    // A second page decodes it again.
    let model = |c: &str| format!("<mxGraphModel><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{c}</root></mxGraphModel>");
    let two = format!("<mxfile><diagram name=\"a\">{0}</diagram><diagram name=\"b\">{0}</diagram></mxfile>", model(&cells(1)));
    let read = diacraft_mxfile::read(two.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    assert_eq!(read.report.work.inflated, 2 * one.report.work.inflated);
}

#[test]
fn a_stencil_that_is_refused_is_not_decoded_again_for_the_next_cell() {
    let style = "shape=stencil(@@@@)";
    let cells: String = (0..50).map(|i| vtx(&format!("c{i}"), "1", style, 0.0, 0.0, 10.0, 10.0)).collect();
    let read = read_cells(&cells);
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 50);
    assert_eq!(read.report.work.base64_chars, 4);
}

#[test]
fn a_def_reference_names_a_stencil_of_the_pages_defs() {
    let xml = shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"5\"/><fillstroke/>");
    let model = format!(
        "<mxGraphModel><defs><def data=\"stencil({})\"/></defs><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{}{}</root></mxGraphModel>",
        encode(&xml),
        vtx("2", "1", "shape=def(0);", 0.0, 0.0, 100.0, 100.0),
        vtx("3", "1", "shape=def(0);", 200.0, 0.0, 100.0, 100.0),
    );
    let file = format!("<mxfile><diagram name=\"P\">{model}</diagram></mxfile>");
    let read = diacraft_mxfile::read(file.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0);
    for shape in top(&read) {
        near(&S(&shape).geo()[0].draw(), &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5), (0.0, 0.0)], "the def's stencil");
    }
}

#[test]
fn points_outside_the_box_are_kept_and_numbers_that_are_none_are_zero() {
    let read = read_stencil(&shape_of("<path><move x=\"-5\" y=\"abc\"/><line x=\"15\" y=\"1e999\"/><line y=\"10\"/></path><stroke/>"), 100.0, 100.0);
    near(&points(&read, 0), &[(-0.5, 0.0), (1.5, 0.0), (0.0, 1.0)], "outside the box");
    holds(&read);
}

#[test]
fn a_stencil_on_a_hidden_cell_with_no_fill_keeps_the_marks_of_the_shape() {
    let read = read_cells(&cell("2", &shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fillstroke/>"), "fillColor=none;", 10.0, 10.0));
    assert_eq!(flags(&read), [(true, false)]);
}

#[test]
fn what_a_shared_stencil_costs_each_of_its_cells_is_charged_even_when_it_draws_nothing() {
    // 5,000 commands before any `move` draw nothing: the walk of them for each of 100 cells is 500,000 steps.
    let nothing = "<line x=\"1\" y=\"1\"/>".repeat(5_000);
    let style = format!("shape=stencil({});", encode(&shape_of(&format!("<path>{nothing}</path><stroke/>"))));
    let cells: String = (0..100).map(|i| vtx(&format!("c{i}"), "1", &style, 0.0, 0.0, 10.0, 10.0)).collect();
    let file = crate::model::mapping_vectors::shapes_model::model("pageWidth=\"850\" pageHeight=\"1100\"", &cells);
    let read = diacraft_mxfile::read(file.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    assert!(read.report.work.model_items >= 100 * 5_000, "{:?}", read.report.work);
    let tight = diacraft_mxfile::Limits { max_read_work: read.report.work.total() - 1, ..diacraft_mxfile::Limits::default() };
    assert_eq!(diacraft_mxfile::read(file.as_bytes(), &tight).unwrap_err().class, "drawio_too_complex");
}

#[test]
fn the_connections_of_a_shared_stencil_are_charged_to_each_cell_that_takes_them() {
    let constraints = "<constraint x=\"0.5\" y=\"0.5\"/>".repeat(2_000);
    let xml =
        format!("<shape><connections>{constraints}</connections><foreground><rect x=\"0\" y=\"0\" w=\"1\" h=\"1\"/><fill/></foreground></shape>");
    let one = read_cells(&cell("2", &xml, "", 10.0, 10.0));
    let two = read_cells(&format!("{}{}", cell("2", &xml, "", 10.0, 10.0), cell("3", &xml, "", 10.0, 10.0)));
    assert!(two.report.work.model_items - one.report.work.model_items >= 2_000, "{:?} {:?}", one.report.work, two.report.work);
}

#[test]
fn a_stencils_outline_takes_no_rounding_of_the_cells_style_which_draws_none_on_a_stencil() {
    let read = read_cells(&cell("2", &shape_of("<rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/><fillstroke/>"), "rounded=1;", 100.0, 50.0));
    assert!(!S(&only(&read)).has("Rounding"));
    let table = read_cells(&vtx("2", "1", "rounded=1;", 0.0, 0.0, 100.0, 50.0));
    assert!(S(&only(&table)).has("Rounding"), "the box of the table is rounded as before");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------- resize

/// Whether two ellipses of an `EllipticalArcTo` are the same: the angle `C` of the axis and its ratio `D`, or the other axis and the inverse.
fn same_ellipse(got: (f64, f64), want: (f64, f64)) -> bool {
    let turn = |a: f64, b: f64| {
        let d = (a - b).rem_euclid(std::f64::consts::PI);
        d.min(std::f64::consts::PI - d)
    };
    let near_ratio = |a: f64, b: f64| (a - b).abs() < 1e-6 * b.abs().max(1.0);
    (near_ratio(got.1, want.1) && turn(got.0, want.0) < 1e-6)
        || (near_ratio(got.1, 1.0 / want.1) && turn(got.0, want.0 + std::f64::consts::FRAC_PI_2) < 1e-6)
}

/// The cells `names` of row `row` of the first section of the only shape, worked out by the evaluator after its box is `w` by `h` inches.
fn resized(read: &Read, w: f64, h: f64, row: u32, names: &[&str]) -> Vec<f64> {
    use diacraft_calc::{CellAddress, EvalCtx, Value, evaluate};
    use diacraft_doc::{Cell, CellAddr, Owner, RowKey, ShapeRef, SheetRef};
    let mut doc = read.doc.clone();
    let page = doc.pages.get(0).unwrap().id;
    let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: vec![0] });
    for (name, inches) in [("Width", w), ("Height", h)] {
        let cell = Cell::constant(diacraft_doc::Value::from_number(inches).unwrap()).with_unit("IN");
        doc.counted_mut(&at).unwrap().set_cell(&CellAddr::direct(name), cell).unwrap();
    }
    names
        .iter()
        .map(|name| {
            let address = CellAddress::new(at.clone(), CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), name));
            match evaluate(&doc, &address, &mut EvalCtx::default()) {
                Value::Number(q) => q.stored,
                other => panic!("{name}: {other:?}"),
            }
        })
        .collect()
}

#[test]
fn a_tilted_arc_follows_the_box_when_it_is_resized() {
    // The ellipse draw.io draws after a stretch is the stretched ellipse: the same stencil read at the new size says what it is.
    let tilted = |more: &str| shape_of(&format!("<path><move x=\"1\" y=\"5\"/><arc {more} sweep-flag=\"1\" x=\"9\" y=\"5\"/></path><stroke/>"));
    let arcs = [
        tilted("rx=\"4\" ry=\"2\" x-axis-rotation=\"30\" large-arc-flag=\"0\""),
        tilted("rx=\"2\" ry=\"6\" x-axis-rotation=\"20\" large-arc-flag=\"1\""),
        // A circle turned: it is no circle once the box is stretched.
        tilted("rx=\"5\" ry=\"5\" x-axis-rotation=\"30\" large-arc-flag=\"0\""),
    ];
    for (n, xml) in arcs.iter().enumerate() {
        for style in ["", "direction=south;", "direction=north;"] {
            let read = read_cells(&cell("2", xml, style, 100.0, 100.0));
            holds(&read);
            for (w, h) in [(400.0, 100.0), (100.0, 300.0), (250.0, 200.0)] {
                let got = resized(&read, w / 100.0, h / 100.0, 2, &["A", "B", "C", "D", "X", "Y"]);
                let there = read_cells(&cell("2", xml, style, w, h));
                let want = S(&only(&there)).geo()[0].rows()[1].cells.clone();
                let what = format!("arc {n} {style} at {w} by {h}: {got:?} against {want:?}");
                for (i, name) in ["A", "B"].iter().enumerate() {
                    assert!((got[i] - want[*name]).abs() < 1e-6, "{name} {what}");
                }
                assert!(same_ellipse((got[2], got[3]), (want["C"], want["D"])), "{what}");
                assert!((got[4] - want["X"]).abs() < 1e-6 && (got[5] - want["Y"]).abs() < 1e-6, "{what}");
            }
        }
    }
}

#[test]
fn a_stencil_that_is_the_stand_in_takes_the_default_shapes_rounding() {
    // S-R14: draw.io draws the cell's default shape, a rectangle, which `rounded=1` rounds as the table's box is.
    let rounding = |style: &str| {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 100.0, 50.0));
        let shape = only(&read);
        let s = S(&shape);
        (s.f("Rounding"), s.o("Rounding"))
    };
    let table = rounding("rounded=1;");
    assert!(table.0.is_some(), "{table:?}");
    assert_eq!(rounding("shape=stencil(@@@@);rounded=1;"), table, "a stencil that does not decode");
    let too_large = format!("shape=stencil({});rounded=1;", encode(&shape_of(&"<rect x=\"0\" y=\"0\" w=\"1\" h=\"1\"/><fill/>".repeat(10_000))));
    assert_eq!(rounding(&too_large), table, "a stencil past the budget");
    assert_eq!(rounding("shape=stencil(@@@@);"), (None, None), "no rounding without `rounded=1`");
}

// ----------------------------------------------------------------------------------------------------------------------------------------------- one row a curve

/// A diagram as draw.io writes one: `shapes` shapes, each with an inline stencil of its own of 100 curves.
fn as_draw_io_writes(shapes: u32) -> String {
    let cells: String = (0..shapes)
        .map(|i| {
            let curves: String = (0..100)
                .map(|k| format!("<curve x1=\"{}\" y1=\"{k}\" x2=\"{k}.5\" y2=\"{}\" x3=\"{}\" y3=\"3.25\"/>", (k + i) % 97, i % 89, k % 83))
                .collect();
            let stencil = format!("<shape w=\"100\" h=\"100\" aspect=\"variable\" strokewidth=\"inherit\"><foreground><path><move x=\"0\" y=\"0\"/>{curves}</path><stroke/></foreground></shape>");
            format!(
                "<mxCell id=\"c{i}\" value=\"\" style=\"shape=stencil({});whiteSpace=wrap;html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"{}\" width=\"120\" height=\"60\" as=\"geometry\"/></mxCell>",
                encode(&stencil),
                (i % 6) * 130,
                (i / 6) * 70
            )
        })
        .collect();
    format!(
        "<mxfile host=\"app.diagrams.net\" agent=\"Mozilla/5.0\" version=\"24.0.0\"><diagram id=\"a1\" name=\"Page-1\"><mxGraphModel dx=\"1000\" dy=\"600\" grid=\"1\" gridSize=\"10\" page=\"1\" pageScale=\"1\" pageWidth=\"850\" pageHeight=\"1100\" math=\"0\" shadow=\"0\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>{cells}</root></mxGraphModel></diagram></mxfile>"
    )
}

#[test]
fn a_diagram_of_many_curved_shapes_as_draw_io_writes_it_opens() {
    // Under a mebibyte of file: 30,000 curves.
    let file = as_draw_io_writes(300);
    assert!(file.len() < 1 << 20, "{}", file.len());
    let read = diacraft_mxfile::read(file.as_bytes(), &diacraft_mxfile::Limits::default()).expect("it opens");
    assert_eq!(top(&read).len(), 300);
    let kinds = S(&top(&read)[0]).geo()[0].kinds();
    assert_eq!(kinds.len(), 101, "a move and one row a curve");
    assert!(kinds[1..].iter().all(|kind| kind == "RelCubBezTo"), "{kinds:?}");
}

#[test]
fn a_curves_row_follows_the_box_when_it_is_resized() {
    for aspect in ["variable", "fixed"] {
        let xml = format!(
            "<shape w=\"10\" h=\"5\" aspect=\"{aspect}\"><foreground><path><move x=\"0\" y=\"5\"/><curve x1=\"0\" y1=\"0\" x2=\"7\" y2=\"1\" x3=\"10\" y3=\"5\"/><quad x1=\"5\" y1=\"2\" x2=\"0\" y2=\"5\"/></path><stroke/></foreground></shape>"
        );
        for style in ["", "direction=south;", "direction=north;", "direction=west;"] {
            let read = read_cells(&cell("2", &xml, style, 100.0, 100.0));
            holds(&read);
            assert_eq!(S(&only(&read)).geo()[0].kinds(), ["MoveTo", "RelCubBezTo", "RelQuadBezTo"]);
            for (w, h) in [(400.0, 100.0), (100.0, 300.0), (250.0, 200.0)] {
                let there = read_cells(&cell("2", &xml, style, w, h));
                for (row, names) in [(2u32, &["A", "B", "C", "D", "X", "Y"][..]), (3, &["A", "B", "X", "Y"][..])] {
                    let got = resized(&read, w / 100.0, h / 100.0, row, names);
                    let want = S(&only(&there)).geo()[0].rows()[row as usize - 1].cells.clone();
                    for (name, value) in names.iter().zip(got) {
                        assert!((value - want[*name]).abs() < 1e-6, "{aspect} {style} {w} by {h}, row {row} {name}: {value} against {want:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_filled_figure_inside_an_earlier_one_is_painted_over_it_and_is_no_hole() {
    // draw.io paints each figure over those before it, and the sections of one shape are filled together, where a box inside a box is a hole.
    let read = read_stencil(
        "<shape w=\"10\" h=\"10\"><background><rect x=\"0\" y=\"0\" w=\"10\" h=\"10\"/></background><foreground><fillstroke/><rect x=\"2\" y=\"2\" w=\"6\" h=\"6\"/><fillstroke/></foreground></shape>",
        100.0,
        100.0,
    );
    assert_eq!(flags(&read), [(false, false), (true, false)], "the inner box is lined and leaves the fill of the outer one whole");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------- figures over figures

/// A rectangle of the stencil's own space, painted by `paint`.
fn painted(paint: &str, x: u32, y: u32, w: u32, h: u32) -> String {
    format!("<rect x=\"{x}\" y=\"{y}\" w=\"{w}\" h=\"{h}\"/><{paint}/>")
}

/// A stencil of 100 by 100 holding `foreground`, read into a cell of 100 by 100 px.
fn read_panel(foreground: &str) -> Read {
    read_stencil(&format!("<shape w=\"100\" h=\"100\"><foreground>{foreground}</foreground></shape>"), 100.0, 100.0)
}

#[test]
fn v79_a_filled_figure_inside_or_round_another_makes_no_hole() {
    let outer = painted("fillstroke", 0, 0, 100, 100);
    let inner = painted("fillstroke", 20, 20, 60, 60);
    let cases: [Panel; 5] = [
        ("inner after outer", format!("{outer}{inner}"), &[(false, false), (true, false)]),
        ("an inner one with a fill and no line gives no section", format!("{outer}{}", painted("fill", 20, 20, 60, 60)), &[(false, false)]),
        ("inner before outer", format!("{inner}{outer}"), &[(true, false), (false, false)]),
        ("the same outline twice", format!("{outer}{outer}"), &[(false, false), (true, false)]),
        ("three nested", format!("{outer}{inner}{}", painted("fillstroke", 40, 40, 20, 20)), &[(false, false), (true, false), (true, false)]),
    ];
    for (what, foreground, want) in cases {
        let read = read_panel(&foreground);
        assert_eq!(flags(&read), want, "{what}");
        assert_eq!(warning(&read, "drawio_stencil_overlap").0, 0, "{what}");
    }
}

#[test]
fn v80_figures_partly_over_one_another_keep_their_fill_and_are_counted_once_a_shape() {
    let two = format!("{}{}", painted("fillstroke", 0, 0, 60, 60), painted("fillstroke", 30, 30, 60, 60));
    let read = read_panel(&two);
    assert_eq!(flags(&read), [(false, false), (false, false)]);
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 1);
    let read = read_panel(&format!("{two}{}", painted("fillstroke", 40, 0, 60, 60)));
    assert_eq!(flags(&read), [(false, false); 3]);
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 1, "once for the shape");
    // Figures that only touch are apart.
    let touching = format!("{}{}", painted("fillstroke", 0, 0, 50, 100), painted("fillstroke", 50, 0, 50, 100));
    let read = read_panel(&touching);
    assert_eq!(flags(&read), [(false, false), (false, false)]);
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 0);
}

#[test]
fn v80_a_path_of_several_subpaths_is_one_section_with_the_holes_its_crossings_give() {
    let path = "<path><move x=\"0\" y=\"0\"/><line x=\"100\" y=\"0\"/><line x=\"100\" y=\"100\"/><line x=\"0\" y=\"100\"/><close/><move x=\"20\" y=\"20\"/><line x=\"20\" y=\"80\"/><line x=\"80\" y=\"80\"/><line x=\"80\" y=\"20\"/><close/></path><fillstroke/>";
    let read = read_panel(path);
    assert_eq!(flags(&read), [(false, false)]);
    assert_eq!(S(&only(&read)).geo()[0].kinds().iter().filter(|kind| kind.as_str() == "MoveTo").count(), 2);
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 0);
    holds(&read);
}
