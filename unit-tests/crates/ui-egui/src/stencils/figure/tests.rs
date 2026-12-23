use super::super::tests::{grouped, stencils_master};
use super::super::*;

/// The master `name` of the bundled stencil that holds it, which is looked up in the table, and its figure.
fn bundled_figure(name: &str) -> Figure {
    let (stencil, master) = diacraft_engine::stencil::bundled_rows::rows()
        .iter()
        .find_map(|row| {
            let mut session = Session::new();
            session.execute("stencil.open", &json!({"id": row.id})).unwrap();
            let list = parse(&session.execute("stencil.list", &json!({})).unwrap());
            let master = list.iter().find(|s| s.id == row.id)?.masters.iter().find(|m| m.name == name)?.clone();
            Some((row.id, master))
        })
        .unwrap();
    Scratch::open_bundled(stencil, &Session::new()).unwrap().figure(&master).unwrap()
}

/// How much more the triangles of an area cover than the ring of it encloses, in shares of the figure's box: 0 where the fill is the ring and no more.
fn overshoot((points, triangles): &(Vec<P>, Vec<[usize; 3]>)) -> f64 {
    let ring = points.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f64>().abs() / 2.0;
    let covered: f64 = triangles
        .iter()
        .map(|t| {
            let (a, b, c) = (points[t[0]], points[t[1]], points[t[2]]);
            ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
        })
        .sum();
    covered - ring
}

/// The fill of a crop is its rings: Almond joins holes to its outlines by bridges, and the triangles of each ring cover it and no more. Thyme has one ring that is still cut as a fan, the
/// one of the bundled crops that is, and it is the one the fill spills from (docs/gaps.md).
#[test]
fn a_crops_fill_covers_its_rings_and_no_more() {
    for area in &bundled_figure("Almond").areas {
        assert!(overshoot(area).abs() < 1.0e-7, "Almond: a ring of {} corners covers {} more than itself", area.0.len(), overshoot(area));
    }
    let thyme = bundled_figure("Thyme");
    assert!(thyme.areas.iter().all(|(points, triangles)| triangles.len() == points.len() - 3), "every ring has its triangles, ear or fan");
    let spills: Vec<f64> = thyme.areas.iter().map(overshoot).filter(|more| more.abs() >= 1.0e-7).collect();
    assert!(spills.len() == 1 && spills[0] > 0.0 && spills[0] < 0.11, "{spills:?}");
}

/// A crop is a group of art members whose outlines are `PolylineTo` rows: the outline of a tile is every ring of them, closed and filled. Lion's Mane Mushroom has the
/// longest ring of the crops, 2,593 points, which is past the 2,000 the scene reads of a shape's other rows. The stencil that holds a crop is looked up in the bundled table.
#[test]
fn a_crop_outline_holds_every_ring_of_its_art_closed() {
    for (name, longest) in [("Carrot", None), ("Lion\u{2019}s Mane Mushroom", Some(2593))] {
        let figure = bundled_figure(name);
        assert!(figure.lines.is_empty(), "{name}: every ring comes back to where it began: {} do not", figure.lines.len());
        assert!(!figure.areas.is_empty(), "{name}: an outline");
        for (points, triangles) in &figure.areas {
            assert!(points.len() >= 4 && !triangles.is_empty(), "{name}: a ring with {} points and {} triangles", points.len(), triangles.len());
        }
        if let Some(longest) = longest {
            assert_eq!(figure.areas.iter().map(|(p, _)| p.len()).max(), Some(longest), "{name}: its longest ring is whole");
        }
    }
}

/// The tile and the drag ghost are drawn from a drop of the master (`figure_of`), so a Down Ribbon's, whose root holds `FlipY` 1, is its Up master's turned over top to bottom
/// (S-R9, S-R10).
#[test]
fn a_down_ribbons_tile_is_its_up_ribbons_turned_over() {
    let masters = render_agreement::every_builtin_master();
    let figure = |id: &str| figure_of(masters.iter().find(|m| m.id == id).unwrap()).unwrap();
    let near = |a: P, b: P| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
    for (up, down) in [("decorative.ribbon", "decorative.down-ribbon"), ("decorative.curved-up-ribbon", "decorative.curved-down-ribbon")] {
        let (a, b) = (figure(up), figure(down));
        assert!(near(a.aspect, b.aspect), "{down}: {:?} against {:?}", b.aspect, a.aspect);
        assert_eq!(a.areas.len(), 3, "{up}: the front panel and a tail at each end");
        assert_eq!(a.areas.len(), b.areas.len(), "{down}");
        let mut unlike_upright = false;
        for ((x, _), (y, _)) in a.areas.iter().zip(&b.areas) {
            assert_eq!(x.len(), y.len(), "{down}");
            assert!(x.iter().zip(y).all(|(p, q)| near((p.0, a.aspect.1 - p.1), *q)), "{down}: {x:?} turned over is not {y:?}");
            unlike_upright |= !x.iter().zip(y).all(|(p, q)| near(*p, *q));
        }
        assert!(unlike_upright, "{down}: the tile is not the Up master's own");
    }
}

