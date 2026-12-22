//! Re-Layout Page (`page.relayout`), Auto Space (`shape.autospace`), Spacing Options and Avoid Page Breaks. The
//! placement is `diacraft-layout`'s (its tests hold the algorithms); these hold what the engine makes of it: the shapes move as one edit, the connectors are routed again, the settings
//! are written into the page's own cells, a shape on a locked layer stays, and a layout that changes nothing is no edit.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::draw::route::route_around::number_or_zero;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, borderless_session, check_session, run, snapshot};

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The box of a shape on page 1: left, bottom, right, top.
pub(crate) fn bounds(d: &Document, id: u32) -> (f64, f64, f64, f64) {
    let c = shape_corners(d, 1, id).unwrap();
    let xs = c.iter().map(|p| p.0);
    let ys = c.iter().map(|p| p.1);
    (
        xs.clone().fold(f64::INFINITY, f64::min),
        ys.clone().fold(f64::INFINITY, f64::min),
        xs.fold(f64::NEG_INFINITY, f64::max),
        ys.fold(f64::NEG_INFINITY, f64::max),
    )
}

pub(crate) fn centre(d: &Document, id: u32) -> P {
    let b = bounds(d, id);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

/// What a cell of the first page holds (page 1, or page 0 of a drawing an `.odg` reader numbered), if it holds a number.
pub(crate) fn page_cell(d: &Document, name: &str) -> Option<f64> {
    let first = d.pages.iter().next()?.id;
    let found = Resolver::new(d).resolve(&SheetRef::Page(first), &CellAddr::direct(name))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())
}

/// Shapes 1.5 by 1, dropped in a row (x = 2, 5, 8, ... on y = 4), joined each to the next from its right point to the next one's left. → the shapes and the connectors.
#[expect(clippy::cast_precision_loss, reason = "a chain of at most four shapes is exact in f64")]
fn chain(s: &mut Session, n: usize) -> (Vec<u32>, Vec<u32>) {
    let shapes: Vec<u32> = (0..n).map(|i| drop_shape(s, "rectangle", 2.0 + 3.0 * i as f64, 4.0)).collect();
    let wires = shapes
        .windows(2)
        .map(|w| id_of(&run(s, "connector.add", json!({"from": {"id": w[0], "point": 3}, "to": {"id": w[1], "point": 1}}))))
        .collect();
    (shapes, wires)
}

fn overlap(d: &Document, ids: &[u32]) -> Option<(u32, u32)> {
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[i + 1..] {
            let (p, q) = (bounds(d, *a), bounds(d, *b));
            if p.0 < q.2 - 1e-6 && q.0 < p.2 - 1e-6 && p.1 < q.3 - 1e-6 && q.1 < p.3 - 1e-6 {
                return Some((*a, *b));
            }
        }
    }
    None
}

#[test]
fn a_chain_is_laid_out_down_the_page_a_space_apart_and_the_choice_is_written_into_the_page() {
    // A flow top to bottom, shapes 1 high with a space of 1 between: the middles are 2 apart, in one column. The page holds PlaceStyle 1 (the table) and the spaces.
    let mut s = blank_session();
    let (shapes, _) = chain(&mut s, 3);
    let r = run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom", "spacing": 1.0}));
    // The corner stays, so the first shape is where it was and the other two move.
    assert_eq!((r["nodes"].as_u64(), r["joins"].as_u64(), r["moved"].as_u64()), (Some(3), Some(2), Some(2)), "{r}");
    assert_eq!((r["style"].as_str(), r["direction"].as_str(), r["place_style"].as_u64()), (Some("flowchart"), Some("top_to_bottom"), Some(1)), "{r}");
    let d = doc(&s);
    let at: Vec<P> = shapes.iter().map(|id| centre(d, *id)).collect();
    assert!(near(at[0].0, at[1].0) && near(at[1].0, at[2].0), "one column: {at:?}");
    assert!(near(at[0].1 - at[1].1, 2.0) && near(at[1].1 - at[2].1, 2.0), "a layer apart, the first on top: {at:?}");
    assert_eq!(page_cell(d, "PlaceStyle"), Some(1.0));
    assert_eq!((page_cell(d, "AvenueSizeX"), page_cell(d, "AvenueSizeY")), (Some(1.0), Some(1.0)));
    check_session(&s).unwrap();
}

#[test]
fn the_corner_of_the_diagram_stays_where_it_was() {
    // Catches a layout that moves the diagram to the page's origin: the top-left corner of the boxes is where it was before.
    let mut s = blank_session();
    let (shapes, _) = chain(&mut s, 3);
    let corner = |d: &Document| {
        let b: Vec<_> = shapes.iter().map(|id| bounds(d, *id)).collect();
        (b.iter().map(|b| b.0).fold(f64::INFINITY, f64::min), b.iter().map(|b| b.3).fold(f64::NEG_INFINITY, f64::max))
    };
    let before = corner(doc(&s));
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    let after = corner(doc(&s));
    assert!(near(before.0, after.0) && near(before.1, after.1), "{before:?} {after:?}");
}

#[test]
fn the_connectors_are_routed_again_and_follow_the_shapes() {
    // After the layout each connector still runs from the shape it begins at to the shape it ends at: its first point is on its begin shape's box, its last on its end's.
    let mut s = blank_session();
    let (shapes, wires) = chain(&mut s, 3);
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom", "spacing": 1.0}));
    let d = doc(&s);
    // A flow down the page leaves a shape by its bottom and comes to the next by its top: the route is a straight drop from the bottom middle to the top middle.
    for (i, wire) in wires.iter().enumerate() {
        let path = route(d, *wire);
        let (a, b) = (bounds(d, shapes[i]), bounds(d, shapes[i + 1]));
        let (first, last) = (path[0], *path.last().unwrap());
        assert!(near(first.1, a.1) && near(first.0, (a.0 + a.2) / 2.0), "connector {wire} begins at the bottom middle of its shape: {path:?} {a:?}");
        assert!(near(last.1, b.3) && near(last.0, (b.0 + b.2) / 2.0), "and ends at the top middle of the next: {path:?} {b:?}");
    }
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "left_to_right", "spacing": 1.0}));
    let d = doc(&s);
    for (i, wire) in wires.iter().enumerate() {
        let path = route(d, *wire);
        let (first, last) = (path[0], *path.last().unwrap());
        let (a, b) = (bounds(d, shapes[i]), bounds(d, shapes[i + 1]));
        let on = |p: P, b: (f64, f64, f64, f64)| p.0 >= b.0 - 1e-6 && p.0 <= b.2 + 1e-6 && p.1 >= b.1 - 1e-6 && p.1 <= b.3 + 1e-6;
        assert!(on(first, a) && on(last, b), "connector {wire}: {path:?}, shapes {a:?} {b:?}");
    }
}

