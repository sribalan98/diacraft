//! Data > Data Graphics > Auto Space is Home > Arrange > Position > Auto Space. The pointer is given to egui as a
//! person's would be; what is checked is the drawing the commands changed and what the window drew. A data graphic stays with its shape and keeps its place formulas.
//! With nothing selected both controls space only the shapes joined by connectors: loose shapes stay and no undo step is made, and a
//! selection is spaced connected or not. Both measure each shape together with its data graphic. With nothing selected a chain keeps
//! its gaps wider than 4 x the spacing, and a part-selected chain is spaced around its selection.

use diacraft_doc::{CellAddr, Lookup, Owner};
use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, press, run_command};

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

fn run(w: &mut Window, id: &str, params: serde_json::Value) -> serde_json::Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

/// The middle of a shape or graphic on page 1, in inches.
fn centre(w: &Window, id: u32) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let c = diacraft_engine::draw::shape_corners(doc, 1, id).unwrap();
    (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

/// The box of a shape on page 1, in inches: left, bottom, right, top.
fn bounds(w: &Window, id: u32) -> (f64, f64, f64, f64) {
    let doc = w.state().session().document().unwrap();
    let c = diacraft_engine::draw::shape_corners(doc, 1, id).unwrap();
    let (xs, ys) = (c.iter().map(|p| p.0), c.iter().map(|p| p.1));
    (
        xs.clone().fold(f64::INFINITY, f64::min),
        ys.clone().fold(f64::INFINITY, f64::min),
        xs.fold(f64::NEG_INFINITY, f64::max),
        ys.fold(f64::NEG_INFINITY, f64::max),
    )
}

/// The box of a shape taken together with its data graphic.
fn with_graphic(w: &Window, shape: u32, graphic: u32) -> (f64, f64, f64, f64) {
    let (a, b) = (bounds(w, shape), bounds(w, graphic));
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}

/// The formula a cell of a shape holds, on the shape itself.
fn formula(w: &Window, id: u32, cell: &str) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id)?;
    match doc.shape(&at).map(|shape| shape.sheet.lookup(&CellAddr::direct(cell))) {
        Some(Lookup::Found(c)) => c.formula.text().map(str::to_owned),
        _ => None,
    }
}

/// The place of each graphic less the place of its shape, which is what the formulas keep.
fn offsets(w: &Window, graphics: &[u32], shapes: &[u32]) -> Vec<(f64, f64)> {
    graphics
        .iter()
        .zip(shapes)
        .map(|(graphic, shape)| {
            let (g, s) = (centre(w, *graphic), centre(w, *shape));
            (g.0 - s.0, g.1 - s.1)
        })
        .collect()
}

/// A connector glued from shape `a` to shape `b`.
fn join(w: &mut Window, a: u32, b: u32) {
    run(w, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
}

/// A window on the Data tab with three rectangles 1 by 0.5 inches with gaps of 0.5 and 2 inches, each with an Estuary Gauge on Shape Data Progress, joined by connectors from the first
/// to the second and the second to the third, and nothing selected. → the window, the shapes and the graphics.
fn window_with_graphics() -> (Window, [u32; 3], Vec<u32>) {
    let mut w = edit_window([1400.0, 900.0]);
    let mut shapes = [0_u32; 3];
    for (shape, left) in shapes.iter_mut().zip([1.0, 2.5, 5.0]) {
        let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": left + 0.5, "y": 4.0}))["id"].as_u64().unwrap() as u32;
        run(&mut w, "shape.resize", json!({"id": id, "x": left, "y": 3.75, "width": 1.0, "height": 0.5}));
        run(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}));
        *shape = id;
    }
    let applied = run(&mut w, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": shapes, "field": "Progress"}));
    let graphics: Vec<u32> = applied["graphics"].as_array().unwrap().iter().map(|g| g["graphic"].as_u64().unwrap() as u32).collect();
    assert_eq!(graphics.len(), 3, "{applied}");
    join(&mut w, shapes[0], shapes[1]);
    join(&mut w, shapes[1], shapes[2]);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    (w, shapes, graphics)
}

