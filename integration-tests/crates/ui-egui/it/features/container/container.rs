//! In the window: the Insert tab's Container gallery puts a container round the shapes selected (or drops an empty one), the Container Format tab shows while a
//! container is selected and goes when it is not, its controls send the engine's commands, the right-click row adds a shape to the container beneath it, and a container lights
//! while one of its members is selected. The pointer is given to egui as a person's would be; what is checked is the drawing the commands changed and what the window showed.

mod designs;

use diacraft_ui_egui::theme::Tokens;
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, colour_at, move_to, press, run_command};

fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap()["id"].as_u64().unwrap() as u32
}

fn info(w: &mut Window, ids: &[u32]) -> Json {
    w.state_mut().execute("container.info", &json!({"ids": ids})).unwrap()
}

fn tabs(w: &Window) -> Vec<String> {
    diacraft_ui_egui::ribbon::spec::tab_names(w.state().tab_context()).iter().map(|s| (*s).to_owned()).collect()
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

/// A window with two rectangles selected on the Insert tab. → the window and the shapes.
fn two_selected() -> (Window, u32, u32) {
    let mut w = edit_window([1400.0, 900.0]);
    let a = drop_at(&mut w, "rectangle", 3.0, 4.0);
    let b = drop_at(&mut w, "rectangle", 6.0, 4.0);
    select(&mut w, &[a, b]);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    (w, a, b)
}

#[test]
fn the_container_gallery_puts_a_container_round_the_shapes_selected_and_selects_it() {
    let (mut w, a, b) = two_selected();
    assert!(enabled(&w, "ribbon.Insert.ContainerGallery"), "Container is live");
    assert!(!tabs(&w).iter().any(|t| t == "Container Format"), "no container is selected: no Container Format tab");
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.tint-strip");
    w.rest();
    let state = w.state().window_state();
    let selected: Vec<u32> = state["selection"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
    assert_eq!(selected.len(), 1, "the new container is selected: {state}");
    let c = selected[0];
    let all = info(&mut w, &[c]);
    assert_eq!(all["containers"][0]["style"], "tint-strip");
    assert_eq!(all["containers"][0]["members"], json!([a, b]));
    assert!(tabs(&w).last().is_some_and(|t| t == "Container Format"), "the tab shows at the right end of the row: {:?}", tabs(&w));
    // One undo step took it back: the page has no shape of its number, and the command says so.
    run_command(&mut w, "edit.undo", json!({}));
    let gone = w.state_mut().execute("container.info", &json!({"ids": [c]})).unwrap_err();
    assert!(gone.to_string().contains(&format!("has no shape {c}")), "{gone}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn with_nothing_selected_an_empty_container_is_dropped_in_the_middle_of_the_view() {
    let mut w = edit_window([1400.0, 900.0]);
    let a = drop_at(&mut w, "rectangle", 4.0, 5.0);
    select(&mut w, &[]);
    run_command(&mut w, "window.tab", json!({"tab": "Insert"}));
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.frame");
    w.rest();
    let state = w.state().window_state();
    let c = state["selection"][0].as_u64().unwrap() as u32;
    assert_eq!(info(&mut w, &[c])["containers"][0]["members"], json!([]), "it holds nothing, even over the shape at its middle ({a})");
}

#[test]
fn the_container_format_tab_sends_the_engines_commands_for_the_container_selected() {
    let (mut w, a, _b) = two_selected();
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.strip");
    w.rest();
    let c = w.state().window_state()["selection"][0].as_u64().unwrap() as u32;
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    for control in [
        "ContainerMargins",
        "FitToContents",
        "AutomaticResize",
        "ContainerStyles",
        "ContainerHeadingStyles",
        "ContainerLock",
        "SelectContents",
        "ContainerDisband",
    ] {
        assert!(enabled(&w, &format!("ribbon.Container Format.{control}")), "{control} is live on a selected container");
    }
    // Lock Container: a check box that is pressed when the container is locked.
    press(&mut w, "ribbon.Container Format.ContainerLock");
    w.rest();
    assert_eq!(info(&mut w, &[c])["containers"][0]["locked"], true);
    press(&mut w, "ribbon.Container Format.ContainerLock");
    w.rest();
    assert_eq!(info(&mut w, &[c])["containers"][0]["locked"], false);
    // Heading Style: Rotate Heading goes one side on.
    press(&mut w, "ribbon.Container Format.ContainerHeadingStyles");
    w.rest();
    press(&mut w, "menu.ContainerRotateHeading");
    w.rest();
    assert_eq!(info(&mut w, &[c])["containers"][0]["heading"], "right");
    // Select Contents selects the members.
    press(&mut w, "ribbon.Container Format.SelectContents");
    w.rest();
    let selected: Vec<u64> = w.state().window_state()["selection"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(selected.len(), 2, "the two shapes: {selected:?} ({a})");
    assert!(!tabs(&w).iter().any(|t| t == "Container Format"), "the tab goes when the container is not selected");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn lock_container_shows_whether_the_container_is_locked() {
    let (mut w, _a, _b) = two_selected();
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.strip");
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    let lock = "ribbon.Container Format.ContainerLock";
    let button = w.state().element(lock).unwrap_or_else(|| panic!("{lock} is not drawn")).rect;
    let probe = button.left_top() + egui::vec2(6.0, 6.0);
    let away = egui::pos2(button.center().x, button.bottom() + 200.0);
    let toggled = |w: &Window| w.get_by_role_and_label(Role::Button, "Lock Container").accesskit_node().toggled();
    move_to(&mut w, away);
    w.rest();
    let accent = Tokens::get(&w.ctx).accent_soft.to_array().map(|n| f32::from(n) / 255.0);
    let off = colour_at(&w, probe);
    assert_ne!(toggled(&w), Some(Toggled::True), "Lock Container reads off before the press");
    press(&mut w, lock);
    w.rest();
    move_to(&mut w, away);
    w.rest();
    assert_eq!(toggled(&w), Some(Toggled::True), "Lock Container reads on while the container is locked");
    let on = colour_at(&w, probe);
    for k in 0..3 {
        assert!((on[k] - accent[k]).abs() < 0.05, "the locked button is drawn pressed: {on:?} against {accent:?}");
    }
    assert!((0..3).any(|k| (on[k] - off[k]).abs() > 0.02), "the pressed background differs from the resting one: {off:?} against {on:?}");
    press(&mut w, lock);
    w.rest();
    move_to(&mut w, away);
    w.rest();
    assert_ne!(toggled(&w), Some(Toggled::True), "Lock Container reads off after the second press");
    let after = colour_at(&w, probe);
    for k in 0..3 {
        assert!((after[k] - off[k]).abs() < 0.02, "the background returns when the container is unlocked: {off:?} against {after:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Observed that the reference's frame offers no way to change its lock: the window's Lock Container is refused for a cross-functional
/// flowchart's frame in the engine's words and is greyed while the frame is selected beside a container of ours,
/// which brings the tab (the frame brings none); it is live for a lane.
#[test]
fn lock_container_is_greyed_for_a_cross_functional_flowcharts_frame_and_live_for_a_lane() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1})).unwrap();
    let frame = made["frame"].as_u64().unwrap() as u32;
    let lane = made["lanes"][0].as_u64().unwrap() as u32;
    let lock = "ribbon.Container Format.ContainerLock";
    let beside =
        w.state_mut().execute("container.add", &json!({"x": 10.0, "y": 2.0, "width": 2.0, "height": 1.0})).unwrap()["id"].as_u64().unwrap() as u32;
    select(&mut w, &[beside]);
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    assert!(enabled(&w, lock), "a Classic container alone");
    for (id, live) in [(frame, false), (lane, true)] {
        select(&mut w, &[]);
        w.rest();
        select(&mut w, &[beside, id]);
        run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
        assert_eq!(enabled(&w, lock), live, "Lock Container with shape {id} selected beside a container");
        assert!(enabled(&w, "ribbon.Container Format.ContainerMargins"), "the tab's other controls stay as they were");
    }
    // The frame alone brings no tab, and the window's command is refused in the engine's words all the same.
    select(&mut w, &[frame]);
    w.rest();
    assert!(!tabs(&w).iter().any(|t| t == "Container Format"), "the frame alone brings no tab");
    let before = w.state().session().document().unwrap().clone();
    let refused = w.state_mut().execute("window.containerDo", &json!({"op": "lock"})).unwrap_err().to_string();
    assert!(refused.contains(&format!("container {frame} is the frame of a cross-functional flowchart, whose Lock Container is fixed")), "{refused}");
    assert!(w.state().session().document() == Some(&before), "nothing changed");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn disband_container_leaves_the_shapes_selected_and_no_frame() {
    let (mut w, a, b) = two_selected();
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.strip");
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    press(&mut w, "ribbon.Container Format.ContainerDisband");
    w.rest();
    let selected: Vec<u64> = w.state().window_state()["selection"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    assert_eq!(selected, [u64::from(a), u64::from(b)]);
    assert_eq!(w.state().window_state()["tab"], "Home", "the tab that went hands the ribbon back to the first tab");
}

#[test]
fn add_to_underlying_container_is_a_row_of_the_right_click_menu_and_works_on_the_shapes_selected() {
    let mut w = edit_window([1400.0, 900.0]);
    let a = drop_at(&mut w, "rectangle", 4.25, 5.5);
    run_command(&mut w, "container.add", json!({"x": 4.25, "y": 5.5, "width": 4.0, "height": 3.0}));
    select(&mut w, &[a]);
    assert_eq!(w.state().command_enabled("window.containerDo"), Ok(()));
    run_command(&mut w, "window.containerDo", json!({"op": "add_member"}));
    let all = info(&mut w, &[1, 2]);
    let held: Vec<Json> = all["containers"].as_array().unwrap().iter().map(|c| c["members"].clone()).collect();
    assert!(held.contains(&json!([a])), "{all}");
    // A container command with nothing selected is refused in words.
    select(&mut w, &[]);
    assert!(w.state().command_enabled("window.containerDo").is_err());
    let e = w.state_mut().execute("window.containerDo", &json!({"op": "fit"})).unwrap_err();
    assert!(e.to_string().contains("nothing is selected") || e.to_string().contains("disabled"), "{e}");
}

#[test]
fn a_container_is_lit_while_one_of_its_members_is_selected() {
    let (mut w, a, _b) = two_selected();
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.strip");
    w.rest();
    select(&mut w, &[a]);
    w.rest();
    let held = w.state().window_state()["container"]["heldBy"].clone();
    assert_eq!(held.as_array().unwrap().len(), 1, "the member selected is told which container holds it: {held}");
    assert_eq!(held[0]["id"], a);
}

#[test]
fn an_unknown_operation_and_a_missing_value_are_refused_in_words() {
    let (mut w, _a, _b) = two_selected();
    press(&mut w, "ribbon.Insert.ContainerGallery");
    w.rest();
    press(&mut w, "menu.container.strip");
    w.rest();
    let e = w.state_mut().execute("window.containerDo", &json!({"op": "wiggle"})).unwrap_err();
    assert!(e.to_string().contains("no operation `wiggle`"), "{e}");
    let e = w.state_mut().execute("window.containerDo", &json!({"op": "style"})).unwrap_err();
    assert!(e.to_string().contains("needs a `value`"), "{e}");
    let e = w.state_mut().execute("window.containerDo", &json!({})).unwrap_err();
    assert!(e.to_string().contains("missing `op`"), "{e}");
}

/// A container moved by an arrow key takes its free member and leaves the one whose end a GUARD holds, and the status bar says which and
/// why, so a person who moved it sees why a shape stayed behind.
#[test]
fn a_container_moved_by_a_key_leaves_a_member_a_guard_holds_and_the_status_bar_says_so() {
    use diacraft_engine::Session;
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let id = |v: Json| u32::try_from(v["id"].as_u64().unwrap()).unwrap();
    let a = id(session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0})).unwrap());
    let line = id(session.execute("connector.add", &json!({"from": {"x": 4.5, "y": 3.5}, "to": {"x": 6.0, "y": 4.5}})).unwrap());
    let c = id(session.execute("container.add", &json!({"ids": [a, line]})).unwrap());
    session
        .edit("guard", |d| {
            let at = d.find_shape(diacraft_doc::Owner::Page(1), line).unwrap();
            d.write_cell(
                &diacraft_doc::SheetRef::Shape(at),
                &diacraft_doc::CellAddr::direct("BeginX"),
                diacraft_doc::CellEdit::Cell(diacraft_doc::Cell::with_formula("GUARD(4.5)", Some(diacraft_doc::Value::from_text("4.5")))),
                diacraft_doc::WriteOrigin::Automation,
            )
            .map(|_| ())
            .map_err(|e| diacraft_engine::EngineError::Failed { cmd: "test".into(), msg: e.to_string() })
        })
        .unwrap();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [1400.0, 900.0]);
    w.rest();
    let pin = |w: &Window, id: u32, cell: &str| {
        let d = w.state().session().document().unwrap();
        let at = d.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
        d.shape(&at).unwrap().sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap()
    };
    let (rect_x, begin_x) = (pin(&w, a, "PinX"), pin(&w, line, "BeginX"));
    select(&mut w, &[c]);
    crate::edit::text::editing::key(&mut w, egui::Key::ArrowRight, egui::Modifiers::SHIFT);
    assert!(pin(&w, a, "PinX") > rect_x, "the free member went with its container");
    assert_eq!(pin(&w, line, "BeginX"), begin_x, "the guarded one stayed");
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains(&format!("shape {line} ")) && notice.contains("GUARD") && notice.contains("left where it was"), "{notice}");
}

/// A legend's lists and its field container hold `User.msvSDContainerNoRibbon` TRUE and bring no
/// tab; a container of ours, which holds no such row, does.
#[test]
fn a_selected_legend_container_brings_no_container_format_tab_and_a_plain_container_does() {
    let mut w = edit_window([1400.0, 900.0]);
    let outer = drop_at(&mut w, "data-legend.outer-list", 2.0, 7.0);
    let field = drop_at(&mut w, "data-legend.field-container", 6.0, 7.0);
    let inner = drop_at(&mut w, "data-legend.inner-list", 4.0, 3.0);
    for part in [outer, inner, field] {
        select(&mut w, &[part]);
        w.rest();
        assert!(!tabs(&w).iter().any(|t| t == "Container Format"), "legend part {part}: {:?}", tabs(&w));
    }
    let plain = w.state_mut().execute("container.add", &json!({"x": 10.0, "y": 3.0})).unwrap()["id"].as_u64().unwrap() as u32;
    select(&mut w, &[plain]);
    w.rest();
    assert!(tabs(&w).iter().any(|t| t == "Container Format"), "{:?}", tabs(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A cross-functional flowchart's frame and lane, a BPMN pool and its lane bring no tab; the window's commands act on them all the same, and a container of ours
/// brings the tab.
#[test]
fn a_selected_flowchart_frame_lane_and_bpmn_pool_bring_no_container_format_tab_and_the_commands_act() {
    let mut w = edit_window([1400.0, 900.0]);
    let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1})).unwrap();
    let (frame, lane) = (made["frame"].as_u64().unwrap() as u32, made["lanes"][0].as_u64().unwrap() as u32);
    let mut pool_window = edit_window([1400.0, 900.0]);
    let pool = drop_at(&mut pool_window, "bpmn.pool", 4.0, 5.0);
    let pool_lane = pool_window.state_mut().execute("swimlane.info", &json!({})).unwrap()["structures"][0]["lanes"][0]["id"].as_u64().unwrap() as u32;
    for (what, id) in [("frame", frame), ("lane", lane)] {
        select(&mut w, &[id]);
        w.rest();
        assert!(!tabs(&w).iter().any(|t| t == "Container Format"), "{what} {id}: {:?}", tabs(&w));
        assert_eq!(info(&mut w, &[id])["containers"][0]["format_tab"], false, "{what} {id}");
    }
    for (what, id) in [("pool", pool), ("pool lane", pool_lane)] {
        select(&mut pool_window, &[id]);
        pool_window.rest();
        assert!(!tabs(&pool_window).iter().any(|t| t == "Container Format"), "{what} {id}: {:?}", tabs(&pool_window));
        assert_eq!(info(&mut pool_window, &[id])["containers"][0]["format_tab"], false, "{what} {id}");
    }
    // The commands act: Select Contents on the frame selects what it holds.
    select(&mut w, &[frame]);
    w.rest();
    run_command(&mut w, "window.containerDo", json!({"op": "select_contents"}));
    assert!(!w.state().window_state()["selection"].as_array().unwrap().is_empty(), "Select Contents on the frame");
    // A container of ours brings the tab.
    let plain = w.state_mut().execute("container.add", &json!({"x": 14.0, "y": 2.0})).unwrap()["id"].as_u64().unwrap() as u32;
    select(&mut w, &[plain]);
    w.rest();
    assert!(tabs(&w).iter().any(|t| t == "Container Format"), "{:?}", tabs(&w));
    assert_eq!(w.state().ui_panics(), 0);
    assert_eq!(pool_window.state().ui_panics(), 0);
}

/// Pictures of the ribbon with a cross-functional flowchart's frame, a BPMN pool, a container of ours and a frame beside one selected, in each theme, written to the folder
/// `CFTAB_WINDOW_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Container Format tab to CFTAB_WINDOW_DUMP, for a person to look at"]
fn a_look_at_the_container_format_tab() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("CFTAB_WINDOW_DUMP").expect("CFTAB_WINDOW_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([1400.0, 900.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        let made = w.state_mut().execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 2})).unwrap();
        let frame = made["frame"].as_u64().unwrap() as u32;
        let lane = made["lanes"][0].as_u64().unwrap() as u32;
        let pool = drop_at(&mut w, "bpmn.pool", 9.0, 7.0);
        let plain = w.state_mut().execute("container.add", &json!({"x": 12.0, "y": 2.0, "width": 2.5, "height": 1.5})).unwrap()["id"]
            .as_u64()
            .unwrap() as u32;
        for (name, ids) in
            [("frame", vec![frame]), ("lane", vec![lane]), ("pool", vec![pool]), ("plain", vec![plain]), ("frame-and-plain", vec![frame, plain])]
        {
            select(&mut w, &ids);
            w.rest();
            if tabs(&w).iter().any(|t| t == "Container Format") {
                run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
            } else {
                run_command(&mut w, "window.tab", json!({"tab": "Home"}));
            }
            w.rest();
            shot(&w, name);
        }
    }
}
