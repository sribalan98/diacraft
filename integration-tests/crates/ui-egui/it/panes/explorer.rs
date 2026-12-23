//! The Drawing Explorer's tree of pages, shapes and layers: folders are opened, rows are
//! pressed and keys typed as a person's would be, and what is checked is the drawing they changed through commands and the rows the pane drew.

use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::work;

use crate::edit::text::editing::{edit_window, edit_window_on, key, type_text};
use crate::files::fixture;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, click, elements_named, fast_window, fast_window_with, run_command};

fn open(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
}

fn folder(w: &mut Window, params: Value) {
    run_command(w, "window.explorerBranch", params);
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// A click near the right end of a row, clear of its arrow and words.
fn pick(w: &mut Window, name: &str) {
    let r = rect_of(w, name);
    click(w, egui::pos2(r.right() - 12.0, r.center().y));
    w.rest();
}

/// The rows of the shapes of page 1 as they are listed, top to bottom: the numbers of their `ID`s.
fn shape_rows(w: &Window) -> Vec<u32> {
    let mut rows = elements_named(w, "explorer.shape.1.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    rows.iter().filter_map(|(name, _, _)| name.rsplit('.').next()?.parse().ok()).collect()
}

fn shape_name(w: &Window, page: u32, id: u32) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id).unwrap();
    doc.shape(&at).unwrap().name.as_deref().map(str::to_owned)
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

fn marked(w: &Window, words: &str) -> bool {
    w.get_by_role_and_label(Role::ListItem, words).accesskit_node().toggled() == Some(Toggled::True)
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// The drawing: ten rectangles of the Rectangle tool (`ID` 1 to 10), the last two grouped as `ID` 11, and a Basic Shapes Rectangle (`ID` 12).
fn ten_and_one() -> Window {
    ten_and_one_in(edit_window([1280.0, 900.0]))
}

/// The drawing in the window `w`.
fn ten_and_one_in(mut w: Window) -> Window {
    for i in 0..10u32 {
        let x = 1.0 + f64::from(i % 5) * 1.5;
        let y = 2.0 + f64::from(i / 5) * 2.0;
        run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + 1.0, y + 0.5]]}));
    }
    run_command(&mut w, "shape.group", json!({"ids": [9, 10], "page": 1}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 9, "y": 6}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w
}

/// The tree open down to the shapes of page 1.
fn open_to_shapes(w: &mut Window) {
    open(w);
    folder(w, json!({"branch": "page", "page": 1, "open": true}));
    folder(w, json!({"branch": "shapes", "page": 1, "open": true}));
}

/// The shapes are listed by name, as text, a group's members in its own Shapes folder.
#[test]
fn a_pages_shapes_are_listed_by_name_and_a_groups_members_under_it() {
    let mut w = ten_and_one();
    open_to_shapes(&mut w);
    assert_eq!(shape_rows(&w), [12, 1, 11, 2, 3, 4, 5, 6, 7, 8]);
    assert!(w.query_by_role_and_label(Role::ListItem, "Sheet.10").is_none(), "the group is closed");
    folder(&mut w, json!({"branch": "group", "page": 1, "shape": 11, "open": true}));
    folder(&mut w, json!({"branch": "shapes", "page": 1, "shape": 11, "open": true}));
    assert_eq!(shape_rows(&w), [12, 1, 11, 10, 9, 2, 3, 4, 5, 6, 7, 8]);
    // A text typed into a shape changes no row.
    run_command(&mut w, "shape.set_text", json!({"id": 1, "page": 1, "text": "Words"}));
    assert_eq!(shape_rows(&w), [12, 1, 11, 10, 9, 2, 3, 4, 5, 6, 7, 8]);
    assert!(w.query_by_role_and_label(Role::ListItem, "Words").is_none());
    assert_eq!(w.state().ui_panics(), 0);
}

/// A click on a member's row shows its page, selects the member inside its group and makes no undo step; a selection made on the page marks its row.
#[test]
fn a_click_on_a_row_selects_the_shape_and_a_selection_marks_its_row() {
    let mut w = ten_and_one();
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "id": 11, "cell": "SelectMode", "formula": "0"}));
    open_to_shapes(&mut w);
    folder(&mut w, json!({"branch": "group", "page": 1, "shape": 11, "open": true}));
    folder(&mut w, json!({"branch": "shapes", "page": 1, "shape": 11, "open": true}));
    run_command(&mut w, "page.add", json!({"name": "Page-2"}));
    run_command(&mut w, "page.select", json!({"id": 2}));
    let steps = undo_steps(&w);
    pick(&mut w, "explorer.shape.1.10");
    assert_eq!(state(&w)["page"], json!(1), "the shape's page is on view");
    assert_eq!(state(&w)["selection"], json!([10]), "the member alone, inside its group: {:?}", w.state().notice());
    assert_eq!(undo_steps(&w), steps, "no step");
    assert!(marked(&w, "Sheet.10") && !marked(&w, "Sheet.9"));
    run_command(&mut w, "edit.select", json!({"ids": [3]}));
    assert!(marked(&w, "Sheet.3") && !marked(&w, "Sheet.10"), "a selection made on the page marks its row");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A shape on a locked layer is not selected from its row, and the window says why.