#[test]
fn one_undo_step_takes_the_whole_layout_back_and_a_second_layout_is_no_step() {
    let mut s = blank_session();
    let (shapes, _) = chain(&mut s, 4);
    let before: Vec<P> = shapes.iter().map(|id| centre(doc(&s), *id)).collect();
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "page.relayout", json!({"style": "hierarchy", "direction": "top_to_bottom", "spacing": 0.5}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one step for the shapes, the connectors and the cells");
    // The same layout again changes nothing: no step, and the answer says so.
    let again = run(&mut s, "page.relayout", json!({"style": "hierarchy", "direction": "top_to_bottom", "spacing": 0.5}));
    assert_eq!(again["moved"], 0, "{again}");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "a layout that is made already is no edit");
    run(&mut s, "edit.undo", json!({}));
    let back: Vec<P> = shapes.iter().map(|id| centre(doc(&s), *id)).collect();
    assert!(back.iter().zip(&before).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)), "{back:?} {before:?}");
    assert_eq!(page_cell(doc(&s), "PlaceStyle"), None, "the cells go back with the shapes");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(page_cell(doc(&s), "PlaceStyle"), Some(16.0 + 1.0), "Hierarchy, top to bottom, centred: the 17");
}

#[test]
fn the_undo_step_of_a_layout_is_lay_out_shapes() {
    let mut s = blank_session();
    chain(&mut s, 3);
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom", "spacing": 1.0}));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Lay Out Shapes"), "the step the Undo button would take back");
    assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], "Lay Out Shapes", "edit.undo answers the same name");
}

#[test]
fn every_style_places_a_tree_with_no_two_shapes_overlapping() {
    // A root, two children and a grandchild each: the styles of the gallery, with the page's spaces. Catches a style that puts two shapes on one place.
    let styles = [
        ("flowchart", "top_to_bottom"),
        ("flowchart", "right_to_left"),
        ("hierarchy", "left_to_right"),
        ("hierarchy", "bottom_to_top"),
        ("compact_tree", "down_right"),
        ("compact_tree", "up_left"),
        ("radial", ""),
        ("circular", ""),
    ];
    for (style, direction) in styles {
        let mut s = blank_session();
        let shapes: Vec<u32> = (0..7).map(|i| drop_shape(&mut s, "rectangle", 1.5 + f64::from(i), 4.0)).collect();
        for (from, to) in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)] {
            run(&mut s, "connector.add", json!({"from": {"id": shapes[from], "point": 3}, "to": {"id": shapes[to], "point": 1}}));
        }
        let mut params = json!({"style": style, "spacing": 0.5});
        if !direction.is_empty() {
            params["direction"] = json!(direction);
        }
        run(&mut s, "page.relayout", params);
        assert_eq!(overlap(doc(&s), &shapes), None, "{style} {direction}");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_selection_lays_out_only_the_shapes_named() {
    // The first two shapes of four, named: they are laid out, and the other two stay where they were.
    let mut s = blank_session();
    let (shapes, _) = chain(&mut s, 4);
    let before: Vec<P> = shapes.iter().map(|id| centre(doc(&s), *id)).collect();
    let r = run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom", "ids": [shapes[0], shapes[1]]}));
    assert_eq!(r["nodes"], 2, "{r}");
    let d = doc(&s);
    for id in &shapes[2..] {
        let now = centre(d, *id);
        let was = before[shapes.iter().position(|s| s == id).unwrap()];
        assert!(near(now.0, was.0) && near(now.1, was.1), "shape {id} was not named and moved: {was:?} -> {now:?}");
    }
    assert!(centre(d, shapes[0]).1 > centre(d, shapes[1]).1, "the two named are one above the other");
}

#[test]
fn a_shape_on_a_locked_layer_is_left_where_it_is_and_said() {
    // For the shapes a layout does not name: a layer's Lock "stops shapes on the layer from being moved".
    let mut s = blank_session();
    let (shapes, _) = chain(&mut s, 3);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [shapes[1]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let held = centre(doc(&s), shapes[1]);
    let r = run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom"}));
    assert_eq!(r["locked"], json!([shapes[1]]), "{r}");
    assert_eq!(r["nodes"], 2, "{r}");
    let now = centre(doc(&s), shapes[1]);
    assert!(near(now.0, held.0) && near(now.1, held.1), "the locked shape did not move: {held:?} {now:?}");
    // Naming it is refused by the registry's lock rule.
    let e = s.execute("page.relayout", &json!({"ids": [shapes[1]]})).unwrap_err().to_string();
    assert!(e.contains("locked"), "{e}");
}

#[test]
fn a_container_goes_with_what_it_holds_and_its_members_are_not_laid_out_on_their_own() {
    // What follows a container: the members ride with the container, so the layout places the container and the shape outside it, and never the members apart from it.
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    let b = drop_shape(&mut s, "rectangle", 4.0, 8.0);
    let outside = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    let made = run(&mut s, "container.add", json!({"ids": [a, b], "heading": "Stage"}));
    let container = id_of(&made);
    let rel = |d: &Document| (centre(d, b).0 - centre(d, a).0, centre(d, b).1 - centre(d, a).1);
    let inside = rel(doc(&s));
    let r = run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "left_to_right", "spacing": 1.0}));
    assert_eq!(r["nodes"], 2, "the container and the shape outside it: {r}");
    assert_eq!(r["followers"], 2, "{r}");
    let after = rel(doc(&s));
    assert!(near(after.0, inside.0) && near(after.1, inside.1), "the members kept their places in the container: {inside:?} {after:?}");
    assert_eq!(overlap(doc(&s), &[container, outside]), None);
}

#[test]
fn the_page_cells_are_the_ones_the_specifications_name_and_a_second_call_keeps_what_it_is_not_given() {
    let mut s = blank_session();
    chain(&mut s, 2);
    run(
        &mut s,
        "page.relayout",
        json!({"style": "hierarchy", "direction": "right_to_left", "alignment": "end", "spacing_x": 0.5, "spacing_y": 0.75, "block_x": 1.5, "block_y": 2.0, "depth": 2, "flip": 9, "connector_style": "straight", "appearance": "curved", "apply_routing": true, "enlarge_page": true}),
    );
    let d = doc(&s);
    for (name, want) in [
        ("PlaceStyle", 27.0),
        ("AvenueSizeX", 0.5),
        ("AvenueSizeY", 0.75),
        ("BlockSizeX", 1.5),
        ("BlockSizeY", 2.0),
        ("PlaceDepth", 2.0),
        ("PlaceFlip", 9.0),
        ("RouteStyle", 2.0),
        ("LineRouteExt", 2.0),
        ("ResizePage", 1.0),
    ] {
        assert_eq!(page_cell(d, name), Some(want), "{name}");
    }
    // The query says the same; a layout that names nothing keeps the page's own choice.
    let q = run(&mut s, "page.layout", json!({}));
    assert_eq!(
        (q["style"].as_str(), q["direction"].as_str(), q["alignment"].as_str()),
        (Some("hierarchy"), Some("right_to_left"), Some("end")),
        "{q}"
    );
    assert_eq!(
        (q["connector_style"].as_str(), q["appearance"].as_str(), q["enlarge_page"].as_bool()),
        (Some("straight"), Some("curved"), Some(true)),
        "{q}"
    );
    let again = run(&mut s, "page.relayout", json!({}));
    assert_eq!(again["place_style"], 27, "{again}");
    assert_eq!(again["moved"], 0, "{again}");
}

