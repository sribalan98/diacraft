//! Auto Align and Auto Align & Space in the window: the last row of Home, Arrange, Align and the second of Position. The engine's tests hold where
//! the shapes go; these hold that the rows are there, when they are live, and that each is one undo step on the selection or on the page.

use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, move_to, press, run_command};

/// The squares within a page 8.5 high: three in a row, the fourth under the third, and a loose one.
const AT: [P; 5] = [(2.0, 6.0), (3.6, 6.2), (5.9, 5.9), (5.6, 3.0), (7.5, 6.15)];
const PAIRS: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 3)];

/// A flowchart of fifteen boxes that stand a little off one another: two rows across, joined at their ends, and a branch down from the third box of the first row.
const FLOW: [P; 15] = [
    (1.0, 7.4),
    (2.6, 7.6),
    (4.2, 7.3),
    (5.9, 7.5),
    (7.6, 7.25),
    (7.8, 5.9),
    (6.0, 5.75),
    (4.6, 6.0),
    (2.7, 5.8),
    (1.2, 6.1),
    (0.9, 4.6),
    (2.5, 4.4),
    (4.4, 4.7),
    (4.6, 3.3),
    (4.3, 2.0),
];

const FLOW_PAIRS: [(usize, usize); 15] =
    [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 8), (8, 9), (9, 10), (10, 11), (11, 12), (12, 13), (13, 14), (2, 7)];

type P = (f64, f64);

/// A drawing for a picture: its name, the page's spacing, the size of each box, their middles, the pairs joined and the boxes selected.
type Case = (&'static str, f64, P, &'static [P], &'static [(usize, usize)], &'static [usize]);

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

/// A click on the row `name` of the menu that is open.
fn press_row(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        move_to(w, pos);
    }
    click(w, pos);
    w.rest();
}

/// Rectangles of `size` with their middles at `at`, joined by a connector for each pair of `pairs`, on a page whose spacing is `spacing`; nothing is selected.
fn diagram(w: &mut Window, spacing: f64, size: P, at: &[P], pairs: &[(usize, usize)]) -> Vec<u32> {
    run_command(w, "page.spacing", json!({"horizontal": spacing, "vertical": spacing}));
    let ids: Vec<u32> = at
        .iter()
        .map(|&(x, y)| {
            let id = crate::edit::text::editing::legacy_drop(w, "rectangle", x, y);
            run_command(w, "shape.resize", json!({"id": id, "x": x - size.0 / 2.0, "y": y - size.1 / 2.0, "width": size.0, "height": size.1}));
            id
        })
        .collect();
    for &(from, to) in pairs {
        run_command(w, "connector.add", json!({"from": {"id": ids[from]}, "to": {"id": ids[to]}}));
    }
    select(w, &[]);
    ids
}

fn places(w: &Window, ids: &[u32]) -> Vec<P> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    ids.iter()
        .map(|id| {
            let c = shape_corners(doc, page, *id).unwrap();
            (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
        })
        .collect()
}

#[track_caller]
fn assert_places(w: &Window, ids: &[u32], want: &[P]) {
    let have = places(w, ids);
    assert!(have.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6), "at {have:?}, want {want:?}");
}

