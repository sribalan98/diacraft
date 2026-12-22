//! In the window: Org Chart > Shapes > Change Style, the gallery of the twelve org chart families and the default. The pointer and the keys are given to egui as a person's would be;
//! what is checked is the chart the command changed and what the window drew: a mark on the family the chart wears, an outline on the tile the keyboard is on, and a gallery that scrolls in a
//! window too short for it.

use egui::{Key, Modifiers, Rect, Shape};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{edit_window, key};
use crate::support::{Rest, Window, click, elements_named, press, run_command};

const NAMES: [&str; 13] = [
    "default",
    "tide-ledger",
    "shell-locket",
    "reed-post",
    "folio-stack",
    "harbor-caps",
    "pebble-ledge",
    "kelp-clip",
    "ink-lantern",
    "estuary-pair",
    "weathered-sail",
    "quay-badge",
    "salt-pillar",
];

fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32
}

/// A window with an executive and two managers under it, on the Org Chart tab.
fn with_chart(size: [f32; 2]) -> (Window, [u32; 3]) {
    let mut w = edit_window(size);
    let boss = drop_at(&mut w, "orgchart.executive", 4.0, 8.0);
    let m1 = drop_at(&mut w, "orgchart.manager", 4.0, 8.0);
    let m2 = drop_at(&mut w, "orgchart.manager", 4.0, 8.0);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    (w, [boss, m1, m2])
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// Opens the gallery, through the folded group when the window folds it.
fn open_gallery(w: &mut Window) {
    if w.state().element("ribbon.Org Chart.OrgChartCardStyles").is_none() {
        click_on(w, "ribbon.Org Chart.fold.GroupOrgChartShapes");
    }
    press(w, "ribbon.Org Chart.OrgChartCardStyles");
    w.rest();
}

fn info(w: &mut Window) -> Json {
    w.state_mut().execute("orgchart.info", &json!({})).unwrap()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

#[test]
fn the_card_styles_gallery_has_the_default_and_the_twelve_families_and_a_press_restyles_the_whole_chart() {
    let (mut w, _) = with_chart([1400.0, 900.0]);
    assert!(w.state().element("ribbon.Org Chart.OrgChartCardStyles").unwrap().enabled, "Card Styles is live on a chart");
    open_gallery(&mut w);
    let tiles = elements_named(&w, "menu.orgchart.style.");
    let names: Vec<String> = tiles.iter().map(|t| t.0.clone()).collect();
    assert_eq!(names, NAMES.map(|n| format!("menu.orgchart.style.{n}")), "board order, the default first");
    assert!(tiles.iter().all(|t| t.2), "{tiles:?}");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.orgchart.style.pebble-ledge");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert_eq!(info(&mut w)["style"], "pebble-ledge");
    assert!(elements_named(&w, "menu.orgchart.").is_empty(), "the menu closes");
    assert_eq!(w.state().window_state()["orgChart"]["style"], "pebble-ledge");
    // The default takes the family off.
    open_gallery(&mut w);
    click_on(&mut w, "menu.orgchart.style.default");
    assert_eq!(info(&mut w)["style"], "default");
    assert_eq!(undo_steps(&w), steps + 2);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_window_command_takes_a_style_and_says_why_when_it_cannot() {
    let (mut w, _) = with_chart([1400.0, 900.0]);
    run_command(&mut w, "window.orgChartDo", json!({"op": "style", "value": "salt-pillar"}));
    assert_eq!(info(&mut w)["style"], "salt-pillar");
    let e = w.state_mut().execute("window.orgChartDo", &json!({"op": "style", "value": "nothing"})).unwrap_err().to_string();
    assert!(e.contains("tide-ledger"), "{e}");
    assert!(w.state_mut().execute("window.orgChartDo", &json!({"op": "style"})).is_err(), "a value is needed");
    assert_eq!(info(&mut w)["style"], "salt-pillar");
}

#[test]
fn a_family_with_no_slot_says_in_the_status_bar_that_it_keeps_a_picture_and_shows_none() {
    let (mut w, [_, m1, m2]) = with_chart([1400.0, 900.0]);
    // A picture of two by two pixels as a 24-bit bitmap, on two of the positions.
    let dir = std::env::temp_dir().join(format!("diacraft-ui-org-style-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("face.bmp");
    let mut bmp = b"BM".to_vec();
    for word in [70_u32, 0, 54, 40, 2, 2] {
        bmp.extend_from_slice(&word.to_le_bytes());
    }
    bmp.extend_from_slice(&[1, 0, 24, 0]);
    bmp.extend_from_slice(&[0; 24]);
    bmp.extend_from_slice(&[40, 80, 200, 40, 80, 200, 0, 0, 40, 80, 200, 40, 80, 200, 0, 0]);
    std::fs::write(&path, bmp).unwrap();
    for id in [m1, m2] {
        run_command(&mut w, "orgchart.picture_set", json!({"id": id, "path": path.to_str().unwrap()}));
    }
    run_command(&mut w, "window.orgChartDo", json!({"op": "style", "value": "tide-ledger"}));
    assert_eq!(w.state().notice(), Some("2 pictures are kept and not shown by this style."));
    run_command(&mut w, "window.orgChartDo", json!({"op": "style", "value": "shell-locket"}));
    assert_eq!(w.state().notice(), None, "a family with a slot shows them");
    run_command(&mut w, "shape.delete", json!({"ids": [m2]}));
    open_gallery(&mut w);
    click_on(&mut w, "menu.orgchart.style.kelp-clip");
    assert_eq!(w.state().notice(), Some("1 picture is kept and not shown by this style."), "from the gallery too");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The strokes drawn on the rectangle `at` in the last frame: (width in tenths of a point, colour).
fn outlines(w: &Window, at: Rect) -> Vec<(u32, [u8; 4])> {
    fn walk(shape: &Shape, at: Rect, out: &mut Vec<(u32, [u8; 4])>) {
        match shape {
            Shape::Vec(list) => list.iter().for_each(|s| walk(s, at, out)),
            Shape::Rect(r) if r.rect.expand(3.0).contains_rect(at) && at.expand(3.0).contains_rect(r.rect) && r.stroke.width > 0.0 => {
                out.push(((r.stroke.width * 10.0) as u32, r.stroke.color.to_array()));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, at, &mut out);
    }
    out
}

fn tile_rect(w: &Window, name: &str) -> Rect {
    w.state().element(&format!("menu.orgchart.style.{name}")).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn focused(w: &Window) -> Option<Rect> {
    w.ctx.memory(|m| m.focused()).and_then(|id| w.ctx.read_response(id)).map(|r| r.rect)
}

/// The pointer leaves the menu, so that no tile is hovered.
fn leave_pointer(w: &mut Window, size: [f32; 2]) {
    for _ in 0..4 {
        w.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(4.0, size[1] - 4.0)));
        w.step();
    }
    w.rest();
}

/// Where the shapes of the page stand.
fn positions_at(w: &Window) -> Vec<(String, String)> {
    let doc = w.state().session().document().unwrap();
    let said =
        |sheet: &diacraft_doc::Sheet, name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()).map_or_else(String::new, |v| v.text().to_owned());
    doc.page(1).unwrap().shapes.iter().map(|s| (said(&s.sheet, "PinX"), said(&s.sheet, "PinY"))).collect()
}

/// Presses an arrow key once, and lets the window settle.
fn arrow(w: &mut Window, which: Key) {
    key(w, which, Modifiers::NONE);
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

#[test]
fn the_tile_the_chart_wears_and_the_tile_with_the_keyboard_focus_are_drawn_apart_and_enter_applies_the_focused_one() {
    let size = [1400.0, 900.0];
    let (mut w, [boss, ..]) = with_chart(size);
    run_command(&mut w, "window.orgChartDo", json!({"op": "style", "value": "tide-ledger"}));
    // A position selected would be moved by an arrow key if the gallery let the key through to the page.
    run_command(&mut w, "edit.select", json!({"ids": [boss]}));
    let before: Vec<(String, String)> = positions_at(&w);
    open_gallery(&mut w);
    leave_pointer(&mut w, size);
    let (worn, plain, other) = (tile_rect(&w, "tide-ledger"), tile_rect(&w, "ink-lantern"), tile_rect(&w, "quay-badge"));
    let (worn_lines, plain_lines) = (outlines(&w, worn), outlines(&w, plain));
    assert_ne!(worn_lines, plain_lines, "the family the chart wears is marked: {worn_lines:?} {plain_lines:?}");
    // The keyboard walks the tiles: Down from the top of the menu reaches the gallery, and the arrows move among the tiles.
    let mut at = None;
    for _ in 0..8 {
        arrow(&mut w, Key::ArrowDown);
        at = focused(&w);
        if at.is_some_and(|r| elements_named(&w, "menu.orgchart.style.").iter().any(|t| t.1 == r)) {
            break;
        }
    }
    let at = at.expect("a tile has the focus");
    let tiles = elements_named(&w, "menu.orgchart.style.");
    let first = tiles.iter().find(|t| t.1 == at).unwrap_or_else(|| panic!("the focus is on no tile: {at:?}")).0.clone();
    assert_eq!(first, "menu.orgchart.style.default", "the focus comes to the first tile");
    // Right goes along the tiles: to the family the chart wears, which then carries both marks, and on to the next.
    arrow(&mut w, Key::ArrowRight);
    assert_eq!(focused(&w), Some(tile_rect(&w, "tide-ledger")), "Right moves from {first}");
    let both = outlines(&w, tile_rect(&w, "tide-ledger"));
    arrow(&mut w, Key::ArrowRight);
    let next = tile_rect(&w, "shell-locket");
    assert_eq!(focused(&w), Some(next), "and along");
    let focus_lines = outlines(&w, next);
    for line in &worn_lines {
        assert!(both.contains(line), "the worn tile with the focus keeps its worn mark {line:?}: {both:?}");
    }
    assert!(both.len() > worn_lines.len(), "the focus adds its own mark to the worn one: {both:?} {worn_lines:?}");
    assert_ne!(focus_lines, outlines(&w, other), "the focused tile is drawn like any other: {focus_lines:?}");
    assert_ne!(focus_lines, outlines(&w, tile_rect(&w, "tide-ledger")), "and focus is not drawn as the mark of the worn family");
    assert_eq!(outlines(&w, tile_rect(&w, "tide-ledger")), worn_lines, "the worn family keeps its mark");
    // Down and Up go between the rows, and Left comes back.
    arrow(&mut w, Key::ArrowDown);
    assert_eq!(focused(&w), Some(tile_rect(&w, "pebble-ledge")), "Down goes to the tile below");
    arrow(&mut w, Key::ArrowUp);
    arrow(&mut w, Key::ArrowLeft);
    assert_eq!(focused(&w), Some(tile_rect(&w, "tide-ledger")));
    arrow(&mut w, Key::ArrowRight);
    assert_eq!(positions_at(&w), before, "the keys walked the tiles and moved no shape");
    arrow(&mut w, Key::Enter);
    assert_eq!(info(&mut w)["style"], "shell-locket", "Enter applies the focused tile");
}

#[test]
fn the_gallery_scrolls_in_a_short_narrow_window_to_the_last_tile_by_the_keyboard_and_a_press_there_applies_it() {
    let size = [480.0, 300.0];
    let (mut w, _) = with_chart(size);
    open_gallery(&mut w);
    leave_pointer(&mut w, size);
    let below = tile_rect(&w, "salt-pillar");
    assert!(below.max.y > size[1], "the list is longer than the window: {below:?}");
    // Down walks a column to the last row, which holds the last tile alone.
    for _ in 0..8 {
        arrow(&mut w, Key::ArrowDown);
    }
    let at = focused(&w).expect("a tile has the focus");
    let last = tile_rect(&w, "salt-pillar");
    assert_eq!(at, last, "the keyboard reaches the last tile");
    assert!(last.min.y >= 0.0 && last.max.y <= size[1] && last.min.x >= 0.0 && last.max.x <= size[0], "the list scrolled to it: {last:?}");
    arrow(&mut w, Key::Enter);
    assert_eq!(info(&mut w)["style"], "salt-pillar");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_gallery_opens_on_a_chart_of_one_position_and_goes_with_the_tab_when_the_chart_goes() {
    let mut w = edit_window([1400.0, 900.0]);
    let boss = drop_at(&mut w, "orgchart.executive", 4.0, 8.0);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Org Chart"}));
    open_gallery(&mut w);
    assert_eq!(elements_named(&w, "menu.orgchart.style.").len(), 13);
    run_command(&mut w, "shape.delete", json!({"ids": [boss]}));
    w.rest();
    assert!(w.state().element("ribbon.Org Chart.OrgChartCardStyles").is_none(), "the tab goes with the chart");
}