#[test]
fn apply_routing_gives_the_page_the_style_and_the_connectors_follow_it() {
    // The box ticked on a whole page writes the style on the page, and no connector holds one of its own.
    let mut s = blank_session();
    let (_, wires) = chain(&mut s, 3);
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "top_to_bottom", "connector_style": "straight", "apply_routing": true}));
    let d = doc(&s);
    assert_eq!(page_cell(d, "RouteStyle"), Some(2.0));
    for w in &wires {
        assert_eq!(number_or_zero(d, *w, "ShapeRouteStyle"), 0.0, "connector {w}");
    }
    // Straight: a connector with two glued ends is one leg from one to the other.
    assert_eq!(route(d, wires[0]).len(), 2, "{:?}", route(d, wires[0]));
}

#[test]
fn a_hostile_call_is_refused_in_words_and_changes_nothing() {
    let mut s = blank_session();
    chain(&mut s, 3);
    let before = snapshot(&s);
    for (params, words) in [
        (json!({"style": "tree"}), "`style` \"tree\""),
        (json!({"style": "radial", "direction": "top_to_bottom"}), "a radial layout has none"),
        (json!({"style": "flowchart", "alignment": "start"}), "`alignment` is for a hierarchy"),
        (json!({"spacing": -1.0}), "`spacing` must be a number of inches more than 0"),
        (json!({"spacing": 1.0e300}), "`spacing` must be a number of inches more than 0"),
        (json!({"depth": 4}), "`depth` must be a whole number from 0 to 3"),
        (json!({"flip": 16}), "`flip` must be a whole number from 0 to 15"),
        (json!({"connector_style": "wavy"}), "`connector_style`"),
        (json!({"appearance": "wavy"}), "`appearance`"),
        (json!({"apply_routing": "yes"}), "`apply_routing` must be true or false"),
        (json!({"ids": []}), "`ids`"),
        (json!({"ids": [999]}), "no shape 999"),
        (json!({"page": 7}), "there is no page 7"),
    ] {
        let e = s.execute("page.relayout", &params).unwrap_err().to_string();
        assert!(e.contains(words), "{params}: {e}");
        assert_eq!(snapshot(&s), before, "{params}: a refusal changes nothing");
    }
}

// ---- Auto Space -----------------------------------------------------------------------------------------------------------------

#[test]
fn auto_space_makes_the_gaps_between_columns_equal_to_the_spacing_and_keeps_the_rows() {
    // Shapes 1.5 wide at x = 1, 3, 8 (gaps 0.5 and 3.5) on one row, selected; the space asked is 1: the first stays, the others go to a gap of 1. Their y is kept (a row, so one group
    // along y).
    let mut s = blank_session();
    let shapes: Vec<u32> = [1.0, 3.0, 8.0].iter().map(|x| drop_shape(&mut s, "rectangle", *x, 4.0)).collect();
    let r = run(&mut s, "shape.autospace", json!({"ids": shapes, "horizontal": 1.0, "vertical": 1.0}));
    assert_eq!((r["columns"].as_u64(), r["rows"].as_u64(), r["moved"].as_u64()), (Some(3), Some(1), Some(2)), "{r}");
    let d = doc(&s);
    let at: Vec<P> = shapes.iter().map(|id| centre(d, *id)).collect();
    assert!(near(at[0].0, 1.0) && near(at[1].0 - at[0].0, 2.5) && near(at[2].0 - at[1].0, 2.5), "gaps of 1 between 1.5 wide: {at:?}");
    assert!(at.iter().all(|p| near(p.1, 4.0)), "the row keeps its y: {at:?}");
    // The same again is no edit.
    let steps = snapshot(&s).undo_steps;
    let again = run(&mut s, "shape.autospace", json!({"ids": shapes, "horizontal": 1.0, "vertical": 1.0}));
    assert_eq!(again["moved"], 0, "{again}");
    assert_eq!(snapshot(&s).undo_steps, steps);
}

#[test]
fn auto_space_leaves_a_data_graphic_with_its_shape_and_keeps_its_place_formulas() {
    // Three shapes 1 by 0.5 inches with gaps of 0.5 and 2 inches, each with a data graphic, joined by connectors (with nothing
    // selected only shapes joined by connectors are spaced). The page's spacing is 0.375; each shape is measured together with its graphic,
    // and each graphic follows its shape by its own formulas, which are not written.
    let mut s = blank_session();
    let shapes: Vec<u32> = [1.0, 2.5, 5.0]
        .iter()
        .map(|left| {
            let id = drop_shape(&mut s, "rectangle", left + 0.5, 4.0);
            run(&mut s, "shape.resize", json!({"id": id, "x": left, "y": 3.75, "width": 1.0, "height": 0.5}));
            run(
                &mut s,
                "shapedata.define",
                json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}),
            );
            id
        })
        .collect();
    let applied = run(&mut s, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": shapes, "field": "Progress"}));
    let graphics: Vec<u32> = applied["graphics"].as_array().unwrap().iter().map(|g| u32::try_from(g["graphic"].as_u64().unwrap()).unwrap()).collect();
    assert_eq!(graphics.len(), 3, "{applied}");
    for pair in shapes.windows(2) {
        join(&mut s, pair[0], pair[1]);
    }
    let formula = |d: &Document, id: u32, cell: &str| {
        let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
        match d.shape(&at).map(|shape| shape.sheet.lookup(&CellAddr::direct(cell))) {
            Some(Lookup::Found(c)) => c.formula.text().map(str::to_owned),
            _ => None,
        }
    };
    let offsets = |d: &Document| -> Vec<P> {
        graphics
            .iter()
            .zip(&shapes)
            .map(|(graphic, host)| {
                let (g, h) = (centre(d, *graphic), centre(d, *host));
                (g.0 - h.0, g.1 - h.1)
            })
            .collect()
    };
    let before = doc(&s);
    let held: Vec<(Option<String>, Option<String>)> =
        graphics.iter().map(|id| (formula(before, *id, "PinX"), formula(before, *id, "PinY"))).collect();
    assert!(held.iter().all(|(x, y)| x.is_some() && y.is_some()), "each graphic's place is a formula: {held:?}");
    let was = offsets(before);
    let first = with_graphic(before, shapes[0], graphics[0]).0;
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!(r["shapes"].as_u64(), Some(3), "the graphics are not shapes of the scope: {r}");
    let d = doc(&s);
    let b: Vec<_> = shapes.iter().zip(&graphics).map(|(shape, graphic)| with_graphic(d, *shape, *graphic)).collect();
    assert!(
        near(b[0].0, first) && near(b[1].0 - b[0].2, 0.375) && near(b[2].0 - b[1].2, 0.375),
        "the gaps go between each shape taken with its graphic, and the first stays: {b:?}"
    );
    let now = offsets(d);
    assert!(
        was.iter().zip(&now).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)),
        "each graphic keeps its offset from its shape: {was:?} became {now:?}"
    );
    for (graphic, (was_x, was_y)) in graphics.iter().zip(&held) {
        let after = (formula(d, *graphic, "PinX"), formula(d, *graphic, "PinY"));
        assert_eq!(&after, &(was_x.clone(), was_y.clone()), "graphic {graphic} keeps its place formulas");
    }
    // A selection that names the graphics too spaces the same three shapes to the same places: a data graphic is no shape of the scope, named or not.
    let spaced: Vec<P> = shapes.iter().map(|id| centre(doc(&s), *id)).collect();
    run(&mut s, "edit.undo", json!({}));
    let named: Vec<u32> = shapes.iter().chain(&graphics).copied().collect();
    let r = run(&mut s, "shape.autospace", json!({"ids": named}));
    assert_eq!(r["shapes"].as_u64(), Some(3), "the graphics named are not shapes of the scope: {r}");
    let again: Vec<P> = shapes.iter().map(|id| centre(doc(&s), *id)).collect();
    assert!(spaced.iter().zip(&again).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)), "{spaced:?} and {again:?}");
    let now = offsets(doc(&s));
    assert!(was.iter().zip(&now).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)), "each graphic keeps its offset: {was:?} became {now:?}");
}