#[test]
fn a_figure_has_marks_on_its_open_paths_in_the_box_of_its_geometry_and_none_on_a_closed_one() {
    // A hook that goes out 0.45 over a line 0.3 long, with a solid triangle at its end: the box is that of the geometry.
    let hook = vec![(0.0, 0.0), (0.0, 0.45), (0.3, 0.45), (0.3, 0.0)];
    let box_of_the_hook = ((0.0, 0.0), (0.3, 0.45));
    let figure = tile_figure(box_of_the_hook, &[hook], Some(Ends { begin: 0, end: 4, pattern: 3 }), false).unwrap();
    assert!((figure.aspect.0 - 0.3 / 0.45).abs() < 1.0e-9 && (figure.aspect.1 - 1.0).abs() < 1.0e-9, "{:?}", figure.aspect);
    assert_eq!(figure.pattern, 3);
    let (head, _) = &figure.fills[0];
    assert!(geom::distance(head[0], (0.3 / 0.45, 0.0)) < 1.0e-9, "the tip is on the last vertex: {head:?}");
    assert!(head[1..3].iter().all(|p| (p.1 - 2.0 * tile_ends::UNIT).abs() < 1.0e-9), "and the head lies up the last leg, which runs down: {head:?}");
    // A closed path has no ends.
    let square = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let figure = tile_figure(((0.0, 0.0), (1.0, 1.0)), &[square], Some(Ends { begin: 4, end: 4, pattern: 1 }), false).unwrap();
    assert_eq!((figure.areas.len(), figure.lines.len(), figure.fills.len(), figure.marks.len()), (1, 0, 0, 0));
    // Nothing to draw, or no box.
    assert!(tile_figure(((0.0, 0.0), (1.0, 1.0)), &[], Some(Ends::PLAIN), false).is_none());
    assert!(tile_figure(((0.0, 0.0), (0.0, 0.0)), &[vec![(0.0, 0.0), (1.0, 0.0)]], None, false).is_none());
    assert!(tile_figure(((0.0, 0.0), (f64::NAN, 1.0)), &[vec![(0.0, 0.0), (1.0, 0.0)]], None, false).is_none());
}

#[test]
fn a_group_is_drawn_to_its_members_at_every_depth_in_the_box_of_them_all() {
    let (mut session, page, inner) = grouped(2);
    let outer = {
        let third = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 6.0, "y": 4.0})).unwrap()["id"].as_u64().unwrap();
        session.execute("shape.group", &json!({"ids": [inner, third], "page": page})).unwrap()["id"].as_u64().unwrap()
    };
    let scene = Scene::build_all(session.document().unwrap(), page, session.revision()).unwrap();
    let item = scene.get(u32::try_from(outer).unwrap()).unwrap();
    assert_eq!(item.kind, ItemKind::Group);
    assert!(item.outline.is_empty(), "a group has no geometry of its own");
    let (frame, paths) = drawn(&scene, item);
    assert_eq!(paths.len(), 3, "the three rectangles, two of them in the group inside: {paths:?}");
    let members = members_of(&scene, u32::try_from(outer).unwrap());
    assert_eq!(members.len(), 4, "the inner group, its two members and the third rectangle");
    let box_of = members.iter().fold(item.frame, |b, m| union(b, m.bounds));
    assert_eq!(frame, box_of, "the box of the group and every member");
    let figure = tile_figure(frame, &paths, None, false).unwrap();
    assert_eq!(figure.areas.len(), 3, "each member a closed outline, and no box of the group's own");
}

/// Every master of every stencil has an outline to draw, and the round ones are round: a terminator's ends are walked, not cut off.
#[test]
fn every_master_the_engine_has_can_be_drawn_and_a_round_end_is_round() {
    for stencil in builtin() {
        for master in &stencil.masters {
            let figure = figure_of(master).unwrap_or_else(|| panic!("{} has no outline", master.name));
            assert!(!figure.areas.is_empty() || !figure.lines.is_empty(), "{}", master.name);
            // The side corners of the observed Pentagon, Hexagon and Heptagon, with their points, stand just outside their boxes (M7).
            let out = match master.id.as_str() {
                "pentagon" => 0.03,
                "hexagon" => 0.08,
                "heptagon" => 0.015,
                _ => 0.01,
            };
            for (points, _) in &figure.areas {
                assert!(points.iter().all(|p| p.0.is_finite() && p.1.is_finite() && p.0 > -out && p.0 < 1.0 + out), "{}: {points:?}", master.name);
            }
        }
    }
    let terminator = figure_of(&stencils_master("Start/End")).unwrap();
    assert!(terminator.areas[0].0.len() > 16, "a stadium's ends are many small pieces: {}", terminator.areas[0].0.len());
}

/// Each hole of a sign cut from its plate is a section of its own, so the sign has many: its tile draws every one, the swimmer's head and arm above the waves among them.
#[test]
fn a_tile_draws_every_hole_of_a_sign_cut_from_its_plate() {
    use diacraft_engine::doc::{Owner, Resolver, SheetRef};
    let masters = render_agreement::every_builtin_master();
    let master = masters.iter().find(|m| m.id == "recreation-shapes.swimming").unwrap();
    let figure = figure_of(master).unwrap();
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let drop = json!({"master": master.id, "page": page, "x": 4.0, "y": 5.0});
    let id = u32::try_from(session.execute("shape.drop", &drop).unwrap()["id"].as_u64().unwrap()).unwrap();
    let doc = session.document().unwrap();
    let shape = doc.find_shape(Owner::Page(page), id).unwrap();
    let sections = Resolver::new(doc).effective_sections(&SheetRef::Shape(shape), "Geometry").unwrap().len();
    assert!(sections >= 10, "{sections}");
    assert_eq!((figure.areas.len(), figure.lines.len()), (sections, 0));
}
