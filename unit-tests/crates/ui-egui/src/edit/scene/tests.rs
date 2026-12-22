use serde_json::json;

use super::*;

/// A drawing with the legacy Basic shapes named (`legacy.<name>`, `synthetic::legacy`): the known boxes, outlines and points these tests of the scene are about.
fn session_with(masters: &[(&str, f64, f64)]) -> (diacraft_engine::Session, Vec<u32>) {
    let _legacy = diacraft_engine::stencil::synthetic::legacy::install();
    let mut s = diacraft_engine::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let ids = masters
        .iter()
        .map(|(master, x, y)| {
            let basic = matches!(*master, "rectangle" | "square" | "ellipse" | "diamond");
            let master = if basic { format!("legacy.{master}") } else { (*master).to_owned() };
            let r = s.execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
            u32::try_from(r["id"].as_u64().unwrap()).unwrap()
        })
        .collect();
    (s, ids)
}

#[test]
fn a_dropped_shape_is_found_where_it_is_and_the_box_agrees_with_the_engine() {
    let (s, ids) = session_with(&[("rectangle", 4.0, 3.0)]);
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let scene = Scene::build(doc, page, s.revision()).unwrap();
    let item = scene.get(ids[0]).unwrap();
    // A rectangle is 1.5 by 1 inch, centred at (4, 3).
    assert!((item.frame.0.0 - 3.25).abs() < 1e-9 && (item.frame.0.1 - 2.5).abs() < 1e-9, "{:?}", item.frame);
    assert!((item.frame.1.0 - 4.75).abs() < 1e-9 && (item.frame.1.1 - 3.5).abs() < 1e-9, "{:?}", item.frame);
    let frame = diacraft_engine::draw::shape_frame(doc, page, ids[0]).unwrap();
    assert!((frame.x - item.frame.0.0).abs() < 1e-9 && (frame.y - item.frame.0.1).abs() < 1e-9);
    assert!(!item.turned && item.kind == Kind::Shape);
    assert_eq!(scene.hit((4.0, 3.0), 0.05).map(|i| i.id), Some(ids[0]));
    assert!(scene.hit((6.0, 3.0), 0.05).is_none());
}

/// A sketch changes the drawing only: a click is judged by the true outline, however far the drawn line wanders from it.
#[test]
fn a_sketched_shape_is_hit_by_its_true_outline() {
    // The dark pixels of the page, in inches. Dark against their own alpha: the paper's last column and row cover their pixels only in part, and a
    // premultiplied white that is half there is no ink.
    let ink = |doc: &Document, page: u32| -> Vec<(f64, f64)> {
        let view = diacraft_render::View::fit_page(doc, page, 96.0).unwrap();
        let picture = diacraft_render::Renderer::new().render(doc, page, &view);
        let (width, page_height) = (view.width as usize, f64::from(view.height) / 96.0);
        picture
            .rgba_premul
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, p)| p[3] > 128 && u32::from(p[0]) * 255 < u32::from(p[3]) * 200)
            .map(|(i, _)| (((i % width) as f64 + 0.5) / 96.0, page_height - ((i / width) as f64 + 0.5) / 96.0))
            .collect()
    };
    // The true rectangle is 1.5 by 1 inch, centred at (4, 3). How far a point is outside it, negative inside.
    let outside = |(x, y): (f64, f64)| (3.25 - x).max(x - 4.75).max(2.5 - y).max(y - 3.5);
    let (mut s, ids) = session_with(&[("rectangle", 4.0, 3.0)]);
    let id = ids[0];
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let plain = ink(s.document().unwrap(), page);
    let far: Vec<(f64, f64)> = plain.iter().copied().filter(|&p| outside(p).abs() > 0.08).take(4).collect();
    assert!(!plain.is_empty() && far.is_empty(), "the plain outline is drawn where it is: {} dark pixels, such as {far:?}", plain.len());
    for (cell, formula) in [
        ("SketchEnabled", "1"),
        ("SketchAmount", "3"),
        ("SketchLineChange", "100%"),
        ("SketchFillChange", "100%"),
        ("SketchLineWeight", "0"),
        ("SketchSeed", "7"),
    ] {
        set_cell(&mut s, page, id, cell, formula);
    }
    let doc = s.document().unwrap();
    let sketched = ink(doc, page);
    let out = sketched.iter().copied().find(|&p| outside(p) > 0.08).expect("the drawn line bulges out of the true outline");
    assert!(sketched.iter().any(|&p| outside(p) < -0.08), "and in from it");
    let scene = Scene::build(doc, page, s.revision()).unwrap();
    assert!(scene.hit(out, 0.05).is_none(), "{out:?} is on the drawn line and off the shape");
    // Just inside each true side, where the drawn line may have left the paper bare.
    for p in [(4.0, 2.52), (4.0, 3.48), (3.27, 3.0), (4.73, 3.0), (3.7, 2.52), (4.3, 3.48)] {
        assert_eq!(scene.hit(p, 0.02).map(|i| i.id), Some(id), "{p:?}");
    }
}