#[test]
fn auto_space_takes_the_pages_spacing_when_none_is_given_and_spacing_options_sets_it() {
    let mut s = blank_session();
    let shapes: Vec<u32> = [1.0, 6.0].iter().map(|x| drop_shape(&mut s, "rectangle", *x, 4.0)).collect();
    let q = run(&mut s, "page.spacing", json!({"horizontal": 2.0, "vertical": 0.5}));
    assert_eq!((q["horizontal"].as_f64(), q["vertical"].as_f64()), (Some(2.0), Some(0.5)), "{q}");
    assert_eq!((page_cell(doc(&s), "AvenueSizeX"), page_cell(doc(&s), "AvenueSizeY")), (Some(2.0), Some(0.5)));
    run(&mut s, "shape.autospace", json!({"ids": shapes}));
    let d = doc(&s);
    assert!(
        near(centre(d, shapes[1]).0 - centre(d, shapes[0]).0, 3.5),
        "1.5 wide and a gap of 2: {:?}",
        (centre(d, shapes[0]), centre(d, shapes[1]))
    );
    // A value the page holds is no edit; nothing given, or 0, is refused.
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "page.spacing", json!({"horizontal": 2.0}));
    assert_eq!(snapshot(&s).undo_steps, steps);
    for params in [json!({}), json!({"horizontal": 0.0}), json!({"vertical": -1.0})] {
        assert!(s.execute("page.spacing", &params).is_err(), "{params}");
    }
}

#[test]
fn auto_space_spaces_rows_from_the_top_and_leaves_a_shape_on_a_locked_layer() {
    // A column of three joined each to the next, nothing selected: the middle one is on a locked layer, and the other two are still joined by a connector (to it), so they are spaced.
    // The gap between the top and the bottom one is 3 (7.5 to 4.5), within 4 x the space asked, so it closes ((i): a gap wider than 4 x the space would be kept).
    let mut s = blank_session();
    let shapes: Vec<u32> = [8.0, 6.0, 4.0].iter().map(|y| drop_shape(&mut s, "rectangle", 3.0, *y)).collect();
    join(&mut s, shapes[0], shapes[1]);
    join(&mut s, shapes[1], shapes[2]);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [shapes[1]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let r = run(&mut s, "shape.autospace", json!({"vertical": 1.0}));
    assert_eq!(r["locked"], json!([shapes[1]]), "{r}");
    let d = doc(&s);
    // The top shape stays at 8 (1 high); the locked one is not part of it; the bottom one goes up to a gap of 1 under the top: its middle at 8 - 1 - 1 = 6.
    assert!(
        near(centre(d, shapes[0]).1, 8.0) && near(centre(d, shapes[1]).1, 6.0) && near(centre(d, shapes[2]).1, 6.0),
        "{:?}",
        shapes.iter().map(|id| centre(d, *id)).collect::<Vec<_>>()
    );
}

// ---- Auto Space with nothing selected: only the shapes joined by connectors ----------------------------------------------------------------------------------------------

/// Three squares of 1 inch centred at x = 2, 3.5 and 6.5 on y = 5, so the gaps are 0.5 and 2 inches (the starting squares).
fn three_squares(s: &mut Session) -> Vec<u32> {
    [2.0, 3.5, 6.5]
        .iter()
        .map(|x| {
            let id = drop_shape(s, "rectangle", *x, 5.0);
            run(s, "shape.resize", json!({"id": id, "x": x - 0.5, "y": 4.5, "width": 1.0, "height": 1.0}));
            id
        })
        .collect()
}

/// A connector glued from shape `a` to shape `b`, each end at the shape's connection point nearest the other.
pub(crate) fn join(s: &mut Session, a: u32, b: u32) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})))
}

/// The x of the middle of each shape.
fn xs(d: &Document, ids: &[u32]) -> Vec<f64> {
    ids.iter().map(|id| centre(d, *id).0).collect()
}

fn at_x(d: &Document, ids: &[u32], want: &[f64]) -> bool {
    let have = xs(d, ids);
    have.len() == want.len() && have.iter().zip(want).all(|(a, b)| near(*a, *b))
}

/// What a call that changes nothing leaves as it was: the drawing, the undo and redo lists and the revision (the journal notes every call, so it is not one of them).
pub(crate) fn marks(s: &Session) -> (Option<Document>, usize, usize, u64) {
    let shot = snapshot(s);
    (shot.document, shot.undo_steps, shot.redo_steps, shot.revision)
}

/// The `Connect` rows of a connector on page 1: the end's cell and the shape it is glued to.
pub(crate) fn glue_of(d: &Document, wire: u32) -> Vec<(Option<String>, u32)> {
    d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == wire).map(|c| (c.from_cell.as_deref().map(str::to_owned), c.to_sheet)).collect()
}

#[test]
fn auto_space_with_nothing_selected_leaves_unconnected_shapes_where_they_are_and_makes_no_undo_step() {
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    let before = marks(&s);
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(0), Some(0)), "no shape is joined by a connector: {r}");
    assert!(at_x(doc(&s), &squares, &[2.0, 3.5, 6.5]), "{:?}", xs(doc(&s), &squares));
    assert_eq!(marks(&s), before, "nothing moved: the drawing, the undo list and the revision are as they were");
}

