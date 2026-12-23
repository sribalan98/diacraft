//! Edit Text in a connector's right-click menu (the one-dimensional shape's menu lists
//! Cut, Copy, Paste, Delete, **Edit Text**, Bring to Front and Send to Back). The row runs
//! `window.editText` on the connector right-clicked, and the text box opens where the connector's text goes: at its text block (`TxtPinX` and `TxtPinY`, which a
//! connector DiaCraft routes keeps on the middle of its middle leg), not at the middle of the box round its route. A connector with no text yet gets a
//! box as wide as a box over any shape, and a locked text (`LockTextEdit`) is refused in words. On a selection of a connector and
//! another shape the shape menu's Edit Text opens the connector right-clicked, and the connector rows still come last. The pointer is given to the window as
//! a person's would be.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value, WriteOrigin};
use diacraft_engine::draw::{connector_path, shown_text_view, text_block_place, units_per_inch};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::CONNECTOR_MENU;
use egui::{Event, Key, Modifiers, Pos2};
use serde_json::json;

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::support::{Rest, Window, fast_window, move_to, press, run_command};

type P = (f64, f64);

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn row_y(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y
}

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// The characters shape `id` of the first page shows.
fn text_of(w: &Window, id: u32) -> String {
    shown_text_view(w.state().session().document().unwrap(), page_of(w), id).unwrap().chars
}

/// The corners of connector `id`'s route on the page, in inches.
fn route_of(w: &Window, id: u32) -> Vec<P> {
    let doc = w.state().session().document().unwrap();
    let page = page_of(w);
    let per_inch = units_per_inch(doc, page);
    connector_path(doc, page, id)
        .unwrap_or_else(|| panic!("shape {id} has a route"))
        .points
        .iter()
        .map(|p| (p.0 / per_inch, p.1 / per_inch))
        .collect()
}

/// The middle of connector `id`'s text block on the page, in inches: where its text is drawn.
fn text_centre(w: &Window, id: u32) -> P {
    let doc = w.state().session().document().unwrap();
    let page = page_of(w);
    let per_inch = units_per_inch(doc, page);
    let block = text_block_place(doc, page, id).unwrap_or_else(|| panic!("shape {id} has a text block"));
    let n = block.corners.len() as f64;
    let (x, y) = block.corners.iter().fold((0.0, 0.0), |s, c| (s.0 + c.0, s.1 + c.1));
    (x / n / per_inch, y / n / per_inch)
}

/// The connector's text block on the screen: the box round its four corners (`draw::text_block_place`). The editor is this block.
fn block_on_screen(w: &Window, id: u32) -> egui::Rect {
    let doc = w.state().session().document().unwrap();
    let page = page_of(w);
    let per_inch = units_per_inch(doc, page);
    let block = text_block_place(doc, page, id).unwrap_or_else(|| panic!("shape {id} has a text block"));
    let points: Vec<egui::Pos2> = block.corners.iter().map(|c| at(w, c.0 / per_inch, c.1 / per_inch)).collect();
    egui::Rect::from_points(&points)
}

/// How far `p` is from the nearest leg of `route`, in inches.
fn distance_to_route(route: &[P], p: P) -> f64 {
    route
        .windows(2)
        .map(|leg| {
            let (a, b) = (leg[0], leg[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let length2 = dx * dx + dy * dy;
            let t = if length2 > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length2).clamp(0.0, 1.0) } else { 0.0 };
            (p.0 - (a.0 + t * dx)).hypot(p.1 - (a.1 + t * dy))
        })
        .fold(f64::INFINITY, f64::min)
}

/// The middle of the box round `route`.
fn box_middle(route: &[P]) -> P {
    let (lo_x, hi_x) = route.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
    let (lo_y, hi_y) = route.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.1), hi.max(p.1)));
    ((lo_x + hi_x) / 2.0, (lo_y + hi_y) / 2.0)
}

/// Rectangles dropped at (3, 5) and (7, 2.5) and a connector glued to both whose route turns one corner (an L: the end glued to one of the second rectangle's points
/// that gives one, tried in turn), so that the middle of the box round the route is off the line. Nothing selected. → the first rectangle and the connector.
fn rectangle_and_a_bent_connector(w: &mut Window) -> (u32, u32) {
    drag_tile_to(w, "Rectangle", 3.0, 5.0);
    drag_tile_to(w, "Rectangle", 7.0, 2.5);
    let ids = shape_ids(w);
    let (rectangle, other) = (ids[0], ids[1]);
    let page = page_of(w);
    let mut tried = Vec::new();
    for point in 0..8 {
        let Ok(added) =
            w.state_mut().execute("connector.add", &json!({"page": page, "from": {"id": rectangle}, "to": {"id": other, "point": point}}))
        else {
            continue;
        };
        let connector = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
        w.rest();
        let route = route_of(w, connector);
        if route.len() == 3 && distance_to_route(&route, box_middle(&route)) > 0.25 {
            run_command(w, "edit.select", json!({"ids": []}));
            w.rest();
            return (rectangle, connector);
        }
        tried.push(route);
        run_command(w, "edit.undo", json!({}));
    }
    panic!("no point of the second rectangle gives a route that turns one corner: {tried:?}");
}