/// Window-free: the selection box of a group is the group's frame, which `Scene` reads from the cells (`read_item`), so a
/// member moved out of the group gives the group the box of its members at once, in the session, and a click on the moved member is a click on the group.
#[test]
fn a_group_has_the_selection_box_of_its_members_at_once_when_one_of_them_is_moved_out_of_it() {
    let (mut s, ids) = session_with(&[("rectangle", 4.0, 3.0), ("ellipse", 7.0, 3.0)]);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let made = s.execute("shape.group", &json!({"ids": ids, "page": page})).unwrap();
    let group = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.execute("shape.move", &json!({"ids": [ids[0]], "dx": -2.5, "dy": 3.0, "page": page})).unwrap();
    let doc = s.document().unwrap();
    let scene = Scene::build(doc, page, s.revision()).unwrap();
    let item = scene.get(group).unwrap();
    // The box of the two members on the page, from the engine's own corners for each.
    let corners: Vec<(f64, f64)> = ids.iter().flat_map(|id| diacraft_engine::draw::shape_corners(doc, page, *id).unwrap()).collect();
    let low = corners.iter().fold((f64::MAX, f64::MAX), |m, c| (m.0.min(c.0), m.1.min(c.1)));
    let high = corners.iter().fold((f64::MIN, f64::MIN), |m, c| (m.0.max(c.0), m.1.max(c.1)));
    let per_inch = diacraft_engine::draw::units_per_inch(doc, page);
    let near = |a: f64, b: f64| (a - b).abs() < 1e-7;
    assert!(near(item.frame.0.0, low.0 / per_inch) && near(item.frame.0.1, low.1 / per_inch), "{:?} against {low:?}", item.frame);
    assert!(near(item.frame.1.0, high.0 / per_inch) && near(item.frame.1.1, high.1 / per_inch), "{:?} against {high:?}", item.frame);
    assert!(near(item.bounds.0.0, item.frame.0.0) && near(item.bounds.1.1, item.frame.1.1), "the bounds a click is tested in are the frame");
    // The moved member is outside the frame the group had: a click on its middle is a click on the group.
    let moved = diacraft_engine::draw::shape_frame(doc, page, ids[0]).unwrap();
    let middle = ((moved.x + moved.width / 2.0) / per_inch, (moved.y + moved.height / 2.0) / per_inch);
    assert_eq!(scene.hit(middle, 0.02).map(|i| i.id), Some(group));
}

#[test]
fn a_diamond_is_not_hit_at_the_corner_of_its_box_but_a_rectangle_is() {
    let (s, ids) = session_with(&[("diamond", 3.0, 3.0), ("rectangle", 7.0, 3.0)]);
    let doc = s.document().unwrap();
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, s.revision()).unwrap();
    // 1.5 by 1: the upper right corner of the box is 0.75 right of and 0.5 above the centre.
    assert!(scene.hit((3.0 + 0.7, 3.0 + 0.45), 0.02).is_none(), "outside the diamond's outline");
    assert_eq!(scene.hit((3.0, 3.0), 0.02).map(|i| i.id), Some(ids[0]));
    assert_eq!(scene.hit((7.0 + 0.7, 3.0 + 0.45), 0.02).map(|i| i.id), Some(ids[1]));
}