#[test]
fn auto_space_with_nothing_selected_spaces_a_chain_joined_by_connectors_and_keeps_it_glued() {
    let mut s = us_page(0.375);
    let squares = three_squares(&mut s);
    let wires = [join(&mut s, squares[0], squares[1]), join(&mut s, squares[1], squares[2])];
    let steps = snapshot(&s).undo_steps;
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(3), Some(2)), "{r}");
    let d = doc(&s);
    // (i), case A: the leftmost stays, the 0.5-inch gap becomes the page's spacing, 0.375 inch, and the 2-inch gap (over 4 x 0.375) is kept, the third square moving
    // along with the second.
    assert!(at_x(d, &squares, &[2.0, 3.375, 6.375]), "{:?}", xs(d, &squares));
    assert!(squares.iter().all(|id| near(centre(d, *id).1, 5.0)), "the row keeps its y");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    let on = |p: P, b: (f64, f64, f64, f64)| p.0 >= b.0 - 1e-6 && p.0 <= b.2 + 1e-6 && p.1 >= b.1 - 1e-6 && p.1 <= b.3 + 1e-6;
    for (i, wire) in wires.iter().enumerate() {
        let glued = glue_of(d, *wire);
        assert!(
            glued.contains(&(Some("BeginX".to_owned()), squares[i])) && glued.contains(&(Some("EndX".to_owned()), squares[i + 1])),
            "connector {wire} stays glued: {glued:?}"
        );
        let path = route(d, *wire);
        let (a, b) = (bounds(d, squares[i]), bounds(d, squares[i + 1]));
        assert!(on(path[0], a) && on(*path.last().unwrap(), b), "connector {wire} runs from its shape to the next: {path:?} {a:?} {b:?}");
    }
    // The same again moves nothing and is no step.
    let before = marks(&s);
    assert_eq!(run(&mut s, "shape.autospace", json!({}))["moved"], 0);
    assert_eq!(marks(&s), before);
}

#[test]
fn auto_space_with_nothing_selected_spaces_a_joined_pair_and_leaves_a_loose_shape() {
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    join(&mut s, squares[0], squares[1]);
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(2), Some(1)), "only the pair takes part: {r}");
    assert!(at_x(doc(&s), &squares, &[2.0, 3.375, 6.5]), "the pair is spaced and the loose square stays: {:?}", xs(doc(&s), &squares));
}

#[test]
fn a_shape_glued_only_to_itself_and_connectors_with_a_free_end_join_no_shapes() {
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    // Both ends of one connector on the first square; one end of another on the second, its other end free; and a third with no end glued, under the squares.
    let looped = id_of(&run(&mut s, "connector.add", json!({"from": {"id": squares[0], "point": 1}, "to": {"id": squares[0], "point": 3}})));
    let dangling = id_of(&run(&mut s, "connector.add", json!({"from": {"id": squares[1]}, "to": {"x": 3.5, "y": 8.0}})));
    let free = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 2.0, "y": 2.0}, "to": {"x": 6.5, "y": 2.0}})));
    let d = doc(&s);
    assert_eq!(glue_of(d, looped).iter().filter(|(_, to)| *to == squares[0]).count(), 2, "both ends on the first square: {:?}", glue_of(d, looped));
    assert_eq!(glue_of(d, dangling).len(), 1, "one end glued: {:?}", glue_of(d, dangling));
    assert!(glue_of(d, free).is_empty(), "no end glued: {:?}", glue_of(d, free));
    let before = marks(&s);
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(0), Some(0)), "{r}");
    assert!(at_x(doc(&s), &squares, &[2.0, 3.5, 6.5]), "{:?}", xs(doc(&s), &squares));
    assert_eq!(marks(&s), before, "nothing moved, and no undo step");
}

/// The box of a shape taken together with its data graphic: left, bottom, right, top.
fn with_graphic(d: &Document, shape: u32, graphic: u32) -> (f64, f64, f64, f64) {
    let (a, b) = (bounds(d, shape), bounds(d, graphic));
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}

/// The formula a cell of a shape of page 1 holds on its own sheet.
fn formula_of(d: &Document, id: u32, cell: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id)?;
    match d.shape(&at).map(|shape| shape.sheet.lookup(&CellAddr::direct(cell))) {
        Some(Lookup::Found(c)) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

/// Gives each of `shapes` (1 inch wide) a data graphic (Estuary Gauge on a number field), standing under it by its own formulas, and makes each graphic run from `left` inches before
/// its shape's left edge to `right` inches past its right edge: its `Width` is written, and its `PinX` formula is moved by half the difference, so that it still follows its shape.
/// → the graphics, in the order of the shapes.
pub(crate) fn graphics_reaching(s: &mut Session, shapes: &[u32], left: f64, right: f64) -> Vec<u32> {
    for id in shapes {
        run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}));
    }
    let applied = run(s, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": shapes, "field": "Progress"}));
    let graphics: Vec<u32> = applied["graphics"].as_array().unwrap().iter().map(|g| u32::try_from(g["graphic"].as_u64().unwrap()).unwrap()).collect();
    assert_eq!(graphics.len(), shapes.len(), "{applied}");
    for graphic in &graphics {
        let pin = formula_of(doc(s), *graphic, "PinX").unwrap_or_else(|| panic!("graphic {graphic} stands by a PinX formula"));
        run(s, "sheet.set_cell", json!({"id": graphic, "cell": "Width", "formula": format!("{} in", left + 1.0 + right)}));
        run(s, "sheet.set_cell", json!({"id": graphic, "cell": "PinX", "formula": format!("{pin}+{} in", (right - left) / 2.0)}));
    }
    for (shape, graphic) in shapes.iter().zip(&graphics) {
        let (a, b) = (bounds(doc(s), *shape), bounds(doc(s), *graphic));
        assert!(
            near(b.0, a.0 - left) && near(b.2, a.2 + right),
            "graphic {graphic} runs from {left} before to {right} past shape {shape}: {b:?} {a:?}"
        );
    }
    graphics
}

/// Each graphic's middle less its shape's.
fn offsets_of(d: &Document, shapes: &[u32], graphics: &[u32]) -> Vec<P> {
    shapes
        .iter()
        .zip(graphics)
        .map(|(shape, graphic)| {
            let (a, b) = (centre(d, *shape), centre(d, *graphic));
            (b.0 - a.0, b.1 - a.1)
        })
        .collect()
}

fn same_offsets(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| near(p.0, q.0) && near(p.1, q.1))
}

#[test]
fn auto_space_measures_each_shape_with_its_data_graphic_case_c() {
    // On the case C: the three squares joined in a chain, each graphic reaching 1.3125 inches past its square's right edge
    // and not past its left, nothing selected. The gap goes from each graphic's right end to the next square's left edge: 0.375 + 1.3125 = 1.6875 inches between the squares.
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    join(&mut s, squares[0], squares[1]);
    join(&mut s, squares[1], squares[2]);
    let graphics = graphics_reaching(&mut s, &squares, 0.0, 1.3125);
    let was = offsets_of(doc(&s), &squares, &graphics);
    let steps = snapshot(&s).undo_steps;
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(3), Some(2)), "the graphics are not shapes of the scope: {r}");
    let d = doc(&s);
    assert!(at_x(d, &squares, &[2.0, 4.6875, 7.375]), "{:?}", xs(d, &squares));
    for i in 0..2 {
        let (graphic, next) = (bounds(d, graphics[i]), bounds(d, squares[i + 1]));
        assert!(near(next.0 - graphic.2, 0.375), "0.375 from graphic {} to square {}: {graphic:?} {next:?}", graphics[i], squares[i + 1]);
    }
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert!(same_offsets(&was, &offsets_of(d, &squares, &graphics)), "each graphic keeps its offset from its square");
    assert!(
        graphics.iter().all(|g| formula_of(d, *g, "PinX").is_some() && formula_of(d, *g, "PinY").is_some()),
        "the graphics still stand by their formulas"
    );
}

