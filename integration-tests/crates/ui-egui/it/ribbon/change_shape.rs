//! Home, Editing, Change Shape in the window is quiet until a shape is selected, opens a gallery of the masters that fit the selection, and a press on
//! a tile sends `arrange.changeShape` (`shape.change` of the selection, one undo step). The pointer is given to egui as a person's would be, and what is checked is the
//! document the command changed and the selection the window kept.

use serde_json::json;

use crate::edit::text::editing::{click_with, edit_window, three_shapes};
use crate::support::{Rest, Window, elements_named, press, run_command};

const CONTROL: &str = "ribbon.Home.ReplaceShape";

fn selection(w: &Window) -> Vec<u32> {
    w.state().selection().to_vec()
}

/// The name of the master shape `id` of the first page is an instance of.
fn master_of(w: &Window, id: u32) -> Option<String> {
    let doc = w.state().session().document()?;
    let page = doc.pages.get(0)?.id;
    let at = doc.find_shape(diacraft_engine::doc::Owner::Page(page), id)?;
    let master = doc.shape(&at)?.master?;
    doc.master(master)?.name.as_deref().map(str::to_owned)
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

#[test]
fn change_shape_is_quiet_until_a_shape_is_selected() {
    let mut w = edit_window([1280.0, 900.0]);
    three_shapes(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    assert!(!w.state().element(CONTROL).expect("the control is drawn").enabled, "nothing is selected");
    assert_eq!(w.state().command_enabled("arrange.changeShape"), Err("nothing is selected".to_owned()));
    let refused = w.state_mut().execute("arrange.changeShape", &json!({"master": "hexagon"})).unwrap_err().to_string();
    assert!(refused.contains("nothing is selected"), "{refused}");
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    w.rest();
    assert!(w.state().element(CONTROL).unwrap().enabled);
}

#[test]
fn the_gallery_lists_the_masters_that_fit_and_a_press_on_a_tile_changes_the_selection_in_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], ids[2]]}));
    w.rest();
    press(&mut w, CONTROL);
    let tiles = elements_named(&w, "ribbon.Home.changeShape.");
    assert!(tiles.iter().any(|t| t.0.ends_with(".hexagon")), "the built-in masters are tiles: {} of them", tiles.len());
    assert!(tiles.iter().all(|t| !t.0.ends_with("gane-sarson.data-flow")), "a connector master is not offered to shapes that are not connectors");
    let steps = undo_steps(&w);
    press(&mut w, "ribbon.Home.changeShape.hexagon");
    // Each takes a new ID, in the order of the selection ((a)): the rectangle, then the ellipse.
    let top = *ids.iter().max().unwrap();
    let (rectangle, ellipse) = (top + 1, top + 2);
    assert_eq!(master_of(&w, rectangle).as_deref(), Some("Hexagon"));
    assert_eq!(master_of(&w, ellipse).as_deref(), Some("Hexagon"));
    assert_eq!(master_of(&w, ids[1]).as_deref(), Some("Legacy Diamond"), "a shape not selected is left alone");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(selection(&w), vec![rectangle, ellipse], "the selection takes the new IDs, in its order");
    assert_eq!(w.state().ui_panics(), 0);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(master_of(&w, ids[0]).as_deref(), Some("Legacy Rectangle"));
}

/// Each changed shape takes a new `ID`, and the window selects the new shapes and nothing else.
#[test]
fn the_selection_takes_the_new_ids_of_the_changed_shapes_and_an_undo_gives_the_old_shapes_back() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    let top = *ids.iter().max().unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [ids[2], ids[0]]}));
    w.rest();
    press(&mut w, CONTROL);
    press(&mut w, "ribbon.Home.changeShape.hexagon");
    w.rest();
    let (first, second) = (top + 1, top + 2);
    assert_eq!(master_of(&w, first).as_deref(), Some("Hexagon"), "the first shape selected takes the next free ID");
    assert_eq!(master_of(&w, second).as_deref(), Some("Hexagon"));
    assert_eq!(master_of(&w, ids[2]), None, "the old shapes are gone");
    assert_eq!(master_of(&w, ids[0]), None);
    assert_eq!(selection(&w), vec![first, second], "the new shapes are selected, in the selection's order");
    assert_eq!(w.state().ui_panics(), 0);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(master_of(&w, ids[0]).as_deref(), Some("Legacy Rectangle"), "one undo gives the old shapes back");
    assert_eq!(master_of(&w, first), None);
}

