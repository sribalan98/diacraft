//! The curves of a draw.io file's inline stencils (M-STENCIL) are one Bezier row each, and every route that draws or writes the shape's geometry draws the same curve: DiaCraft's
//! drawing (the renderer's, which the window shows and SVG export writes), a `.vsdx`, an `.odg` and a `.drawio` saved and reopened, the clipboard's EMF, and the shape after a resize
//! of its box. Every file is made by code.

use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_engine::draw::PictureBudget;
use diacraft_geom::kurbo::{BezPath, ParamCurve, PathEl, Point, Shape as _};
use diacraft_testkit::mxfile::encode;
use serde_json::json;

use crate::run;
use crate::support::native_common::Dir;

/// The inches the two paths may be apart: the rounding of the files' numbers. Sixteen lines in place of the cubic are some 0.006 away.
const NEAR: f64 = 0.002;

/// A stencil of 100 by 50: a cubic from the bottom left over to the bottom right, and a quadratic back.
fn stencil(aspect: &str) -> String {
    format!(
        "<shape w=\"100\" h=\"50\" aspect=\"{aspect}\"><foreground><path><move x=\"0\" y=\"50\"/><curve x1=\"0\" y1=\"0\" x2=\"100\" y2=\"0\" x3=\"100\" y3=\"50\"/><quad x1=\"50\" y1=\"25\" x2=\"0\" y2=\"50\"/></path><stroke/></foreground></shape>"
    )
}

/// A diagram of one shape of that stencil, at (100, 100) px, `w` by `h` px, on a page of 850 by 1100.
fn diagram(aspect: &str, w: f64, h: f64) -> String {
    let style = format!("shape=stencil({});fillColor=none;strokeColor=#000000;", encode(&stencil(aspect)));
    format!(
        "<mxfile host=\"app.diagrams.net\"><diagram name=\"Page-1\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/><mxCell id=\"2\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell></root></mxGraphModel></diagram></mxfile>"
    )
}

/// The curve the stencil of `aspect` draws in a box of `w` by `h` px at (100, 100), in inches from the page's top left, y down: `aspect="fixed"` keeps the ratio and centres.
fn expected(aspect: &str, w: f64, h: f64) -> BezPath {
    let (sx, sy) = (w / 100.0, h / 50.0);
    let (sx, sy, ox, oy) = if aspect == "fixed" {
        let s = sx.min(sy);
        (s, s, (w - 100.0 * s) / 2.0, (h - 50.0 * s) / 2.0)
    } else {
        (sx, sy, 0.0, 0.0)
    };
    let at = |u: f64, v: f64| Point::new((100.0 + ox + u * sx) / 100.0, (100.0 + oy + v * sy) / 100.0);
    let mut path = BezPath::new();
    path.move_to(at(0.0, 50.0));
    path.curve_to(at(0.0, 0.0), at(100.0, 0.0), at(100.0, 50.0));
    path.quad_to(at(50.0, 25.0), at(0.0, 50.0));
    path
}

/// Points along every segment of `path`.
fn samples(path: &BezPath) -> Vec<Point> {
    path.segments().flat_map(|s| (0..=400).map(move |i| s.eval(f64::from(i) / 400.0))).collect()
}

/// Whether the two paths draw the same line: each point of one within `near` of a point of the other, and `got` holds curves.
fn same(got: &BezPath, want: &BezPath, near: f64, what: &str) {
    assert!(got.elements().iter().any(|e| matches!(e, PathEl::CurveTo(..) | PathEl::QuadTo(..))), "{what}: no curve in {got:?}");
    let (a, b) = (samples(got), samples(want));
    for (from, to, side) in [(&a, &b, "drawn but not wanted"), (&b, &a, "wanted but not drawn")] {
        for p in from {
            let d = to.iter().map(|q| p.distance_squared(*q)).fold(f64::INFINITY, f64::min).sqrt();
            assert!(d <= near, "{what}: {side} at {p:?}, {d} away");
        }
    }
}

/// The line DiaCraft draws for the shape of the session's drawing, as SVG export writes it, in inches from the page's top left.
fn drawn(s: &mut Session, dir: &Dir) -> BezPath {
    let out = dir.path("drawn.svg");
    run(s, "file.export", json!({ "path": out }));
    let svg = std::fs::read_to_string(&out).unwrap();
    let width: f64 = svg.split(" width=\"").nth(1).and_then(|t| t.split('"').next()).unwrap().parse().unwrap();
    let ppi = width / 8.5;
    let line = svg
        .split("<path d=\"")
        .skip(1)
        .find(|p| p.split("/>").next().is_some_and(|e| e.contains("stroke-width=")))
        .unwrap_or_else(|| panic!("no line: {svg}"));
    let mut path = BezPath::from_svg(line.split('"').next().unwrap()).unwrap();
    path.apply_affine(diacraft_geom::kurbo::Affine::scale(1.0 / ppi));
    path
}