/// The middle of the text box that is open, on the screen.
fn box_on_screen(w: &Window) -> egui::Rect {
    w.state().element("shape.text").unwrap_or_else(|| panic!("no text box is drawn")).rect
}

/// The order: Cut, Copy, Paste, Delete, **Edit Text**, Bring to Front, Send to Back. The row runs `window.editText`.
#[test]
fn the_connector_menu_holds_edit_text_after_delete_and_before_bring_to_front() {
    let ids: Vec<&str> = CONNECTOR_MENU.iter().map(|c| c.id).collect();
    let delete = ids.iter().position(|id| *id == "ConnectorDelete").unwrap_or_else(|| panic!("CONNECTOR_MENU has no Delete: {ids:?}"));
    let row = CONNECTOR_MENU.get(delete + 1).unwrap_or_else(|| panic!("CONNECTOR_MENU ends at Delete"));
    assert_eq!((row.id, row.label, row.command), ("ConnectorEditText", "Edit Text", Some("window.editText")));
    assert_eq!(ids.get(delete + 2), Some(&"ConnectorBringToFront"), "Bring to Front follows Edit Text: {ids:?}");
    // The rows in the order, with DiaCraft's own copies for other editors after Copy.
    assert_eq!(
        &ids[..9],
        [
            "ConnectorCut",
            "ConnectorCopy",
            "ConnectorCopyDrawio",
            "ConnectorCopyExcalidraw",
            "ConnectorPaste",
            "ConnectorDelete",
            "ConnectorEditText",
            "ConnectorBringToFront",
            "ConnectorSendToBack"
        ],
        "The rows in the order"
    );
}

/// A right click on a lone connector shows Edit Text, live, between Delete and Bring to Front.
#[test]
fn a_connectors_menu_draws_edit_text_between_delete_and_bring_to_front() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_and_a_bent_connector(&mut w);
    let on_line = text_centre(&w, connector);
    let on_line = at(&w, on_line.0, on_line.1);
    right_click(&mut w, on_line);
    assert_eq!(w.state().selection(), [connector], "the right click selects the connector");
    assert!(w.state().element("menu.CanvasEditText").is_none(), "the connector's own menu, not the shape menu");
    assert!(is_enabled(&w, "menu.ConnectorEditText"), "Edit Text is live for a connector");
    assert!(row_y(&w, "menu.ConnectorDelete") < row_y(&w, "menu.ConnectorEditText"), "Edit Text is below Delete");
    assert!(row_y(&w, "menu.ConnectorEditText") < row_y(&w, "menu.ConnectorBringToFront"), "and above Bring to Front");
}

/// The command alone: `window.editText` on a connector whose route turns a corner opens the box on its text, on the line, and not at
/// the middle of the box round the route.
#[test]
fn window_edit_text_on_a_bent_connector_opens_the_box_on_the_line() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_and_a_bent_connector(&mut w);
    let centre = text_centre(&w, connector);
    let on_line = at(&w, centre.0, centre.1);
    run_command(&mut w, "window.editText", json!({"id": connector}));
    w.rest();
    assert_eq!(w.state().edited_text_shape(), Some(connector));
    let drawn = box_on_screen(&w);
    // The editor is the connector's own text block, on the line (0.2.5's in-place editor, met by on the 0.2.5 sync).
    assert!(drawn.contains(on_line), "the editor is on the text's place on the line {on_line:?}: {drawn:?}");
    let block = block_on_screen(&w, connector);
    // As wide as the block with the text's margins each side (about 4 points): measured 8.3 points wider on a bent connector and on a short upright one.
    let extra = drawn.width() - block.width();
    assert!((0.0..=12.0).contains(&extra), "the editor is as wide as the connector's text block {block:?} and its margins: {drawn:?}");
}

