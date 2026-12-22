//! In the window: the Insert tab's Container gallery and the Container Format tab's gallery show the fifteen decorative designs after the older styles, each tile a picture the
//! renderer draws of the design itself, and a press or the keyboard puts one on the page. The pointer and the keys are given to egui as a person's would be; what is checked is the drawing the
//! commands changed and what the window drew.

use diacraft_doc::{Owner, TextPart};
use egui::{Key, Modifiers, Rect, Shape};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{edit_window, key, type_text};
use crate::support::{Rest, Window, click, elements_named, move_to, press, run_command};

/// The fifteen designs in board order, as the gallery lists them after the older styles.
const DESIGNS: [&str; 15] = [
    "marsh-header",
    "folio-tab",
    "quarry-lane",
    "reed-sleeve",
    "lacuna-rim",
    "sail-canopy",
    "pier-posts",
    "dune-pocket",
    "sounding-bay",
    "elm-ledger",
    "harbor-hinge",
    "tern-nest",
    "coil-frame",
    "silt-terrace",
    "polder-rail",
];

fn info(w: &mut Window, ids: &[u32]) -> Json {
    w.state_mut().execute("container.info", &json!({"ids": ids})).unwrap()
}

fn selected(w: &Window) -> Vec<u32> {
    w.state().selection().to_vec()
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// A window on the Insert tab with the Container gallery open and the pointer out of the menu.
fn gallery(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    open_menu(&mut w, "Insert", "ContainerGallery", "GroupDiagramParts");
    away(&mut w, size);
    w
}

fn open_menu(w: &mut Window, tab: &str, control: &str, group: &str) {
    let name = format!("ribbon.{tab}.{control}");
    if w.state().element(&name).is_none() {
        click_on(w, &format!("ribbon.{tab}.fold.{group}"));
    }
    click_on(w, &name);
}

/// The pointer leaves the menu, so that no tile is hovered.
fn away(w: &mut Window, size: [f32; 2]) {
    for _ in 0..4 {
        move_to(w, egui::pos2(4.0, size[1] - 4.0));
    }
    w.rest();
}

/// The container the command added, selected.
fn added(w: &mut Window) -> u32 {
    let ids = selected(w);
    assert_eq!(ids.len(), 1, "the new container is selected: {ids:?}");
    ids[0]
}

#[test]
fn the_gallery_has_the_older_styles_then_the_fifteen_designs_in_board_order() {
    let w = gallery([1400.0, 900.0]);
    let tiles = elements_named(&w, "menu.container.");
    assert_eq!(tiles.len(), 29, "14 older styles and 15 designs: {tiles:?}");
    assert!(tiles.iter().all(|t| t.2), "all can be used: {tiles:?}");
    let names: Vec<String> = tiles[14..].iter().map(|t| t.0.clone()).collect();
    let want: Vec<String> = DESIGNS.iter().map(|d| format!("menu.container.{d}")).collect();
    assert_eq!(names, want);
    // In board order, three across, left to right and top to bottom.
    for pair in tiles[14..].windows(2) {
        let (a, b) = (pair[0].1, pair[1].1);
        assert!(b.min.y > a.min.y + 1.0 || (b.min.x > a.min.x && (b.min.y - a.min.y).abs() < 1.0), "{a:?} then {b:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn each_tile_is_a_picture_of_its_own_design_drawn_by_the_renderer() {
    let w = gallery([1400.0, 900.0]);
    let mut textures = Vec::new();
    for design in DESIGNS {
        let at = w.state().element(&format!("menu.container.{design}")).unwrap().rect;
        let found = images(&w, at);
        assert_eq!(found.len(), 1, "{design}: one picture on the tile");
        textures.push(found[0]);
    }
    let mut distinct = textures.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 15, "a picture of its own for each: {textures:?}");
}

/// The textures drawn inside `at` in the last frame (the glyphs' own texture left out).
fn images(w: &Window, at: Rect) -> Vec<egui::TextureId> {
    fn walk(shape: &Shape, at: Rect, out: &mut Vec<egui::TextureId>) {
        match shape {
            Shape::Vec(list) => list.iter().for_each(|s| walk(s, at, out)),
            Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() && at.contains_rect(mesh.calc_bounds()) => out.push(mesh.texture_id),
            Shape::Rect(r) if r.brush.is_some() && at.expand(0.5).contains_rect(r.rect) => {
                if let Some(brush) = &r.brush {
                    out.push(brush.fill_texture_id);
                }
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

#[test]
fn a_press_on_a_design_adds_it_round_the_shapes_selected_in_one_step() {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    let a = selected(&w).first().copied().unwrap_or(1);
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    let steps = undo_steps(&w);
    open_menu(&mut w, "Insert", "ContainerGallery", "GroupDiagramParts");
    click_on(&mut w, "menu.container.silt-terrace");
    let c = added(&mut w);
    assert_eq!(undo_steps(&w), steps + 1);
    let all = info(&mut w, &[c]);
    assert_eq!(all["containers"][0]["style"], "silt-terrace");
    assert_eq!(all["containers"][0]["members"], json!([a]));
    assert!(elements_named(&w, "menu.container.").is_empty(), "the menu closes");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_title_of_a_design_is_typed_with_the_container_selected_and_lands_on_the_title_member() {
    let mut w = gallery([1400.0, 900.0]);
    click_on(&mut w, "menu.container.elm-ledger");
    let c = added(&mut w);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "F2 opens the text box: {}", w.state().window_state());
    type_text(&mut w, "Quarterly ledger");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(info(&mut w, &[c])["containers"][0]["title"], "Quarterly ledger");
    // The group holds no words: the title member does.
    let doc = w.state().session().document().unwrap();
    let group = doc.shape(&doc.find_shape(Owner::Page(1), c).unwrap()).unwrap();
    assert!(group.text.is_none());
    let title = group.children.iter().next_back().unwrap();
    let words: String = title
        .text
        .as_ref()
        .unwrap()
        .parts
        .iter()
        .filter_map(|p| match p {
            TextPart::Chars(c) => Some(c.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(words, "Quarterly ledger");
    // The container stays selected, and the Container Format tab stays.
    assert_eq!(selected(&w), [c]);
    assert!(diacraft_ui_egui::ribbon::spec::tab_names(w.state().tab_context()).contains(&"Container Format"));
}

#[test]
fn the_format_tab_gallery_marks_the_design_the_container_has_and_changes_it_keeping_the_title() {
    let mut w = gallery([1400.0, 900.0]);
    click_on(&mut w, "menu.container.dune-pocket");
    let c = added(&mut w);
    run_command(&mut w, "shape.set_text", json!({"id": c, "text": "Keep me"}));
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    open_menu(&mut w, "Container Format", "ContainerStyles", "GroupContainerStyles");
    away(&mut w, [1400.0, 900.0]);
    let current = w.state().element("menu.container.dune-pocket").unwrap().rect;
    let other = w.state().element("menu.container.pier-posts").unwrap().rect;
    assert_ne!(outlines(&w, current), outlines(&w, other), "the current design is marked");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.container.pier-posts");
    assert_eq!(undo_steps(&w), steps + 1);
    let all = info(&mut w, &[c]);
    assert_eq!(all["containers"][0]["style"], "pier-posts");
    assert_eq!(all["containers"][0]["title"], "Keep me");
    assert_eq!(selected(&w), [c]);
}

#[test]
fn the_heading_menu_turns_a_designs_title_to_another_side() {
    let mut w = gallery([1400.0, 900.0]);
    click_on(&mut w, "menu.container.marsh-header");
    let c = added(&mut w);
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    open_menu(&mut w, "Container Format", "ContainerHeadingStyles", "GroupContainerStyles");
    click_on(&mut w, "menu.ContainerHeadingLeft");
    assert_eq!(info(&mut w, &[c])["containers"][0]["heading"], "left");
}

#[test]
fn the_designs_are_quiet_for_a_swimlane() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({})).unwrap();
    let lane = u32::try_from(made["lanes"][0].as_u64().unwrap()).unwrap();
    // A lane brings no Container Format tab, so a container of ours is selected beside it, which brings the tab and leaves the designs quiet all the same.
    let beside = u32::try_from(w.state_mut().execute("container.add", &json!({"x": 20.0, "y": 2.0})).unwrap()["id"].as_u64().unwrap()).unwrap();
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": [lane, beside]}));
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    open_menu(&mut w, "Container Format", "ContainerStyles", "GroupContainerStyles");
    let tiles = elements_named(&w, "menu.container.");
    assert_eq!(tiles.len(), 29, "{tiles:?}");
    assert!(tiles[..14].iter().all(|t| t.2), "the older styles apply to a lane: {tiles:?}");
    assert!(tiles[14..].iter().all(|t| !t.2), "a design does not: {tiles:?}");
    let before = w.state().session().document().cloned();
    click_on(&mut w, "menu.container.marsh-header");
    assert_eq!(w.state().session().document().cloned(), before);
}

#[test]
fn the_gallery_button_is_quiet_with_no_drawing_open() {
    let session = diacraft_engine::Session::new();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [1400.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    let element = w.state().element("ribbon.Insert.ContainerGallery");
    assert!(element.is_none_or(|e| !e.enabled));
}

// ---- the keyboard ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

fn down(w: &mut Window, times: usize) {
    for _ in 0..times {
        for pressed in [true, false] {
            w.input_mut().events.push(egui::Event::Key {
                key: Key::ArrowDown,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
            w.step();
        }
    }
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

fn focused_rect(w: &Window) -> Rect {
    w.ctx.memory(|m| m.focused()).and_then(|id| w.ctx.read_response(id)).expect("a widget has the focus").rect
}

/// The strokes drawn on the rectangle `at` in the last frame, and on rectangles just inside it (a second ring).
fn outlines(w: &Window, at: Rect) -> Vec<(u32, [u8; 4])> {
    fn walk(shape: &Shape, at: Rect, out: &mut Vec<(u32, [u8; 4])>) {
        match shape {
            Shape::Vec(list) => list.iter().for_each(|s| walk(s, at, out)),
            Shape::Rect(r) if at.expand(1.5).contains_rect(r.rect) && r.rect.expand(5.0).contains_rect(at) && r.stroke.width > 0.0 => {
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

/// Presses Down until the focus is on the tile `design`, at most `most` times.
fn walk_to(w: &mut Window, design: &str, most: usize) {
    let name = format!("menu.container.{design}");
    for _ in 0..most {
        down(w, 1);
        if w.state().element(&name).is_some_and(|e| e.rect == focused_rect(w)) {
            return;
        }
    }
    panic!("the focus never came to {design}");
}

#[test]
fn the_keyboard_walks_the_gallery_to_a_design_shows_where_it_is_and_enter_adds_it() {
    for size in [[1400.0, 900.0], [480.0, 420.0]] {
        let mut w = gallery(size);
        walk_to(&mut w, "marsh-header", 20);
        let first = w.state().element("menu.container.marsh-header").unwrap().rect;
        let next = w.state().element("menu.container.folio-tab").unwrap().rect;
        let (held, other) = (outlines(&w, first), outlines(&w, next));
        assert_ne!(held, other, "{size:?}: the focused tile is drawn like one that is not focused: {held:?} and {other:?}");
        walk_to(&mut w, "polder-rail", 20);
        let last = w.state().element("menu.container.polder-rail").unwrap().rect;
        assert_eq!(focused_rect(&w), last, "{size:?}");
        assert!(
            last.min.y >= 0.0 && last.max.y <= size[1] && last.min.x >= 0.0 && last.max.x <= size[0],
            "{size:?}: the list scrolled to it: {last:?}"
        );
        let unfocused = w.state().element("menu.container.silt-terrace").unwrap().rect;
        assert_ne!(outlines(&w, last), outlines(&w, unfocused), "{size:?}: the last tile shows the focus");
        key(&mut w, Key::Enter, Modifiers::NONE);
        let c = added(&mut w);
        assert_eq!(info(&mut w, &[c])["containers"][0]["style"], "polder-rail", "{size:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn a_tile_under_the_pointer_is_ringed_and_names_its_design() {
    let mut w = gallery([1400.0, 900.0]);
    let tile = w.state().element("menu.container.coil-frame").unwrap().rect;
    let plain = outlines(&w, tile);
    for _ in 0..3 {
        move_to(&mut w, tile.center());
    }
    for _ in 0..90 {
        w.step();
    }
    assert_ne!(outlines(&w, tile), plain, "the tile under the pointer is ringed");
    assert!(shows_text(&w, "Coil Frame"), "its name shows");
}

/// Whether the last frame wrote `words`.
fn shows_text(w: &Window, words: &str) -> bool {
    fn walk(shape: &Shape, words: &str) -> bool {
        match shape {
            Shape::Vec(list) => list.iter().any(|s| walk(s, words)),
            Shape::Text(t) => t.galley.text().contains(words),
            _ => false,
        }
    }
    w.output().shapes.iter().any(|c| walk(&c.shape, words))
}

#[test]
fn the_older_styles_show_the_keyboard_focus_too() {
    let mut w = gallery([1400.0, 900.0]);
    walk_to(&mut w, "strip", 10);
    let held = w.state().element("menu.container.strip").unwrap().rect;
    let next = w.state().element("menu.container.strip-centre").unwrap().rect;
    assert_ne!(outlines(&w, held), outlines(&w, next));
    key(&mut w, Key::Enter, Modifiers::NONE);
    let c = added(&mut w);
    assert_eq!(info(&mut w, &[c])["containers"][0]["style"], "strip");
    let _ = press;
}