#[test]
fn align_ends_in_auto_align_which_lines_up_the_page_or_the_selection_in_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = diagram(&mut w, 0.375, (1.0, 1.0), &AT, &PAIRS);
    press(&mut w, "ribbon.Home.AlignGallery");
    let top = |w: &Window, name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top();
    assert!(top(&w, "menu.AutoAlign") > top(&w, "menu.AlignShapesBottom"), "the last of the menu");
    assert!(w.state().element("menu.AutoAlign").unwrap().enabled, "live with nothing selected");
    assert!(!w.state().element("menu.AlignShapesLeft").unwrap().enabled, "the others want two shapes");
    let steps = undo_steps(&w);
    press_row(&mut w, "menu.AutoAlign");
    assert_places(&w, &ids, &[(2.0, 6.0), (3.6, 6.0), (5.9, 6.0), (5.6, 3.1), (7.5, 6.15)]);
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Auto Align".to_owned())));
    run_command(&mut w, "edit.undo", json!({}));
    assert_places(&w, &ids, &AT);
    // The second alone: the two after it go along, and it stays selected.
    select(&mut w, &ids[1..2]);
    press(&mut w, "ribbon.Home.AlignGallery");
    press_row(&mut w, "menu.AutoAlign");
    assert_places(&w, &ids, &[(2.0, 6.0), (3.6, 6.0), (5.9, 5.7), (5.6, 2.8), (7.5, 6.15)]);
    assert_eq!(w.state().selection(), &ids[1..2]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn position_has_auto_align_and_space_after_auto_space_and_it_is_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = diagram(&mut w, 0.375, (1.0, 1.0), &AT, &PAIRS);
    press(&mut w, "ribbon.Home.PositionMenu");
    let tops = ["menu.AutoSpace", "menu.AutoAlignAndSpace", "menu.SpacingOptionsDialog"]
        .map(|name| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top());
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "Auto Space, Auto Align & Space, Spacing Options: {tops:?}");
    let steps = undo_steps(&w);
    press_row(&mut w, "menu.AutoAlignAndSpace");
    assert_places(&w, &ids, &[(2.0, 6.0), (3.375, 6.0), (4.75, 6.0), (4.45, 3.1), (7.5, 6.15)]);
    assert_eq!((undo_steps(&w), undo_label(&w)), (steps + 1, Some("Auto Align & Space".to_owned())));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_selection_that_no_connector_joins_is_left_and_the_status_bar_says_why() {
    for command in ["window.autoAlign", "window.autoAlignAndSpace"] {
        let mut w = edit_window([1280.0, 900.0]);
        let ids = diagram(&mut w, 0.375, (1.0, 1.0), &AT[..2], &[]);
        select(&mut w, &ids);
        let steps = undo_steps(&w);
        run_command(&mut w, command, json!({}));
        assert_places(&w, &ids, &AT[..2]);
        assert_eq!(undo_steps(&w), steps, "{command}: no step");
        let words = w.state().notice().unwrap_or_else(|| panic!("{command}: the status bar says why")).to_owned();
        assert!(words.contains("no connectors between them"), "{command}: {words}");
    }
    // Auto Space does space them, and says nothing.
    let mut w = edit_window([1280.0, 900.0]);
    let ids = diagram(&mut w, 0.375, (1.0, 1.0), &AT[..2], &[]);
    select(&mut w, &ids);
    run_command(&mut w, "window.autoSpace", json!({}));
    assert_places(&w, &ids, &[(2.0, 6.0), (3.375, 6.2)]);
    assert!(w.state().notice().is_none_or(|words| !words.contains("no connectors")));
}

#[test]
fn both_are_greyed_in_a_drawing_with_no_shape() {
    let w = edit_window([1280.0, 900.0]);
    for command in ["window.autoAlign", "window.autoAlignAndSpace"] {
        assert!(w.state().command_enabled(command).is_err(), "{command}");
    }
    for control in ["ribbon.Home.AlignGallery", "ribbon.Home.PositionMenu"] {
        assert!(!w.state().element(control).unwrap().enabled, "{control} has no live row");
    }
}

/// Pictures of the two commands written to the folder `AUTO_ALIGN_SHOTS` names: and a flowchart of fifteen boxes, each before and after each command, and the two menus.
/// Not a test of anything.
#[test]
#[ignore = "writes pictures of Auto Align to AUTO_ALIGN_SHOTS, for a person to look at"]
fn a_look_at_auto_align() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("AUTO_ALIGN_SHOTS").expect("AUTO_ALIGN_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let cases: [Case; 4] = [
        ("v56", 0.5, (1.0, 0.75), &[(1.0, 5.0), (3.0, 5.25), (4.25, 5.383)], &[(0, 1), (1, 2)], &[1]),
        ("v59", 0.375, (1.0, 1.0), &AT, &PAIRS, &[]),
        ("v61", 0.375, (1.0, 1.0), &[(2.0, 4.6), (4.0, 4.5), (4.1, 3.0), (1.9, 2.9)], &[(0, 1), (1, 2), (2, 3), (3, 0)], &[]),
        ("flowchart", 0.375, (1.0, 0.75), &FLOW, &FLOW_PAIRS, &[]),
    ];
    for (name, spacing, size, at, pairs, chosen) in cases {
        let textures = Textures::default();
        let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 75}));
        let ids = diagram(&mut w, spacing, size, at, pairs);
        let chosen: Vec<u32> = chosen.iter().map(|i| ids[*i]).collect();
        select(&mut w, &chosen);
        let shot = |w: &Window, what: &str| save_png(&dir.join(format!("{name}-{what}.png")), paint(w, &textures));
        shot(&w, "1-before");
        for (command, what) in [("window.autoAlign", "2-align"), ("window.autoAlignAndSpace", "3-align-and-space")] {
            run_command(&mut w, command, json!({}));
            w.rest();
            shot(&w, what);
            run_command(&mut w, "edit.undo", json!({}));
            select(&mut w, &chosen);
        }
        if name == "v59" {
            for (menu, what) in [("AlignGallery", "4-align-menu"), ("PositionMenu", "5-position-menu")] {
                press(&mut w, &format!("ribbon.Home.{menu}"));
                w.rest();
                shot(&w, what);
                press(&mut w, &format!("ribbon.Home.{menu}"));
                w.rest();
            }
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}