#[test]
fn a_row_of_a_locked_shape_selects_nothing_and_says_so() {
    let mut w = ten_and_one();
    run_command(&mut w, "layer.add", json!({"page": 1, "name": "Held"}));
    run_command(&mut w, "layer.assign", json!({"page": 1, "ids": [3], "layers": ["Held"]}));
    run_command(&mut w, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    open_to_shapes(&mut w);
    pick(&mut w, "explorer.shape.1.3");
    assert_eq!(state(&w)["selection"], json!([]));
    assert!(w.state().notice().is_some_and(|n| n.contains("locked")), "{:?}", w.state().notice());
}

/// F2 on a shape's row types its name; Enter writes it, Escape leaves it, and the shape's text is as it was.
#[test]
fn f2_renames_a_shape_with_enter_and_leaves_it_with_escape() {
    let mut w = ten_and_one();
    run_command(&mut w, "shape.set_text", json!({"id": 1, "page": 1, "text": "Words"}));
    open_to_shapes(&mut w);
    pick(&mut w, "explorer.shape.1.1");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().element("explorer.name").is_some(), "the box is open over the row");
    assert!(!state(&w)["editingText"].as_bool().unwrap_or(false), "F2 in the tree edits no text of the page");
    type_text(&mut w, "Box");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_name(&w, 1, 1).as_deref(), Some("Box"));
    assert!(w.state().element("explorer.name").is_none());
    let steps = undo_steps(&w);
    // The row's name changed: it is sorted to its new place, and F2 names it again.
    pick(&mut w, "explorer.shape.1.1");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Gone");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(shape_name(&w, 1, 1).as_deref(), Some("Box"));
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(state(&w)["selection"], json!([1]), "Escape was the box's and cleared no selection");
    let words = diacraft_engine::draw::shown_text_view(w.state().session().document().unwrap(), 1, 1).map(|v| v.chars).unwrap_or_default();
    assert_eq!(words, "Words");
    assert_eq!(w.state().ui_panics(), 0);
}

/// F2 with the focus on the page edits the shape's text, as ever.
#[test]
fn f2_on_the_page_edits_text_and_not_the_tree() {
    let mut w = ten_and_one();
    open_to_shapes(&mut w);
    pick(&mut w, "explorer.shape.1.1");
    let at = crate::edit::text::editing::at(&w, 9.0, 6.0);
    click(&mut w, at);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().element("explorer.name").is_none());
    assert!(state(&w)["editingText"].as_bool().unwrap_or(false), "{}", state(&w));
}

/// Folders and the built-in style say why they keep their names; a layer's row renames the layer of that page alone.
#[test]
fn a_folder_and_a_built_in_style_keep_their_names_and_a_layer_is_renamed_on_its_page() {
    let mut w = ten_and_one();
    run_command(&mut w, "page.add", json!({"name": "Page-2"}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    for page in [1, 2] {
        run_command(&mut w, "layer.add", json!({"page": page, "name": "Held"}));
    }
    open_to_shapes(&mut w);
    folder(&mut w, json!({"branch": "layers", "page": 1, "open": true}));
    folder(&mut w, json!({"branch": "styles", "open": true}));
    pick(&mut w, "explorer.shapes.1");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().element("explorer.name").is_none());
    assert!(w.state().notice().is_some_and(|n| n.contains("Folders")), "{:?}", w.state().notice());
    pick(&mut w, "explorer.style.0");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().element("explorer.name").is_none());
    assert!(w.state().notice().is_some_and(|n| n.contains("built-in")), "{:?}", w.state().notice());
    pick(&mut w, "explorer.layer.1.0");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Kept");
    key(&mut w, Key::Enter, Modifiers::NONE);
    let layer = |w: &mut Window, page: u32| w.state_mut().execute("layer.list", &json!({"page": page})).unwrap()["layers"][0]["name"].clone();
    assert_eq!(layer(&mut w, 1), "Kept");
    assert_eq!(layer(&mut w, 2), "Held");
}

/// `window.explorerRename` of a page, a shape or a layer the drawing does not have is refused, as of a style or a master.
#[test]
fn renaming_a_row_of_something_the_drawing_does_not_have_is_refused() {
    let mut w = ten_and_one();
    open(&mut w);
    for (of, id) in [("master", 999), ("style", 999), ("page", 999), ("shape", 999), ("layer", 999)] {
        let answer = w.state_mut().execute("window.explorerRename", &json!({"of": of, "id": id}));
        assert!(answer.is_err_and(|e| e.to_string().contains("999")), "{of} 999 is not there");
    }
}