#[test]
fn auto_space_measures_a_selection_with_its_data_graphics_too() {
    // For a selection (14.2 keeps a selection spaced, connected or not): three loose squares with the graphics of case C, all selected.
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    let graphics = graphics_reaching(&mut s, &squares, 0.0, 1.3125);
    let was = offsets_of(doc(&s), &squares, &graphics);
    let r = run(&mut s, "shape.autospace", json!({"ids": squares}));
    assert_eq!(r["shapes"].as_u64(), Some(3), "{r}");
    let d = doc(&s);
    assert!(at_x(d, &squares, &[2.0, 4.6875, 7.375]), "{:?}", xs(d, &squares));
    assert!(same_offsets(&was, &offsets_of(d, &squares, &graphics)));
}

#[test]
fn auto_space_counts_a_graphic_that_sticks_out_on_the_left_from_its_left_edge() {
    // Each graphic runs from 0.5 inch before its square's left edge to the square's right edge. The chain, nothing selected: the gap goes from the box before to the next graphic's
    // left edge. The second graphic's left edge goes from 2.5 to 2.5 + 0.375 = 2.875, so its square to 3.375..4.375 (centre 3.875); the third graphic's to 4.375 + 0.375 = 4.75, so its
    // square to 5.25..6.25 (centre 5.75).
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    join(&mut s, squares[0], squares[1]);
    join(&mut s, squares[1], squares[2]);
    let graphics = graphics_reaching(&mut s, &squares, 0.5, 0.0);
    run(&mut s, "shape.autospace", json!({}));
    let d = doc(&s);
    assert!(at_x(d, &squares, &[2.0, 3.875, 5.75]), "{:?}", xs(d, &squares));
    for i in 0..2 {
        let (before, graphic) = (bounds(d, squares[i]), bounds(d, graphics[i + 1]));
        assert!(near(graphic.0 - before.2, 0.375), "0.375 from square {} to graphic {}: {before:?} {graphic:?}", squares[i], graphics[i + 1]);
    }
}

#[test]
fn auto_space_spaces_a_selection_of_unconnected_shapes_as_before() {
    let mut s = blank_session();
    let squares = three_squares(&mut s);
    let steps = snapshot(&s).undo_steps;
    let r = run(&mut s, "shape.autospace", json!({"ids": squares}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64()), (Some(3), Some(2)), "{r}");
    assert!(at_x(doc(&s), &squares, &[2.0, 3.375, 4.75]), "a selection is spaced, connected or not: {:?}", xs(doc(&s), &squares));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
}

// ----: a chain keeps its wide gaps, and a part-selected chain is spaced around its selection ---------

/// A blank drawing in US units whose page spacing is pinned to `spacing` inches on both axes: the vectors are in inches at a given spacing, and a new drawing's units and spacing must
/// not be left to the system the tests run on.
pub(crate) fn us_page(spacing: f64) -> Session {
    let mut s = blank_session();
    run(&mut s, "page.spacing", json!({"horizontal": spacing, "vertical": spacing}));
    assert!(near(diacraft_engine::draw::units_per_inch(doc(&s), 1), 1.0), "a US drawing: one drawing unit to the inch");
    let layout = run(&mut s, "page.layout", json!({}));
    assert_eq!((layout["spacing"]["x"].as_f64(), layout["spacing"]["y"].as_f64()), (Some(spacing), Some(spacing)), "the page's spacing: {layout}");
    s
}

/// Squares of `size` inches, one centred at each point of `at`.
pub(crate) fn squares(s: &mut Session, at: &[P], size: f64) -> Vec<u32> {
    at.iter()
        .map(|&(x, y)| {
            let id = drop_shape(s, "rectangle", x, y);
            run(s, "shape.resize", json!({"id": id, "x": x - size / 2.0, "y": y - size / 2.0, "width": size, "height": size}));
            id
        })
        .collect()
}

/// Points on one row at `y`.
fn on_row(xs: &[f64], y: f64) -> Vec<P> {
    xs.iter().map(|x| (*x, y)).collect()
}

/// The middle of each shape.
pub(crate) fn centres(d: &Document, ids: &[u32]) -> Vec<P> {
    ids.iter().map(|id| centre(d, *id)).collect()
}

pub(crate) fn same_places(have: &[P], want: &[P]) -> bool {
    have.len() == want.len() && have.iter().zip(want).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1))
}

/// One vector: squares of `size` inches centred at `from`, joined in a chain from each to the next by connectors glued at both ends, the page's
/// spacing `spacing`, and Auto Space with nothing selected (`select` `None`) or with the squares `select` names selected (the connectors not). Expect the middles `to`, one undo step
/// when a square moved and none when nothing did, and each connector still glued to its two squares.
fn chain_case(spacing: f64, size: f64, from: &[P], select: Option<&[usize]>, to: &[P]) {
    let mut s = us_page(spacing);
    let ids = squares(&mut s, from, size);
    let wires: Vec<u32> = ids.windows(2).map(|w| join(&mut s, w[0], w[1])).collect();
    let params = match select {
        None => json!({}),
        Some(which) => json!({"ids": which.iter().map(|i| ids[*i]).collect::<Vec<u32>>()}),
    };
    let before = marks(&s);
    let r = run(&mut s, "shape.autospace", params);
    let d = doc(&s);
    let have = centres(d, &ids);
    assert!(same_places(&have, to), "squares of {size} at {from:?}, spacing {spacing}, selected {select:?}: expected {to:?}, have {have:?} ({r})");
    if same_places(from, to) {
        assert_eq!(marks(&s), before, "nothing moved: no undo step ({from:?}, spacing {spacing})");
    } else {
        assert_eq!(snapshot(&s).undo_steps, before.1 + 1, "one undo step ({from:?}, spacing {spacing})");
    }
    for (i, wire) in wires.iter().enumerate() {
        let glued = glue_of(d, *wire);
        assert!(
            glued.contains(&(Some("BeginX".to_owned()), ids[i])) && glued.contains(&(Some("EndX".to_owned()), ids[i + 1])),
            "connector {wire} stays glued: {glued:?}"
        );
    }
}

#[test]
fn v13_with_nothing_selected_a_gap_of_at_most_four_spacings_closes_and_a_wider_one_is_kept() {
    // (i) at 0.375: the line is 1.5 inches, the boundary closing; a kept gap moves along with the square before it.
    for (third, want) in [(6.0, 4.75), (6.1, 5.975), (6.2, 6.075), (6.25, 6.125), (6.5, 6.375)] {
        chain_case(0.375, 1.0, &on_row(&[2.0, 3.5, third], 5.0), None, &on_row(&[2.0, 3.375, want], 5.0));
    }
}

#[test]
fn v14_at_a_half_inch_spacing_the_line_is_two_inches_and_a_call_that_moves_nothing_is_no_step() {
    for (third, want) in [(6.25, 5.0), (6.45, 5.0), (6.5, 5.0), (6.55, 6.55), (6.75, 6.75)] {
        chain_case(0.5, 1.0, &on_row(&[2.0, 3.5, third], 5.0), None, &on_row(&[2.0, 3.5, want], 5.0));
    }
}