#[test]
fn an_ellipse_is_hit_by_its_outline_not_its_box() {
    let (s, ids) = session_with(&[("ellipse", 3.0, 3.0)]);
    let doc = s.document().unwrap();
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, s.revision()).unwrap();
    assert_eq!(scene.hit((3.0, 3.0), 0.02).map(|i| i.id), Some(ids[0]));
    assert!(scene.hit((3.0 + 0.7, 3.0 + 0.45), 0.02).is_none());
}

#[test]
fn the_front_shape_wins_and_a_connector_is_hit_along_its_path() {
    let (mut s, ids) = session_with(&[("rectangle", 2.0, 3.0), ("rectangle", 6.0, 3.0), ("square", 6.2, 3.1)]);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    s.execute("connector.add", &json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}, "page": page})).unwrap();
    let doc = s.document().unwrap();
    let scene = Scene::build(doc, page, s.revision()).unwrap();
    assert_eq!(scene.hit((6.2, 3.1), 0.02).map(|i| i.id), Some(ids[2]), "the square is in front of the rectangle");
    let connector = scene.items.iter().find(|i| i.kind == Kind::Connector).unwrap();
    assert_eq!(connector.glue[0].map(|g| g.0), Some(ids[0]));
    assert_eq!(connector.glue[1].map(|g| g.0), Some(ids[1]));
    let (begin, end) = connector.ends.unwrap();
    let mid = ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0);
    assert_eq!(scene.hit(mid, 0.05).map(|i| i.id), Some(connector.id), "the middle of the connector, between the shapes");
    assert!(!connector.moves_by_itself(), "both ends are glued");
}

#[test]
fn connection_points_come_from_the_engine_in_inches() {
    let (s, ids) = session_with(&[("rectangle", 4.0, 3.0)]);
    let doc = s.document().unwrap();
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, s.revision()).unwrap();
    let points = scene.points(doc, ids[0]);
    assert_eq!(points.len(), 4);
    let top = points.iter().find(|p| p.index == 0).unwrap();
    assert!((top.at.0 - 4.0).abs() < 1e-9 && (top.at.1 - 3.5).abs() < 1e-9, "{top:?}");
    let near = scene.nearest_point(doc, ids[0], (4.05, 3.45), 0.2).unwrap();
    assert_eq!(near.index, 0);
    assert!(scene.nearest_point(doc, ids[0], (4.0, 3.0), 0.2).is_none());
}

#[test]
fn marquee_takes_only_what_lies_wholly_inside() {
    let (s, ids) = session_with(&[("rectangle", 2.0, 3.0), ("rectangle", 6.0, 3.0)]);
    let doc = s.document().unwrap();
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, s.revision()).unwrap();
    assert_eq!(scene.inside((1.0, 2.0), (3.5, 4.0)), vec![ids[0]]);
    assert!(scene.inside((1.0, 2.0), (2.4, 4.0)).is_empty(), "partly inside is not inside");
    assert_eq!(scene.inside((0.0, 0.0), (10.0, 8.0)), ids);
}

/// Sets the cell `cell` of the shape `id` to `formula`, through the engine's command.
fn set_cell(s: &mut diacraft_engine::Session, page: u32, id: u32, cell: &str, formula: &str) {
    s.execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": cell, "formula": formula})).unwrap();
}

