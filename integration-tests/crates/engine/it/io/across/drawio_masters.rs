//! Built-in masters through a `.drawio` file: one master for each kind of outline, saved and opened again, draws the same outline in the same box, with the same number of runs, filled or
//! not as before, and its label turned as before (M-OUT-GEO). The order in which a group draws over its members is not compared here.

use diacraft_doc::{CellAddr, Document, Member, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::draw::{Pose, text_block_place};
use diacraft_geom::kurbo::{Affine, PathEl, Point, Rect, Shape as _, Size};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{reopen, save};
use crate::{blank_session, run};

/// What a page draws: the box of its shown outlines on the page (inches), the number of their runs, whether any of them is filled, and the turn of the label of the first shape.
#[derive(Debug)]
struct Drawn {
    frame: Option<Rect>,
    runs: usize,
    filled: bool,
    turn: Option<f64>,
}

fn number(res: &Resolver<'_>, at: &ShapeRef, addr: CellAddr) -> f64 {
    let sheet = SheetRef::Shape(at.clone());
    let found = res.resolve(&sheet, &addr);
    let found = found.and_then(|f| if f.value.cell.is_none() { res.root_standin(&sheet, &addr, &f) } else { Some(f) });
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(0.0)
}

/// The map from the frame of the shape `at` to its parent's.
fn into_parent(res: &Resolver<'_>, at: &ShapeRef) -> Affine {
    let n = |name: &str| number(res, at, CellAddr::direct(name));
    let pose = Pose {
        pin: (n("PinX"), n("PinY")),
        loc: (n("LocPinX"), n("LocPinY")),
        angle: n("Angle"),
        flip_x: n("FlipX") != 0.0,
        flip_y: n("FlipY") != 0.0,
    };
    let at_point = |x: f64, y: f64| {
        let (x, y) = pose.up((x, y));
        Point::new(x, y)
    };
    let (o, x, y) = (at_point(0.0, 0.0), at_point(1.0, 0.0), at_point(0.0, 1.0));
    Affine::new([x.x - o.x, x.y - o.y, y.x - o.x, y.y - o.y, o.x, o.y])
}

/// Adds to `drawn` what the shape at `at`, whose frame `to_page` carries to the page, and its members draw.
fn walk(res: &Resolver<'_>, at: &ShapeRef, to_page: Affine, drawn: &mut Drawn) {
    let to_page = to_page * into_parent(res, at);
    let sheet = SheetRef::Shape(at.clone());
    let size = Size::new(number(res, at, CellAddr::direct("Width")), number(res, at, CellAddr::direct("Height")));
    let filled = number(res, at, CellAddr::direct("FillPattern")) != 0.0;
    let lined = number(res, at, CellAddr::direct("LinePattern")) != 0.0;
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |name: &str| number(res, at, CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
        // What has neither line nor fill draws nothing.
        if flag("NoShow") || !(lined && !flag("NoLine") || filled && !flag("NoFill")) {
            continue;
        }
        let Some(rows) = res.effective_rows(&sheet, &key) else { continue };
        let (geometry, _) = diacraft_render::geom_rows(&rows);
        let Ok(built) = diacraft_geom::build_paths(&geometry, size) else { continue };
        if built.stroke.is_empty() {
            continue;
        }
        let path = to_page * built.stroke;
        let bounds = path.bounding_box();
        drawn.frame = Some(drawn.frame.map_or(bounds, |all| all.union(bounds)));
        let (mut start, mut last, mut closed) = (Point::ORIGIN, Point::ORIGIN, false);
        for element in path.elements() {
            match *element {
                PathEl::MoveTo(p) => {
                    drawn.runs += 1;
                    (start, last) = (p, p);
                }
                PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                    last = p;
                    closed |= p.distance(start) < 1e-3;
                }
                PathEl::ClosePath => closed = true,
            }
        }
        closed |= last.distance(start) < 1e-3;
        drawn.filled |= closed && filled && !flag("NoFill");
    }
    for member in res.effective_members(at).unwrap_or_default() {
        let (Member::Local(child) | Member::Omitted(child)) = member;
        walk(res, &child, to_page, drawn);
    }
}

/// What page 1 of `doc` draws.
fn drawn(doc: &Document, label: bool) -> Drawn {
    let res = Resolver::new(doc);
    let page = doc.first_foreground_page().expect("a page");
    let mut drawn = Drawn { frame: None, runs: 0, filled: false, turn: None };
    for shape in page.shapes.iter() {
        let at = doc.find_shape(Owner::Page(page.id), shape.id).expect("the shape");
        walk(&res, &at, Affine::IDENTITY, &mut drawn);
    }
    if label {
        let shape = page.shapes.iter().next().expect("a shape");
        let [c0, c1, ..] = text_block_place(doc, page.id, shape.id).expect("a text block").corners;
        drawn.turn = Some((c1.1 - c0.1).atan2(c1.0 - c0.0).to_degrees());
    }
    drawn
}

/// How `after` differs from `before`, in words, empty when it does not.
fn differences(before: &Drawn, after: &Drawn) -> Vec<String> {
    let mut out = Vec::new();
    let near = match (before.frame, after.frame) {
        (Some(a), Some(b)) => [(a.x0, b.x0), (a.y0, b.y0), (a.x1, b.x1), (a.y1, b.y1)].into_iter().all(|(p, q)| (p - q).abs() < 0.02),
        (a, b) => a.is_none() && b.is_none(),
    };
    if !near {
        out.push(format!("box {:?} became {:?}", before.frame, after.frame));
    }
    if before.runs != after.runs {
        out.push(format!("{} runs became {}", before.runs, after.runs));
    }
    if before.filled != after.filled {
        out.push(format!("filled {} became {}", before.filled, after.filled));
    }
    if let (Some(a), Some(b)) = (before.turn, after.turn)
        && ((a - b + 540.0).rem_euclid(360.0) - 180.0).abs() > 0.5
    {
        out.push(format!("label turn {a:.1} became {b:.1}"));
    }
    out
}

#[test]
fn a_built_in_master_of_each_kind_of_outline_keeps_it_through_a_drawio_file() {
    // The kind of outline, the stencil, the master, and whether its own text is compared.
    let masters = [
        ("several runs", "connectors", "connectors.4-lines", false),
        ("a closed curve", "charting", "charting.pie-slice", false),
        ("no width or height", "connectors", "connectors.star", false),
        ("a label on an upright line", "enterprise-application", "enterprise-application.label", true),
        ("a group in front", "uml-class", "uml-class.class", false),
    ];
    let mut failures = Vec::new();
    for (kind, stencil, master, label) in masters {
        let mut s = blank_session();
        run(&mut s, "shape.drop", json!({ "master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 4.0 }));
        let doc = s.document().expect("a drawing");
        let (xml, _) = save(doc);
        let back = reopen(&xml);
        let found = differences(&drawn(doc, label), &drawn(&back, label));
        if !found.is_empty() {
            failures.push(format!("{kind} ({master}): {}", found.join("; ")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