/// A window on the Data tab with three squares of 1 inch centred at x = 2, 3.5 and 6.5 on y = 5 (gaps of 0.5 and 2 inches), joined by no connector, and nothing selected.
fn window_with_loose_squares() -> (Window, [u32; 3]) {
    let mut w = edit_window([1400.0, 900.0]);
    let mut squares = [0_u32; 3];
    for (square, x) in squares.iter_mut().zip([2.0, 3.5, 6.5]) {
        let id = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0}))["id"].as_u64().unwrap() as u32;
        run(&mut w, "shape.resize", json!({"id": id, "x": x - 0.5, "y": 4.5, "width": 1.0, "height": 1.0}));
        *square = id;
    }
    // The vectors are in inches at a spacing of 0.375 inch: pin it, so that the page does not take another from the system the tests run on.
    run(&mut w, "page.spacing", json!({"horizontal": 0.375, "vertical": 0.375}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    (w, squares)
}

/// Home, Arrange, Position, Auto Space, clicked from the Home tab.
fn homes_auto_space(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Home"}));
    press(w, "ribbon.Home.PositionMenu");
    w.rest();
    click_on(w, "menu.AutoSpace");
}

fn near_all(have: &[(f64, f64)], xs: &[f64]) -> bool {
    have.len() == xs.len() && have.iter().zip(xs).all(|(p, x)| (p.0 - x).abs() < 1e-6 && (p.1 - 5.0).abs() < 1e-6)
}

fn places(w: &Window, ids: &[u32]) -> Vec<(f64, f64)> {
    ids.iter().map(|id| centre(w, *id)).collect()
}

#[test]
fn the_data_tabs_auto_space_spaces_the_shapes_like_homes_and_keeps_their_graphics() {
    let (mut w, shapes, graphics) = window_with_graphics();
    let was = offsets(&w, &graphics, &shapes);
    let held: Vec<(Option<String>, Option<String>)> = graphics.iter().map(|g| (formula(&w, *g, "PinX"), formula(&w, *g, "PinY"))).collect();
    assert!(held.iter().all(|(x, y)| x.is_some() && y.is_some()), "each graphic's place is a formula: {held:?}");
    let first = with_graphic(&w, shapes[0], graphics[0]).0;
    let steps = undo_steps(&w);
    press(&mut w, "ribbon.Data.SmartSpace");
    w.rest();
    assert_eq!(undo_steps(&w), steps + 1, "the Data tab's Auto Space is one undo step");
    let data = places(&w, &shapes);
    let b: Vec<_> = shapes.iter().zip(&graphics).map(|(shape, graphic)| with_graphic(&w, *shape, *graphic)).collect();
    assert!(
        (b[0].0 - first).abs() < 1e-6 && (b[1].0 - b[0].2 - 0.375).abs() < 1e-6 && (b[2].0 - b[1].2 - 0.375).abs() < 1e-6,
        "the leftmost stays and both gaps, between each shape taken with its graphic, become 0.375: {b:?}"
    );
    let now = offsets(&w, &graphics, &shapes);
    assert!(
        was.iter().zip(&now).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6),
        "each graphic stays with its shape: {was:?} became {now:?}"
    );
    for (graphic, (x, y)) in graphics.iter().zip(&held) {
        assert_eq!(
            &(formula(&w, *graphic, "PinX"), formula(&w, *graphic, "PinY")),
            &(x.clone(), y.clone()),
            "graphic {graphic} keeps its place formulas"
        );
    }
    // Home's Auto Space from the same start gives the same places: both controls run `window.autoSpace`.
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(undo_steps(&w), steps, "the undo takes the Data tab's step back");
    homes_auto_space(&mut w);
    assert_eq!(undo_steps(&w), steps + 1, "Home's Auto Space is the same one undo step");
    assert_eq!(places(&w, &shapes), data, "Home's Auto Space gives the same places");
}

#[test]
fn both_controls_run_the_same_command_and_the_data_tabs_is_disabled_on_an_empty_page() {
    let (w, _, _) = window_with_graphics();
    assert!(enabled(&w, "ribbon.Data.SmartSpace"), "Auto Space works on a drawing with shapes");
    // An empty drawing: the Data tab's button and the Home tab's Position menu are greyed.
    let mut empty = edit_window([1400.0, 900.0]);
    run_command(&mut empty, "window.tab", json!({"tab": "Data"}));
    assert!(!enabled(&empty, "ribbon.Data.SmartSpace"), "Auto Space is greyed with no shape on the page");
    run_command(&mut empty, "window.tab", json!({"tab": "Home"}));
    assert!(!enabled(&empty, "ribbon.Home.PositionMenu"));
}

#[test]
fn with_nothing_selected_both_controls_leave_loose_shapes_where_they_are_and_make_no_undo_step() {
    let (mut w, squares) = window_with_loose_squares();
    let (steps, revision) = (undo_steps(&w), w.state().session().revision());
    press(&mut w, "ribbon.Data.SmartSpace");
    w.rest();
    assert!(near_all(&places(&w, &squares), &[2.0, 3.5, 6.5]), "the Data tab's Auto Space moves no loose shape: {:?}", places(&w, &squares));
    assert_eq!((undo_steps(&w), w.state().session().revision()), (steps, revision), "nothing moved, so no undo step and no revision");
    homes_auto_space(&mut w);
    assert!(near_all(&places(&w, &squares), &[2.0, 3.5, 6.5]), "nor does Home's: {:?}", places(&w, &squares));
    assert_eq!((undo_steps(&w), w.state().session().revision()), (steps, revision), "Home's makes no undo step either");
}