/// What the page paints of a shape's paths is what the renderer reads of its cells (`SectionFlags::paint`): the section's `NoShow`, `NoLine` and `NoFill`, the shape's `LinePattern` and
/// `FillPattern`, and its `DisplayMode`. A path the page paints nothing of still has an outline for the pointer to meet; one that is hidden has none.
#[test]
fn what_the_page_paints_of_a_shape_is_what_its_sections_and_its_line_and_fill_say() {
    let (mut s, ids) = session_with(&[("diamond", 4.0, 3.0)]);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let id = ids[0];
    // Each case sets cells on top of the last one: (the cells, whether the outline is painted, whether there is an outline at all).
    type Case<'a> = (&'a [(&'a str, &'a str)], bool, bool);
    let cases: [Case<'_>; 9] = [
        (&[], true, true),
        // No line, but a fill: the shape is filled, and that is painted.
        (&[("LinePattern", "0")], true, true),
        // A line and no fill.
        (&[("LinePattern", "1"), ("FillPattern", "0")], true, true),
        // No line and no fill: a text box. Nothing is painted, and the pointer still meets it.
        (&[("LinePattern", "0")], false, true),
        // The fill is back, and the section has no line: a fill is painted.
        (&[("FillPattern", "1"), ("Geometry1.NoLine", "1")], true, true),
        // The section has no line and no fill.
        (&[("Geometry1.NoFill", "1")], false, true),
        // The section is as it was, and the shape's own geometry is not drawn.
        (&[("Geometry1.NoLine", "0"), ("Geometry1.NoFill", "0"), ("DisplayMode", "0")], false, true),
        // The section is hidden: no outline, and a click passes over the shape.
        (&[("DisplayMode", "2"), ("Geometry1.NoShow", "1")], false, false),
        (&[("Geometry1.NoShow", "0")], true, true),
    ];
    for (cells, painted, has_outline) in cases {
        for (cell, formula) in cells {
            set_cell(&mut s, page, id, cell, formula);
        }
        let doc = s.document().unwrap();
        let scene = Scene::build(doc, page, s.revision()).unwrap();
        let item = scene.get(id).unwrap();
        assert_eq!(item.outline.len(), usize::from(has_outline), "{cells:?}: the outline {:?}", item.outline);
        assert_eq!(item.painted.len(), item.outline.len(), "{cells:?}");
        assert_eq!(item.painted_paths().count(), usize::from(painted), "{cells:?}");
        assert_eq!(item.painted_bounds().is_some(), painted, "{cells:?}");
        assert_eq!(item.hidden, !has_outline, "{cells:?}: a shape whose only section is hidden");
        // A hidden shape is passed over, and every other is met by its outline, painted or not.
        assert_eq!(scene.hit((4.0, 3.0), 0.02).map(|i| i.id), has_outline.then_some(id), "{cells:?}");
    }
}

/// A shape that holds no `LinePattern` or `FillPattern` finds the root style's, as the renderer reads it ("No Style" is the style every object has): a box of a stencil file that links to
/// no style is drawn, or not, as the drawing's root style says.
#[test]
fn a_shape_that_holds_no_line_or_fill_pattern_reads_the_root_styles_as_the_page_does() {
    use diacraft_doc::RowKey;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let doc_with =
        |line: &str, fill: &str| {
            let mut shape = ShapeBuilder::new(1)
                .cell("PinX", "1")
                .cell("PinY", "1")
                .cell("Width", "1")
                .cell("Height", "1")
                .cell("LocPinX", "0.5")
                .cell("LocPinY", "0.5");
            for (at, (kind, x, y)) in
                [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("LineTo", 1.0, 1.0), ("LineTo", 0.0, 1.0), ("LineTo", 0.0, 0.0)].into_iter().enumerate()
            {
                let key = RowKey::Ix(u32::try_from(at).unwrap());
                shape = shape
                    .row_type("Geometry", Some(0), key.clone(), kind)
                    .row_cell("Geometry", Some(0), key.clone(), "X", &x.to_string())
                    .row_cell("Geometry", Some(0), key, "Y", &y.to_string());
            }
            DocBuilder::new().root(|r| r.cell("LinePattern", line).cell("FillPattern", fill)).page(1, PageBuilder::new().shape(shape)).build()
        };
    for (line, fill, painted) in [("1", "0", true), ("0", "1", true), ("0", "0", false)] {
        let doc = doc_with(line, fill);
        let scene = Scene::build(&doc, 1, 0).unwrap();
        let item = scene.get(1).unwrap();
        assert_eq!(item.outline.len(), 1, "line {line}, fill {fill}");
        assert_eq!(item.painted, [painted], "line {line}, fill {fill}: the root style's pattern is the shape's");
    }
}