/// Right-click a connector with no text, choose Edit Text, type and press Escape: the box opened on the connector's text block, on the line and not in the
/// empty corner of the box round its route, as wide as a box over any shape; the text is the connector's, its block is still on the line, and one undo takes it back.
#[test]
fn edit_text_on_a_connector_opens_its_box_on_the_line_and_the_text_typed_is_the_connectors() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_and_a_bent_connector(&mut w);
    let route = route_of(&w, connector);
    let centre = text_centre(&w, connector);
    assert!(distance_to_route(&route, centre) < 0.01, "the connector's text block is on its line: {centre:?} on {route:?}");
    assert_eq!(text_of(&w, connector), "", "no text yet");
    let on_line = at(&w, centre.0, centre.1);
    right_click(&mut w, on_line);
    press(&mut w, "menu.ConnectorEditText");
    w.rest();
    assert_eq!(w.state().edited_text_shape(), Some(connector), "the text box is open over the connector");
    assert_eq!(w.state().edited_text(), Some(""), "on the connector's text, which is none");
    let drawn = box_on_screen(&w);
    // The editor is the connector's own text block, on the line (0.2.5's in-place editor, met by on the 0.2.5 sync).
    assert!(drawn.contains(on_line), "the editor is on the text's place on the line {on_line:?}, not elsewhere: {drawn:?}");
    let block = block_on_screen(&w, connector);
    // As wide as the block with the text's margins each side (about 4 points): measured 8.3 points wider on a bent connector and on a short upright one.
    let extra = drawn.width() - block.width();
    assert!((0.0..=12.0).contains(&extra), "the editor is as wide as the connector's text block {block:?} and its margins: {drawn:?}");
    let corner = box_middle(&route);
    let corner = at(&w, corner.0, corner.1);
    assert!(!drawn.contains(corner) || drawn.contains(on_line), "the box is not in the empty corner of the box round the route");

    let revision = w.state().session().revision();
    type_text(&mut w, "flow");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text_shape(), None, "Escape ends the edit");
    assert_eq!(text_of(&w, connector), "flow", "what was typed is the connector's text");
    assert_eq!(w.state().session().revision(), revision + 1, "one edit, one step");
    let after = text_centre(&w, connector);
    assert!(distance_to_route(&route_of(&w, connector), after) < 0.01, "the text is drawn on the line: {after:?}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(text_of(&w, connector), "");
}

/// A short upright connector with no text: the box round its route is no wider than its line, and the box still opens as wide as a box over any shape, on the line, and takes the text.
#[test]
fn a_short_upright_connector_with_no_text_gets_a_usable_box() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_of(&w);
    let added = w
        .state_mut()
        .execute("connector.add", &json!({"page": page, "from": {"x": 5.0, "y": 4.0}, "to": {"x": 5.0, "y": 4.5}}))
        .unwrap_or_else(|e| panic!("connector.add failed: {e}"));
    let connector = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    let centre = text_centre(&w, connector);
    let on_line = at(&w, centre.0, centre.1);
    right_click(&mut w, on_line);
    assert_eq!(w.state().selection(), [connector]);
    press(&mut w, "menu.ConnectorEditText");
    w.rest();
    assert_eq!(w.state().edited_text_shape(), Some(connector));
    let drawn = box_on_screen(&w);
    // The editor is the connector's own text block (0.2.5's in-place editor): as wide as it, centred on the line, and it takes the text.
    let block = block_on_screen(&w, connector);
    // As wide as the block with the text's margins each side (about 4 points): measured 8.3 points wider on a bent connector and on a short upright one.
    let extra = drawn.width() - block.width();
    assert!((0.0..=12.0).contains(&extra), "the editor is as wide as the connector's text block {block:?} and its margins: {drawn:?}");
    assert!((drawn.center().x - on_line.x).abs() <= 2.0, "centred on the line: {drawn:?} {on_line:?}");
    type_text(&mut w, "Up");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(text_of(&w, connector), "Up");
}

/// A window at 100% zoom on a new drawing with one connector from (2, 4) to (6, 4) whose `LockTextEdit` is 1, written into the document before the window opens
/// (a connector's sheet holds no Protection row that `sheet.set_cell` could write until it holds one), then set to `formula` through the ShapeSheet's command.
fn locked_connector(formula: &str) -> (Window, u32) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let added = session.execute("connector.add", &json!({"page": page, "from": {"x": 2.0, "y": 4.0}, "to": {"x": 6.0, "y": 4.0}})).unwrap();
    let id = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    session
        .edit("test: lock the text", |d| {
            let at = d.find_shape(Owner::Page(page), id).unwrap();
            d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("LockTextEdit"), CellEdit::Value(Value::from_text("1")), WriteOrigin::Automation)
                .map(|_| ())
                .map_err(|e| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: e.to_string() })
        })
        .unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": page, "cell": "LockTextEdit", "formula": formula}));
    (w, id)
}