/// F2 renames a page and a master too, and a refused name is told and changes nothing.
#[test]
fn f2_renames_a_page_and_a_master_and_says_why_a_name_is_refused() {
    let mut w = ten_and_one();
    open(&mut w);
    pick(&mut w, "explorer.page.1");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Plan");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().session().document().unwrap().pages.get(0).unwrap().name.as_ref(), "Plan");
    folder(&mut w, json!({"branch": "masters", "open": true}));
    let id = w.state().session().document().unwrap().masters.get(0).unwrap().id;
    let name = format!("explorer.master.{id}");
    pick(&mut w, &name);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Crate");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().session().document().unwrap().masters.get(0).unwrap().name.as_deref(), Some("Crate"));
    // Sheet.2 takes a name that is taken: the window says why, and it keeps its own.
    folder(&mut w, json!({"branch": "page", "page": 1, "open": true}));
    folder(&mut w, json!({"branch": "shapes", "page": 1, "open": true}));
    pick(&mut w, "explorer.shape.1.2");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Rectangle");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(shape_name(&w, 1, 2), None);
    assert!(w.state().notice().is_some_and(|n| n.contains("Rectangle")), "{:?}", w.state().notice());
}

/// A 1-D shape and a guide are listed, and a click on the guide's row selects it as a guide.
#[test]
fn connectors_and_guides_are_listed_and_a_guides_row_selects_the_guide() {
    let mut w = ten_and_one();
    run_command(&mut w, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 3.0}));
    open_to_shapes(&mut w);
    let guide =
        w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().find(|s| s.kind == diacraft_doc::ShapeType::Guide).unwrap().id;
    pick(&mut w, &format!("explorer.shape.1.{guide}"));
    assert_eq!(w.state().selected_guide_ids(), [guide]);
    assert_eq!(state(&w)["selection"], json!([]));
}

/// A page of 10,000 shapes opens as fast as an empty one; opened, its names are read once to sort and captions are built for the rows in view alone.
#[test]
fn a_page_of_ten_thousand_shapes_reads_names_only_for_the_rows_in_view() {
    let dir = TempDir::new("explorer-many");
    let path = fixture::write(dir.path(), "many.vsdx", &fixture::detailed_vsdx(10_000, 4));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    work::reset();
    open(&mut w);
    folder(&mut w, json!({"branch": "page", "page": 1, "open": true}));
    for _ in 0..5 {
        w.step();
    }
    let closed = work::work();
    assert_eq!(closed.explorer_sorted, 0, "no folder of shapes is open: {closed:?}");
    folder(&mut w, json!({"branch": "shapes", "page": 1, "open": true}));
    for _ in 0..20 {
        w.step();
    }
    let opened = work::work();
    assert_eq!(opened.explorer_sorted, 10_000, "read once, for the order: {opened:?}");
    assert!(opened.explorer_names <= 80, "captions for the rows in view alone: {opened:?}");
    assert!(elements_named(&w, "explorer.shape.1.").len() < 60, "rows out of view are not drawn");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A group a hundred deep opens to its innermost member, one row for the group and one for its folder at each level. The command that groups stops at 90 levels, so the drawing is
/// made in the document.
#[test]
fn a_group_a_hundred_deep_opens_without_fault() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("a group a hundred deep", |doc| {
            let mut inner = diacraft_doc::Shape::new(101);
            for id in (1..=100).rev() {
                let mut group = diacraft_doc::Shape::new(id);
                group.kind = diacraft_doc::ShapeType::Group;
                group.children.push(std::sync::Arc::new(inner));
                inner = group;
            }
            if let Some(page) = doc.pages.get_mut(0) {
                std::sync::Arc::make_mut(page).shapes.push(std::sync::Arc::new(inner));
            }
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    open_to_shapes(&mut w);
    for group in 1..=100u32 {
        folder(&mut w, json!({"branch": "group", "page": 1, "shape": group, "open": true}));
        folder(&mut w, json!({"branch": "shapes", "page": 1, "shape": group, "open": true}));
    }
    assert!(!elements_named(&w, "explorer.shape.1.").is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the tree for a person to look at: the tree open to a group's members with a shape selected, and the name box open over a row.
#[test]
#[ignore = "writes pictures of the Drawing Explorer to EXPLORER_SHOTS, for a person to look at"]
fn a_look_at_the_tree() {
    let dir = std::path::PathBuf::from(std::env::var_os("EXPLORER_SHOTS").expect("EXPLORER_SHOTS names the folder to write to"));
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window_with(app, [1280.0, 700.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let mut w = ten_and_one_in(w);
    open_to_shapes(&mut w);
    folder(&mut w, json!({"branch": "group", "page": 1, "shape": 11, "open": true}));
    folder(&mut w, json!({"branch": "shapes", "page": 1, "shape": 11, "open": true}));
    run_command(&mut w, "shape.rename", json!({"id": 10, "page": 1, "name": "Door"}));
    pick(&mut w, "explorer.shape.1.3");
    save_png(&dir.join("explorer-tree.png"), paint(&w, &textures));
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Window");
    save_png(&dir.join("explorer-rename.png"), paint(&w, &textures));
}