/// A section that is hidden is no part of the outline, and the budget of points is not spent on it: the markers of a BPMN gateway are all there and hidden at the default Shape Data, and the
/// pointer meets the diamond and not a marker that cannot be seen.
#[test]
fn the_hidden_markers_of_a_group_are_no_outline_and_the_pointer_passes_over_them() {
    let (s, ids) = session_with(&[("bpmn.gateway", 4.0, 3.0)]);
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let scene = Scene::build_all(doc, page, s.revision()).unwrap();
    let members: Vec<&Item> = scene.children_of(ids[0]).collect();
    let hidden: Vec<&&Item> = members.iter().filter(|m| m.hidden).collect();
    assert!(!hidden.is_empty(), "the gateway's markers are hidden at the default Shape Data: {members:?}");
    for marker in hidden {
        assert!(marker.outline.is_empty() && marker.painted_paths().next().is_none(), "{marker:?}");
        assert!(!marker.hit(marker.centre(), 0.05), "a marker nobody can see is not met");
    }
    let shown: Vec<&&Item> = members.iter().filter(|m| m.painted_paths().next().is_some()).collect();
    assert_eq!(shown.len(), 1, "the diamond is all the gateway paints: {shown:?}");
    assert_eq!(shown[0].outline[0].len(), 5, "its four corners and the first again");
}

/// An ellipse comes back to where it began, so that a tile draws it as an outline and not as a line with a gap in it.
#[test]
fn an_ellipse_is_a_closed_path() {
    let (s, ids) = session_with(&[("ellipse", 3.0, 3.0)]);
    let doc = s.document().unwrap();
    let scene = Scene::build(doc, doc.pages.get(0).unwrap().id, s.revision()).unwrap();
    let outline = &scene.get(ids[0]).unwrap().outline;
    assert_eq!(outline.len(), 1);
    assert_eq!(outline[0].first(), outline[0].last());
    assert_eq!(outline[0].len(), ELLIPSE_SEGMENTS + 1);
}

/// What reading a crowded page costs, once per edit and not per frame: 500 rectangles and 300 connectors. Counted, not timed (a hit test held
/// to 5 milliseconds failed under load): the lookups the model built for the read (`diacraft_doc::work`) and the shapes a hit test asks
/// about.
#[test]
fn reading_a_page_of_five_hundred_shapes_and_three_hundred_connectors_is_quick() {
    use diacraft_engine::draw::{End, attach_connector, drop_shape, settle};
    let mut s = diacraft_engine::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let rectangle = diacraft_engine::stencil::find_master("rectangle").unwrap();
    s.edit("build", |doc| {
        let fail = |p: diacraft_engine::draw::Problem| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: p.message };
        let before = doc.clone();
        let mut ids = Vec::new();
        for r in 0..20 {
            for c in 0..25 {
                ids.push(drop_shape(doc, page, rectangle, 1.5 + 3.0 * f64::from(c), 1.0 + 2.0 * f64::from(r)).map_err(fail)?.id);
            }
        }
        let mut connectors = Vec::new();
        'rows: for r in 0..20 {
            for c in 0..24 {
                if connectors.len() == 300 {
                    break 'rows;
                }
                let (a, b) = (ids[r * 25 + c], ids[r * 25 + c + 1]);
                connectors
                    .push(attach_connector(doc, page, &End::Shape { id: a, point: None }, &End::Shape { id: b, point: None }).map_err(fail)?.id);
            }
        }
        settle(doc, &before, page, &[], &connectors).map_err(fail)
    })
    .unwrap();
    let doc = s.document().unwrap();
    diacraft_doc::work::reset();
    let scene = Scene::build(doc, page, s.revision()).unwrap();
    let lookups = diacraft_doc::work::resolver_builds();
    assert_eq!(scene.items.len(), 800);
    // The read builds the model's lookups a few times for the page, not once for each of the 800 shapes.
    assert!(lookups <= 64, "{lookups} lookups built to read 800 shapes");
    // A hit test asks about each shape once at the most (the front-most that is hit ends it): 800 asks for 100 tests is 80,000 at the most.
    crate::test_support::edit::reset_hit_asks();
    for _ in 0..100 {
        assert!(scene.hit((10.5, 5.0), 0.05).is_some());
    }
    let asked = crate::test_support::edit::hit_asks();
    assert!((100..=100 * 800).contains(&asked), "{asked} shapes asked about by 100 hit tests of 800 shapes");
    let marks = scene.items.iter().filter(|i| i.kind != Kind::Connector).take(300).map(|i| scene.points(doc, i.id).len()).sum::<usize>();
    eprintln!("read 800 shapes with {lookups} lookups; 100 hit tests asked about {asked} shapes; the points of 300 shapes ({marks})");
}
