//! Home > Line offers DiaCraft's own line ends under **Arrows** (Decorative Begin, Decorative End: 30 designs each) and its 20 dash styles under **Decorative Dashes**. A row puts
//! its design on the shapes selected, is marked while they all wear it, and the Format Shape pane's boxes name it; the Format Painter carries it to another shape.

use diacraft_engine::formatting::{ShapeLook, look_of};
use diacraft_engine::line_styles::{DASH_STYLES, END_DESIGNS};
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, TouchPhase, accesskit::Toggled, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{edit_window, shape_ids, three_shapes};
use crate::support::{Rest, Window, click, move_to, run_command};

/// A click on the control called `name` in the last frame's list, then the window comes to rest.
fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// The pointer over the control called `name` for a few frames: a submenu opens under it.
fn hover(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        move_to(w, at);
    }
    w.rest();
}

fn look(w: &Window, id: u32) -> ShapeLook {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    look_of(doc, page, &[id]).unwrap().remove(0)
}

fn wheel(w: &mut Window, at: Pos2, down: f32) {
    move_to(w, at);
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -down),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    for _ in 0..30 {
        w.step();
    }
}

fn open_ends(w: &mut Window, menu: &str) {
    hit(w, "ribbon.Home.LineColorGallery");
    hit(w, "menu.LineArrowsGallery");
    hit(w, menu);
}

fn open_dashes(w: &mut Window) {
    hit(w, "ribbon.Home.LineColorGallery");
    hover(w, "menu.DecorativeDashMenu");
}

/// The words the last frame painted, one string for each piece of text.
fn painted_text(w: &Window) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_owned()),
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut out));
    out
}

fn marked(w: &Window, label: &str) -> bool {
    w.get_by_label(label).accesskit_node().toggled() == Some(Toggled::True)
}

#[test]
fn the_end_menus_hold_the_30_designs_and_a_press_puts_one_on_the_selected_shape() {
    let mut w = edit_window([1600.0, 1000.0]);
    let id = *three_shapes(&mut w).last().unwrap();
    for (menu, row, design, begin) in
        [("menu.DecorativeEndMenu", "menu.EndMarker0", "reed-spear", false), ("menu.DecorativeBeginMenu", "menu.BeginMarker16", "xylem-cross", true)]
    {
        open_ends(&mut w, menu);
        let rows = END_DESIGNS.len();
        let key = if begin { "BeginMarker" } else { "EndMarker" };
        for n in 0..rows {
            assert!(w.state().element(&format!("menu.{key}{n}")).is_some(), "row {n} of {menu} is in the list");
        }
        hit(&mut w, row);
        let seen = look(&w, id);
        assert_eq!(if begin { seen.begin_marker } else { seen.end_marker }, Some(design));
        assert_eq!(if begin { seen.begin_arrow } else { seen.end_arrow }, 254);
        // Opened again, the row the selection wears is the one marked.
        open_ends(&mut w, menu);
        let name = END_DESIGNS.iter().find(|d| d.id == design).unwrap().name;
        assert!(marked(&w, name), "{name} is marked");
        let other = if design == "reed-spear" { "Silt Delta" } else { "Reed Spear" };
        assert!(!marked(&w, other), "{other} is not");
        w.input_mut().events.push(egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        w.rest();
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_last_end_is_reached_by_the_wheel_in_a_short_window() {
    let mut w = edit_window([1600.0, 600.0]);
    let id = *three_shapes(&mut w).last().unwrap();
    open_ends(&mut w, "menu.DecorativeEndMenu");
    let screen = w.ctx.content_rect();
    let first = w.state().element("menu.EndMarker0").unwrap().rect;
    assert!(screen.contains_rect(first), "{first:?}");
    wheel(&mut w, first.center(), 3000.0);
    let last = w.state().element("menu.EndMarker29").unwrap().rect;
    assert!(screen.contains_rect(last), "the last row came on the screen: {last:?} in {screen:?}");
    click(&mut w, last.center());
    w.rest();
    assert_eq!(look(&w, id).end_marker, Some("cutwater-tip"));
}

#[test]
fn the_dash_menu_holds_the_20_styles_marks_the_one_worn_and_leaves_the_built_in_row_unmarked() {
    let mut w = edit_window([1600.0, 1000.0]);
    let id = *three_shapes(&mut w).last().unwrap();
    open_dashes(&mut w);
    let screen = w.ctx.content_rect();
    for n in 0..DASH_STYLES.len() {
        let row = w.state().element(&format!("menu.DashStyle{n}")).unwrap_or_else(|| panic!("row {n}")).rect;
        assert!(screen.contains_rect(row), "{n}: {row:?}");
    }
    hit(&mut w, "menu.DashStyle10");
    let seen = look(&w, id);
    assert_eq!((seen.dash_style, seen.pattern), (Some("mica-triplet"), 13));
    open_dashes(&mut w);
    assert!(marked(&w, "Mica Triplet") && !marked(&w, "Reed Pulse"));
    // The built-in row that stands for the style (pattern 13) is not the selection's.
    w.input_mut().events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    });
    w.rest();
    hit(&mut w, "ribbon.Home.LineColorGallery");
    hover(&mut w, "menu.LinePatternGallery");
    assert!(!marked(&w, "Close dash, dash, dot"), "the stand-in is not marked");
    hit(&mut w, "menu.LinePattern13");
    assert_eq!(look(&w, id).dash_style, None, "a built-in pattern ends the style");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_format_shape_pane_names_the_designs_the_selection_wears() {
    let mut w = edit_window([1600.0, 1000.0]);
    let id = *three_shapes(&mut w).last().unwrap();
    run_command(
        &mut w,
        "shape.format",
        json!({"ids": [id], "begin_marker": "salt-lantern", "end_marker": "furled-sail", "dash_style": "jetty-chain"}),
    );
    run_command(&mut w, "format.options", json!({}));
    w.rest();
    // The boxes paint their current value: the words are text of the picture.
    let painted = painted_text(&w);
    for name in ["Salt Lantern", "Furled Sail", "Jetty Chain"] {
        assert!(painted.iter().any(|text| text == name), "the pane says {name}: {painted:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_format_painter_carries_the_designs_to_another_shape() {
    let mut w = edit_window([1600.0, 1000.0]);
    three_shapes(&mut w);
    let ids = shape_ids(&w);
    let (a, b) = (ids[0], ids[1]);
    run_command(&mut w, "shape.format", json!({"ids": [a], "begin_marker": "salt-pearl", "end_marker": "twill-knot", "dash_style": "silt-speck"}));
    run_command(&mut w, "edit.select", json!({"ids": [a]}));
    w.rest();
    run_command(&mut w, "format.painter", json!({"on": true}));
    run_command(&mut w, "format.painter", json!({"to": [b]}));
    w.rest();
    let seen = look(&w, b);
    assert_eq!((seen.begin_marker, seen.end_marker, seen.dash_style), (Some("salt-pearl"), Some("twill-knot"), Some("silt-speck")));
    // A source with a built-in pattern takes a style away.
    run_command(&mut w, "shape.format", json!({"ids": [ids[2]], "pattern": 2, "end_arrow": 4}));
    run_command(&mut w, "edit.select", json!({"ids": [ids[2]]}));
    w.rest();
    run_command(&mut w, "format.painter", json!({"on": true}));
    run_command(&mut w, "format.painter", json!({"to": [b]}));
    w.rest();
    let seen = look(&w, b);
    assert_eq!((seen.end_marker, seen.dash_style, seen.pattern, seen.end_arrow), (None, None, 2, 4));
    assert_eq!(w.state().ui_panics(), 0);
}