#[test]
fn both_controls_space_a_chain_joined_by_connectors_and_a_selection_of_loose_shapes_alike() {
    // A chain, nothing selected: both space it, the leftmost staying, the 0.5-inch gap becoming the page's 0.375 inch and the 2-inch gap, wider than 4 x 0.375, kept, with the third
    // square moving along with the second ((i)).
    let (mut w, squares) = window_with_loose_squares();
    join(&mut w, squares[0], squares[1]);
    join(&mut w, squares[1], squares[2]);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    let steps = undo_steps(&w);
    press(&mut w, "ribbon.Data.SmartSpace");
    w.rest();
    assert!(near_all(&places(&w, &squares), &[2.0, 3.375, 6.375]), "the Data tab's Auto Space spaces the chain: {:?}", places(&w, &squares));
    assert_eq!(undo_steps(&w), steps + 1);
    run_command(&mut w, "edit.undo", json!({}));
    homes_auto_space(&mut w);
    assert!(near_all(&places(&w, &squares), &[2.0, 3.375, 6.375]), "Home's gives the same places: {:?}", places(&w, &squares));
    assert_eq!(undo_steps(&w), steps + 1);
    // Three loose squares, all selected: both space them, connected or not.
    let (mut w, squares) = window_with_loose_squares();
    run_command(&mut w, "edit.select", json!({"ids": squares}));
    let steps = undo_steps(&w);
    press(&mut w, "ribbon.Data.SmartSpace");
    w.rest();
    assert!(near_all(&places(&w, &squares), &[2.0, 3.375, 4.75]), "the Data tab's Auto Space spaces the selection: {:?}", places(&w, &squares));
    assert_eq!(undo_steps(&w), steps + 1);
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.select", json!({"ids": squares}));
    homes_auto_space(&mut w);
    assert!(near_all(&places(&w, &squares), &[2.0, 3.375, 4.75]), "Home's gives the same places: {:?}", places(&w, &squares));
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn both_controls_measure_each_shape_with_its_data_graphic_on_case_c() {
    // On the case C: the chain of three squares, each graphic reaching 1.3125 inches past its square's right edge and not past its left, nothing selected. Both controls
    // put 0.375 inch from each graphic's right end to the next square: centres 2, 4.6875 and 7.375, with each graphic at its offset from its square.
    let (mut w, squares) = window_with_loose_squares();
    join(&mut w, squares[0], squares[1]);
    join(&mut w, squares[1], squares[2]);
    for id in squares {
        run(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}));
    }
    let applied = run(&mut w, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": squares, "field": "Progress"}));
    let graphics: Vec<u32> = applied["graphics"].as_array().unwrap().iter().map(|g| g["graphic"].as_u64().unwrap() as u32).collect();
    for graphic in &graphics {
        let pin = formula(&w, *graphic, "PinX").unwrap();
        run(&mut w, "sheet.set_cell", json!({"id": graphic, "cell": "Width", "formula": "2.3125 in"}));
        run(&mut w, "sheet.set_cell", json!({"id": graphic, "cell": "PinX", "formula": format!("{pin}+0.65625 in")}));
    }
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    let was = offsets(&w, &graphics, &squares);
    let steps = undo_steps(&w);
    press(&mut w, "ribbon.Data.SmartSpace");
    w.rest();
    assert!(near_all(&places(&w, &squares), &[2.0, 4.6875, 7.375]), "the Data tab's Auto Space: {:?}", places(&w, &squares));
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let now = offsets(&w, &graphics, &squares);
    assert!(
        was.iter().zip(&now).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6),
        "each graphic keeps its offset: {was:?} became {now:?}"
    );
    run_command(&mut w, "edit.undo", json!({}));
    homes_auto_space(&mut w);
    assert!(near_all(&places(&w, &squares), &[2.0, 4.6875, 7.375]), "Home's gives the same places: {:?}", places(&w, &squares));
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn both_controls_space_a_part_selected_chain_around_its_selection() {
    // (ii), V18: the chain at x 2, 3.5 and 6.5 with the left two selected and the connectors not. The selected second square closes its gap; the unselected third keeps
    // its 2-inch gap and moves along: 2, 3.375 and 6.375. With the right two selected, both close: 2, 3.375 and 4.75.
    for (selected, want) in [([0_usize, 1], [2.0, 3.375, 6.375]), ([1, 2], [2.0, 3.375, 4.75])] {
        let (mut w, squares) = window_with_loose_squares();
        join(&mut w, squares[0], squares[1]);
        join(&mut w, squares[1], squares[2]);
        let ids: Vec<u32> = selected.iter().map(|i| squares[*i]).collect();
        run_command(&mut w, "edit.select", json!({"ids": ids}));
        run_command(&mut w, "window.tab", json!({"tab": "Data"}));
        let steps = undo_steps(&w);
        press(&mut w, "ribbon.Data.SmartSpace");
        w.rest();
        assert!(near_all(&places(&w, &squares), &want), "the Data tab's Auto Space with {selected:?} selected: {:?}", places(&w, &squares));
        assert_eq!(undo_steps(&w), steps + 1);
        run_command(&mut w, "edit.undo", json!({}));
        run_command(&mut w, "edit.select", json!({"ids": ids}));
        homes_auto_space(&mut w);
        assert!(near_all(&places(&w, &squares), &want), "Home's with {selected:?} selected: {:?}", places(&w, &squares));
        assert_eq!(undo_steps(&w), steps + 1);
    }
}