#[test]
fn v15_the_line_does_not_grow_with_the_shapes_size() {
    for (third, want) in [(7.025, 5.875), (7.175, 7.05), (7.375, 7.25)] {
        chain_case(0.375, 2.0, &on_row(&[1.125, 3.625, third], 5.0), None, &on_row(&[1.125, 3.5, want], 5.0));
    }
}

#[test]
fn v16_a_connected_column_is_packed_from_the_top() {
    let column = |ys: &[f64]| ys.iter().map(|y| (3.5, *y)).collect::<Vec<P>>();
    chain_case(0.375, 1.0, &column(&[8.0, 6.5, 4.0]), None, &column(&[8.0, 6.625, 5.25]));
    // Not measured, ours as written: a column's gap wider than 4 x spacing is kept, as along x.
    chain_case(0.375, 1.0, &column(&[8.0, 6.5, 3.5]), None, &column(&[8.0, 6.625, 3.625]));
}

#[test]
fn v17_a_chain_a_little_off_the_row_moves_along_x_only() {
    chain_case(0.375, 1.0, &[(2.0, 5.0), (3.5, 5.25), (6.5, 5.0)], None, &[(2.0, 5.0), (3.375, 5.25), (6.375, 5.0)]);
}

#[test]
fn v18_a_part_selected_chain_closes_the_selected_gaps_and_keeps_the_others() {
    let from = on_row(&[2.0, 3.5, 6.5], 5.0);
    chain_case(0.375, 1.0, &from, Some(&[0, 1, 2]), &on_row(&[2.0, 3.375, 4.75], 5.0));
    chain_case(0.375, 1.0, &from, Some(&[0, 1]), &on_row(&[2.0, 3.375, 6.375], 5.0));
    chain_case(0.375, 1.0, &from, Some(&[1, 2]), &on_row(&[2.0, 3.375, 4.75], 5.0));
}

#[test]
fn v19_an_unselected_square_keeps_a_gap_that_would_close_with_nothing_selected() {
    chain_case(0.375, 1.0, &on_row(&[2.0, 3.5, 6.5, 8.0], 5.0), Some(&[1, 2]), &on_row(&[2.0, 3.375, 4.75, 6.25], 5.0));
    chain_case(0.375, 1.0, &on_row(&[2.0, 3.5, 5.0, 6.5], 5.0), Some(&[0, 2]), &on_row(&[2.0, 3.5, 4.875, 6.375], 5.0));
}

#[test]
fn a_chain_whose_connectors_run_against_the_row_is_spaced_in_the_order_along_the_row() {
    // Not measured, ours as written: the connectors run from the right square to the left, and the order along the axis decides.
    chain_case(0.375, 1.0, &on_row(&[6.5, 3.5, 2.0], 5.0), None, &on_row(&[6.375, 3.375, 2.0], 5.0));
}

#[test]
fn a_branched_chain_is_spaced_by_its_groups_in_order_along_each_axis() {
    // Not measured, ours as written: squares at x 2, 3.5 and 6.5 on y 5 and a fourth over the second at y 8, the second joined to each of the others. The columns are
    // the first, the second with the fourth, and the third (gaps 0.5 and 2); the rows are the fourth, then the other three (a gap of 2). So x 2, 3.375, 6.375 and 3.375, and no y moves.
    let mut s = us_page(0.375);
    let ids = squares(&mut s, &[(2.0, 5.0), (3.5, 5.0), (6.5, 5.0), (3.5, 8.0)], 1.0);
    for other in [ids[0], ids[2], ids[3]] {
        join(&mut s, ids[1], other);
    }
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!((r["columns"].as_u64(), r["rows"].as_u64()), (Some(3), Some(2)), "{r}");
    let have = centres(doc(&s), &ids);
    assert!(same_places(&have, &[(2.0, 5.0), (3.375, 5.0), (6.375, 5.0), (3.375, 8.0)]), "{have:?}");
}

#[test]
fn selected_loose_shapes_stay_and_a_group_with_a_selected_shape_counts_as_selected() {
    // Ours, since no case mixed them ((ii)): the chain of V18 and a loose square at x 9, the right two of the chain and the loose square selected. The chain is spaced
    // around its selection and the loose square is not moved.
    let mut s = us_page(0.375);
    let ids = squares(&mut s, &on_row(&[2.0, 3.5, 6.5, 9.0], 5.0), 1.0);
    join(&mut s, ids[0], ids[1]);
    join(&mut s, ids[1], ids[2]);
    let r = run(&mut s, "shape.autospace", json!({"ids": [ids[1], ids[2], ids[3]]}));
    let have = centres(doc(&s), &ids);
    assert!(same_places(&have, &on_row(&[2.0, 3.375, 4.75, 9.0], 5.0)), "{have:?} ({r})");
    // A fourth square over the third, joined to it, and only the fourth selected: the third column holds a selected and an unselected square, so it closes its 2-inch gap; the second
    // keeps its 0.5. Along y the fourth's row is first and stays, and the row of the other three, with no selected square, keeps its gap.
    let mut s = us_page(0.375);
    let ids = squares(&mut s, &[(2.0, 5.0), (3.5, 5.0), (6.5, 5.0), (6.5, 7.0)], 1.0);
    join(&mut s, ids[0], ids[1]);
    join(&mut s, ids[1], ids[2]);
    join(&mut s, ids[2], ids[3]);
    let r = run(&mut s, "shape.autospace", json!({"ids": [ids[3]]}));
    let have = centres(doc(&s), &ids);
    assert!(same_places(&have, &[(2.0, 5.0), (3.5, 5.0), (4.875, 5.0), (4.875, 7.0)]), "{have:?} ({r})");
}

#[test]
fn avoid_page_breaks_is_a_page_cell_and_auto_space_leaves_no_shape_across_a_break() {
    // The page is two sheets across (20 wide, 7.5 high: one sheet down) with one break at `at`. The second shape is 0.5 from the first; asked for a gap of 2 auto space puts it
    // from `at - 0.25` to `at + 1.25`, across the break, and with Avoid Page Breaks on it goes off it, to the right, the nearer side.
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 20.0, "height": 7.5}));
    let breaks = run(&mut s, "page.breaks", json!({}));
    let x = breaks["x"].as_array().unwrap();
    assert_eq!((x.len(), breaks["y"].as_array().unwrap().len()), (1, 0), "two sheets across and one down, one break: {breaks}");
    let at = x[0].as_f64().unwrap();
    let shapes: Vec<u32> = [at - 3.0, at - 1.0].iter().map(|x| drop_shape(&mut s, "rectangle", *x, 4.0)).collect();
    run(&mut s, "shape.autospace", json!({"ids": shapes, "horizontal": 2.0}));
    let across = |d: &Document, id: u32| {
        let b = bounds(d, id);
        b.0 < at - 1e-6 && b.2 > at + 1e-6
    };
    assert!(across(doc(&s), shapes[1]), "with no box ticked the second shape is across the break: {:?}", bounds(doc(&s), shapes[1]));
    run(&mut s, "edit.undo", json!({}));
    let r = run(&mut s, "page.avoid_page_breaks", json!({"on": true}));
    assert_eq!(r["on"], true);
    assert_eq!(page_cell(doc(&s), "AvoidPageBreaks"), Some(1.0));
    run(&mut s, "shape.autospace", json!({"ids": shapes, "horizontal": 2.0}));
    let b = bounds(doc(&s), shapes[1]);
    assert!(!across(doc(&s), shapes[1]) && !across(doc(&s), shapes[0]), "{:?}", shapes.iter().map(|id| bounds(doc(&s), *id)).collect::<Vec<_>>());
    assert!(near(b.0, at + 0.05), "the nearer side is the right one, and the break is a twentieth of an inch from the shape: {b:?} at {at}");
}