/// A session that opened the diagram of `aspect` in a box of 200 by `h` px.
fn opened(dir: &Dir, aspect: &str, h: f64) -> Session {
    let path = dir.path("curves.drawio");
    std::fs::write(&path, diagram(aspect, 200.0, h)).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

#[test]
fn a_stencils_curves_are_drawn_and_saved_as_the_same_curves() {
    for (aspect, h) in [("variable", 100.0), ("fixed", 200.0)] {
        let dir = Dir::new();
        let want = expected(aspect, 200.0, h);
        let mut s = opened(&dir, aspect, h);
        same(&drawn(&mut s, &dir), &want, NEAR, &format!("{aspect}, drawn"));
        for name in ["again.vsdx", "again.odg", "again.drawio"] {
            let mut s = opened(&dir, aspect, h);
            let path = dir.path(name);
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({ "path": path }));
            same(&drawn(&mut back, &dir), &want, NEAR, &format!("{aspect}, {name}"));
        }
    }
}

#[test]
fn a_stencils_curves_follow_a_resize_of_the_box_in_both_directions() {
    for (aspect, h) in [("variable", 100.0), ("fixed", 200.0)] {
        for (new_w, new_h) in [(4.0, 1.0), (1.5, 3.0)] {
            let dir = Dir::new();
            let mut s = opened(&dir, aspect, h);
            let id = s.document().and_then(|d| d.pages.get(0)).and_then(|p| p.shapes.iter().next()).map(|shape| shape.id).unwrap();
            // The new box about the old middle: `x` and `y` are its lower left corner in inches from the page's bottom left.
            let (cx, cy) = (100.0 + 100.0, 100.0 + h / 2.0);
            let corner = json!({ "id": id, "x": cx / 100.0 - new_w / 2.0, "y": 11.0 - cy / 100.0 - new_h / 2.0, "width": new_w, "height": new_h });
            run(&mut s, "shape.resize", corner);
            let moved = diacraft_geom::kurbo::Affine::translate(((cx - new_w * 50.0 - 100.0) / 100.0, (cy - new_h * 50.0 - 100.0) / 100.0));
            let mut want = expected(aspect, new_w * 100.0, new_h * 100.0);
            want.apply_affine(moved);
            same(&drawn(&mut s, &dir), &want, NEAR, &format!("{aspect}, resized to {new_w} by {new_h}"));
        }
    }
}

#[test]
fn a_stencils_curves_are_on_the_clipboards_emf() {
    for (aspect, h) in [("variable", 100.0), ("fixed", 200.0)] {
        let dir = Dir::new();
        let mut s = opened(&dir, aspect, h);
        let id = s.document().and_then(|d| d.pages.get(0)).and_then(|p| p.shapes.iter().next()).map(|shape| shape.id).unwrap();
        run(&mut s, "edit.copy", json!({ "ids": [id] }));
        let budget = PictureBudget { deadline: Instant::now() + Duration::from_secs(120), max_bytes: 64 * 1024 * 1024 };
        let emf = s.clipboard_picture().expect("pictures").emf(&budget).unwrap();
        let picture = diacraft_metafile::parse(&emf).unwrap();
        let line = picture
            .items
            .iter()
            .find_map(|i| match &i.drawn {
                diacraft_metafile::Drawn::Path(p) if p.stroke.is_some() => Some(&p.path.segs),
                _ => None,
            })
            .expect("a line");
        let mut got = BezPath::new();
        let at = |p: &[f32; 2]| Point::new(f64::from(p[0]), f64::from(p[1]));
        for seg in line {
            match seg {
                diacraft_metafile::Seg::Move(p) => got.move_to(at(p)),
                diacraft_metafile::Seg::Line(p) => got.line_to(at(p)),
                diacraft_metafile::Seg::Cubic(a, b, c) => got.curve_to(at(a), at(b), at(c)),
                diacraft_metafile::Seg::Close => got.close_path(),
            }
        }
        // The picture is in pixels of the copy's own frame: both lines in shares of their boxes.
        let unit = |path: &BezPath| {
            let b = path.bounding_box();
            let mut out = path.clone();
            out.apply_affine(
                diacraft_geom::kurbo::Affine::scale_non_uniform(1.0 / b.width(), 1.0 / b.height())
                    * diacraft_geom::kurbo::Affine::translate((-b.x0, -b.y0)),
            );
            out
        };
        same(&unit(&got), &unit(&expected(aspect, 200.0, h)), NEAR, &format!("{aspect}, EMF"));
    }
}