/// A connector whose text is locked: its menu's Edit Text is quiet, the command run as the row runs it is refused in words, no box opens and the text stays; with
/// the cell off again the row is live.
#[test]
fn edit_text_on_a_locked_connector_is_quiet_and_refused_in_words() {
    for formula in ["1", "TRUE"] {
        let (mut w, id) = locked_connector(formula);
        let page = page_of(&w);
        run_command(&mut w, "shape.set_text", json!({"id": id, "page": page, "text": "Quillet"}));
        let on_line = at(&w, 4.0, 4.0);
        right_click(&mut w, on_line);
        assert_eq!(w.state().selection(), [id], "the right click selects the connector ({formula})");
        assert!(!is_enabled(&w, "menu.ConnectorEditText"), "Edit Text is quiet for a locked text ({formula})");
        press(&mut w, "menu.ConnectorEditText");
        w.rest();
        assert_eq!(w.state().edited_text_shape(), None, "a quiet row opens no box ({formula})");
        key(&mut w, Key::Escape, Modifiers::NONE);
        let refused = w.state_mut().execute("window.editText", &json!({"id": id})).unwrap_err().to_string();
        assert!(refused.contains("locked"), "{refused}");
        w.rest();
        assert_eq!(w.state().edited_text_shape(), None, "no text box opened ({formula})");
        assert_eq!(text_of(&w, id), "Quillet", "the text is left ({formula})");
        run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": page, "cell": "LockTextEdit", "formula": "0"}));
        right_click(&mut w, on_line);
        assert!(is_enabled(&w, "menu.ConnectorEditText"), "Edit Text is live again ({formula})");
    }
}

/// A rectangle and its connector selected, and a right click on the connector: the shape menu, whose Edit Text opens the connector's text,
/// and whose last rows are still the connector's four routing rows; the connector menu's own Edit Text is not added to it.
#[test]
fn on_a_rectangle_and_its_connector_the_shape_menus_edit_text_opens_the_connector_and_the_connector_rows_come_last() {
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, connector) = rectangle_and_a_bent_connector(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": [rectangle, connector]}));
    w.rest();
    let centre = text_centre(&w, connector);
    let on_line = at(&w, centre.0, centre.1);
    right_click(&mut w, on_line);
    assert_eq!(w.state().selection().len(), 2, "the right click keeps both selected");
    assert!(w.state().element("menu.ConnectorEditText").is_none(), "no second Edit Text row");
    assert!(is_enabled(&w, "menu.CanvasEditText"), "the shape menu's Edit Text is live for the connector right-clicked");
    let mut above = row_y(&w, "menu.CanvasAltText");
    for name in ["ConnectorRightAngleConnector", "ConnectorStraightConnector", "ConnectorCurvedConnector", "ConnectorResetConnector"] {
        let y = row_y(&w, &format!("menu.{name}"));
        assert!(y > above, "{name} is below the shape menu's last row: the connector rows come last");
        above = y;
    }
    assert!(row_y(&w, "menu.CanvasEditText") < row_y(&w, "menu.CanvasAltText"), "Edit Text is among the shape menu's rows");
    press(&mut w, "menu.CanvasEditText");
    w.rest();
    assert_eq!(w.state().edited_text_shape(), Some(connector), "the text of the connector right-clicked");
    type_text(&mut w, "yes");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(text_of(&w, connector), "yes");
    assert_eq!(text_of(&w, rectangle), "", "the rectangle's text is left");
}

/// Pictures of a connector's Edit Text, written to the folder `CONNECTOR_EDIT_TEXT_SHOTS` names, for a person to look at: the connector's menu, the box open on the
/// line, the text typed and the label it makes, in a wide and a narrow window. Not a test of anything.
#[test]
#[ignore = "writes pictures of a connector's Edit Text to CONNECTOR_EDIT_TEXT_SHOTS, for a person to look at"]
fn a_look_at_a_connectors_edit_text() {
    let dir =
        std::path::PathBuf::from(std::env::var_os("CONNECTOR_EDIT_TEXT_SHOTS").expect("CONNECTOR_EDIT_TEXT_SHOTS names the folder to write to"));
    for (size, name) in [([1280.0_f32, 900.0_f32], "wide"), ([820.0, 640.0], "narrow")] {
        let textures = crate::stencils::stencils::Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let shot = |w: &Window, what: &str| {
            crate::stencils::stencils::save_png(&dir.join(format!("{name}-{what}.png")), crate::stencils::stencils::paint(w, &textures))
        };
        let (_, connector) = rectangle_and_a_bent_connector(&mut w);
        let centre = text_centre(&w, connector);
        let on_line = at(&w, centre.0, centre.1);
        right_click(&mut w, on_line);
        shot(&w, "1-menu");
        press(&mut w, "menu.ConnectorEditText");
        w.rest();
        shot(&w, "2-box-open");
        type_text(&mut w, "flow");
        shot(&w, "3-typed");
        key(&mut w, Key::Escape, Modifiers::NONE);
        run_command(&mut w, "edit.select", json!({"ids": []}));
        w.rest();
        shot(&w, "4-label");
    }
}