#[test]
fn move_off_page_breaks_moves_a_shape_across_a_break_to_the_nearer_side_and_leaves_the_rest() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 20.0, "height": 7.5}));
    let at = run(&mut s, "page.breaks", json!({}))["x"][0].as_f64().unwrap();
    let across = drop_shape(&mut s, "rectangle", at + 0.2, 4.0);
    let clear = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let r = run(&mut s, "shape.move_off_page_breaks", json!({}));
    assert_eq!((r["shapes"].as_u64(), r["moved"].as_u64(), r["too_large"].as_u64()), (Some(2), Some(1), Some(0)), "{r}");
    let d = doc(&s);
    let b = bounds(d, across);
    assert!(b.0 >= at + 0.04 && b.0 < at + 0.06, "the left edge is a twentieth of an inch right of the break: {b:?} at {at}");
    assert!(near(centre(d, clear).0, 2.0), "the other shape is not touched");
    let steps = snapshot(&s).undo_steps;
    assert_eq!(run(&mut s, "shape.move_off_page_breaks", json!({}))["moved"], 0);
    assert_eq!(snapshot(&s).undo_steps, steps, "nothing to move is no edit");
}

#[test]
fn a_page_that_is_one_sheet_has_no_breaks_and_the_box_is_a_setting_that_is_no_undo_step() {
    let mut s = blank_session();
    let breaks = run(&mut s, "page.breaks", json!({}));
    assert_eq!((breaks["x"].as_array().map(Vec::len), breaks["y"].as_array().map(Vec::len)), (Some(0), Some(0)), "{breaks}");
    assert_eq!(run(&mut s, "page_breaks.settings", json!({}))["on"], false, "a drawing that holds nothing has them off");
    let steps = snapshot(&s).undo_steps;
    let r = run(&mut s, "page_breaks.set", json!({"on": true}));
    assert_eq!((r["on"].as_bool(), r["held"].as_bool()), (Some(true), Some(true)), "{r}");
    assert_eq!(snapshot(&s).undo_steps, steps, "no undo step");
    assert!(s.is_dirty(), "but the drawing is changed");
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "page_breaks.settings", json!({}))["on"], true, "undo leaves the box where it was turned");
    run(&mut s, "page_breaks.set", json!({"on": false}));
    assert!(s.document().unwrap().diacraft.is_none(), "off takes the data out again");
    let e = s.execute("page_breaks.set", &json!({})).unwrap_err().to_string();
    assert!(e.contains("`on`"), "{e}");
}

// ---- Auto Size and the page breaks agree on the sheets -----------------------------------------------------------------------

/// "with Auto Size on, working past the edge extends the page, **page breaks show the sheet divisions**, and **paper size and
/// orientation set those divisions**". A shape put past the edge grows the page by whole sheets of its printer paper (`page.auto_size`), the breaks of the grown page
/// (`page.breaks`) are the borders of those sheets, and the printer paper and the way it is held (`page.paper`) set where they fall.
#[test]
fn auto_size_grows_the_page_by_whole_sheets_and_the_page_breaks_show_their_borders() {
    let mut s = borderless_session();
    let one_sheet = run(&mut s, "page.breaks", json!({}));
    assert_eq!(
        (one_sheet["x"].as_array().map(Vec::len), one_sheet["y"].as_array().map(Vec::len)),
        (Some(0), Some(0)),
        "a page that is one sheet has no breaks: {one_sheet}"
    );
    run(&mut s, "page.auto_size", json!({"on": true}));
    // A shape whose box reaches 13 inches across a page 11 wide: the page takes a whole sheet more, and nothing else.
    drop_shape(&mut s, "rectangle", 12.25, 4.0);
    assert_eq!((page_cell(doc(&s), "PageWidth"), page_cell(doc(&s), "PageHeight")), (Some(22.0), Some(8.5)), "a sheet of 11 inches more, whole");
    let landscape = run(&mut s, "page.breaks", json!({}));
    let (x, y) = (landscape["x"].as_array().unwrap(), landscape["y"].as_array().unwrap());
    assert_eq!((x.len(), y.len()), (1, 0), "two sheets across and one down, so one break: {landscape}");
    let at = x[0].as_f64().unwrap();
    assert!(at > 9.0 && at < 11.0 + 1.0e-6, "the break is the border of the first sheet, inside the first 11 inches: {at}");
    // The paper held the other way: the sheets are narrower and taller, so more of them run across the same page.
    run(&mut s, "page.paper", json!({"orientation": "portrait"}));
    let portrait = run(&mut s, "page.breaks", json!({}));
    let across = portrait["x"].as_array().unwrap().len();
    assert!(across > x.len(), "portrait sheets are narrower, so more breaks across the 22 inches: {portrait} against {landscape}");
    assert!(portrait["x"][0].as_f64().unwrap() < at, "and the first falls sooner: {portrait}");
    // The page itself did not change: the paper decides the divisions, not the size.
    assert_eq!(page_cell(doc(&s), "PageWidth"), Some(22.0));
    assert_eq!(check_session(&s), Ok(()));
}

/// Auto Space counts against the most a layout places only the shapes it keeps, so a page of loose shapes past that count, with nothing to lay out, is not
/// refused.
#[test]
fn auto_space_does_not_refuse_a_page_of_more_loose_shapes_than_a_layout_places() {
    let mut d = diacraft_testkit::fixtures::blank_document();
    let page = std::sync::Arc::make_mut(d.pages.get_mut(0).unwrap());
    let mut shapes = Vec::new();
    for k in 1..=u32::try_from(diacraft_engine::draw::relayout::MAX_NODES + 1).unwrap() {
        let mut shape = diacraft_doc::Shape::new(k);
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        let (x, y) = (f64::from(k % 200) * 0.5, f64::from(k / 200) * 0.5);
        for (name, value) in [("PinX", x), ("PinY", y), ("Width", 0.2), ("Height", 0.2), ("LocPinX", 0.1), ("LocPinY", 0.1)] {
            sheet.cells.insert(
                diacraft_doc::CellName::new(name),
                diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&value.to_string())).with_unit("IN"),
            );
        }
        shapes.push(std::sync::Arc::new(shape));
    }
    page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
    let mut s = Session::with_test_document(d).unwrap();
    let r = run(&mut s, "shape.autospace", json!({}));
    assert_eq!(r["moved"], 0, "{r}");
}