/// The window half ((a)): a click on 2 and Shift+clicks on 3 and 1 make a selection in that order, and Change Shape gives 2, 3 and 1 the next free `ID`s in that order, the
/// three new shapes selected.
#[test]
fn shapes_selected_by_clicks_take_new_ids_in_the_order_they_were_clicked() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    assert_eq!(ids, [1, 2, 3], "a rectangle at (3, 6), a diamond at (7, 6) and an ellipse at (5, 3)");
    click_with(&mut w, (7.0, 6.0), egui::Modifiers::NONE);
    click_with(&mut w, (5.0, 3.0), egui::Modifiers::SHIFT);
    click_with(&mut w, (3.0, 6.0), egui::Modifiers::SHIFT);
    assert_eq!(selection(&w), vec![2, 3, 1], "the selection is in the order of the clicks");
    press(&mut w, CONTROL);
    press(&mut w, "ribbon.Home.changeShape.hexagon");
    w.rest();
    for (new, was) in [(4, "Legacy Diamond"), (5, "Legacy Ellipse"), (6, "Legacy Rectangle")] {
        assert_eq!(master_of(&w, new).as_deref(), Some("Hexagon"), "shape {new} replaced the {was}");
    }
    let names: Vec<Option<String>> = [4_u32, 5, 6]
        .iter()
        .map(|id| {
            let doc = w.state().session().document().unwrap();
            let at = doc.find_shape(diacraft_engine::doc::Owner::Page(doc.pages.get(0).unwrap().id), *id)?;
            doc.shape(&at)?.name.as_deref().map(str::to_owned)
        })
        .collect();
    assert_eq!(names, [Some("Hexagon".to_owned()), Some("Hexagon.5".to_owned()), Some("Hexagon.6".to_owned())]);
    assert_eq!(selection(&w), vec![4, 5, 6], "the new shapes are selected");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_connector_is_offered_connector_masters_only_and_a_mixed_selection_both() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    let c = w.state_mut().execute("connector.add", &json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}})).unwrap();
    let c = u32::try_from(c["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [c]}));
    w.rest();
    press(&mut w, CONTROL);
    let tiles = elements_named(&w, "ribbon.Home.changeShape.");
    assert!(tiles.iter().any(|t| t.0.ends_with("gane-sarson.data-flow")), "the connector master is offered: {tiles:?}");
    assert!(tiles.iter().all(|t| !t.0.ends_with(".hexagon")), "a shape master is not offered to a connector");
    press(&mut w, "ribbon.Home.changeShape.gane-sarson.data-flow");
    // The connector takes a new ID, and the window selects it.
    let c = selection(&w)[0];
    assert_eq!(master_of(&w, c).as_deref(), Some("Data Flow"));
    // A selection of a shape and a connector is offered both kinds, and the one that does not fit is said in the notice.
    run_command(&mut w, "edit.select", json!({"ids": [ids[0], c]}));
    w.rest();
    press(&mut w, CONTROL);
    let tiles = elements_named(&w, "ribbon.Home.changeShape.");
    assert!(tiles.iter().any(|t| t.0.ends_with(".hexagon")) && tiles.iter().any(|t| t.0.ends_with("gane-sarson.data-flow")));
    press(&mut w, "ribbon.Home.changeShape.hexagon");
    let now = selection(&w);
    assert_eq!(now.get(1), Some(&c), "the connector left as it was stays selected with its ID");
    assert_eq!(master_of(&w, now[0]).as_deref(), Some("Hexagon"));
    assert_eq!(master_of(&w, c).as_deref(), Some("Data Flow"), "the connector is left as it was");
    assert!(w.state().notice().is_some_and(|n| n.contains("one-dimensional")), "{:?}", w.state().notice());
}

#[test]
fn the_gallery_opens_in_both_themes() {
    for theme in ["light", "dark"] {
        let mut w = edit_window([1280.0, 900.0]);
        let ids = three_shapes(&mut w);
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "edit.select", json!({"ids": [ids[0]]}));
        w.rest();
        press(&mut w, CONTROL);
        assert!(!elements_named(&w, "ribbon.Home.changeShape.").is_empty(), "the gallery opens in the {theme} theme");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Pictures of a drawing before and after Home, Change Shape on a selected rectangle that a connector is glued to, in each theme, written to the folder `CHANGE_SHAPE_DUMP` names:
/// the new shape is selected, and the connector stays glued to it. Not a test of anything.
#[test]
#[ignore = "writes pictures of Change Shape to CHANGE_SHAPE_DUMP, for a person to look at"]
fn a_look_at_change_shape() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CHANGE_SHAPE_DUMP").expect("CHANGE_SHAPE_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let id = |v: serde_json::Value| u32::try_from(v["id"].as_u64().unwrap()).unwrap();
        let a = id(w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap());
        let b = id(w.state_mut().execute("shape.drop", &json!({"master": "diamond", "page": 1, "x": 7.0, "y": 6.0})).unwrap());
        w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
        run_command(&mut w, "edit.select", json!({"ids": [a]}));
        w.rest();
        save_png(&dir.join(format!("{theme}-before.png")), paint(&w, &textures));
        run_command(&mut w, "arrange.changeShape", json!({"master": "ellipse"}));
        w.rest();
        save_png(&dir.join(format!("{theme}-after.png")), paint(&w, &textures));
        assert_eq!(selection(&w).len(), 1, "the new shape is selected");
    }
}
