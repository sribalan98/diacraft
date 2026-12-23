//! The Drawing Scale tab of Page Setup laid out as describe it. Three choices, **No scale
//! (1:1)**, **Pre-defined scale** with a family box (Architectural, Civil Engineering, Metric, Mechanical Engineering) and a scale box of that
//! family, and **Custom scale**; choosing a family fills the scale box with the family's first scale (the same on a Letter
//! page and an A4 page). The tab works on the dialog's draft, and OK sends one `page.scale`, one undo step.
//!
//! What a test checks is what the window reports of the tab (`pageSetupScale`, `ui.elements`, the accessible names) and the document OK changed.

use diacraft_engine::draw::paper::SCALES;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Toggled;
use egui::{Pos2, Rect, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, elements_named, press, run_command};

/// The four families in the order of the family box, each with its first scale and the units that scale writes (`PageScale`, `DrawingScale`).
const FAMILIES: [(&str, &str, &str, &str); 4] = [
    ("architectural", "arch_3_32", "in", "ft"),
    ("civil engineering", "civil_1", "in", "in"),
    ("metric", "metric_1_1000", "mm", "mm"),
    ("mechanical engineering", "mech_1_32", "in", "in"),
];

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

/// A new drawing in `units` (`us` or `metric`), on the Design tab.
fn drawing_in(units: &str) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "file.new", json!({"units": units}));
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

/// `page.setup` of the page on view (a query).
fn setup(w: &mut Window) -> Value {
    w.state_mut().execute("page.setup", &json!({})).unwrap()
}

/// What the window reports of the tab's draft.
fn tab(w: &Window) -> Value {
    w.state().window_state()["pageSetupScale"].clone()
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn open_tab(w: &mut Window) {
    run_command(w, "window.pageSetup", json!({"tab": "Drawing Scale"}));
    assert_eq!(w.state().window_state()["pageSetup"], "Drawing Scale");
}

/// Opens the list `combo` and takes its row `item`.
fn choose(w: &mut Window, combo: &str, item: &str) {
    press(w, combo);
    w.rest();
    assert!(w.state().element(item).is_some(), "{item} is not in the open list: {:?}", elements_named(w, &format!("{combo}.")));
    press(w, item);
    w.rest();
}

fn choose_family(w: &mut Window, family: &str) {
    choose(w, "pagesetup.scale.family", &format!("pagesetup.scale.family.{family}"));
}

fn ok(w: &mut Window) {
    press(w, "pagesetup.ok");
    w.rest();
    assert!(w.state().window_state()["pageSetup"].is_null(), "OK closes the dialog: {}", w.state().window_state()["pageSetup"]);
}

/// The listed scale's name, as the scale box shows it.
fn scale_name(id: &str) -> &'static str {
    SCALES.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no scale {id}")).name
}

/// The value the box named `label` shows, as assistive technology reads it.
fn shown(w: &Window, label: &str) -> String {
    w.get_by_label(label).accesskit_node().value().unwrap_or_else(|| panic!("{label} shows no value"))
}

/// Each family opens on its first scale, in a US drawing and in an A4 drawing alike, whatever scale the page had: the
/// scale box shows it at once, and OK writes it with the units it is given in.
#[test]
fn each_family_opens_on_its_first_scale_in_a_us_drawing_and_an_a4_drawing() {
    // A new US drawing measures in fractional inches, and a scale in inches keeps it so while the page is; a metric drawing writes a scale in
    // inches as it is. In the US drawing the families run in the table's order, so Mechanical Engineering comes after Metric, whose millimetres left the page in no form of the
    // inch: its scale in inches is written in decimal inches.
    for (units, size, page_unit) in [("us", "letter", "in_f"), ("metric", "a4", "mm")] {
        let form = |family: &str, unit: &'static str| {
            if units == "us" && unit == "in" && family != "mechanical engineering" { "in_f" } else { unit }
        };
        let mut w = drawing_in(units);
        let first = setup(&mut w);
        assert_eq!(first["size"]["id"], size, "a new {units} drawing is {size}: {first}");
        assert_eq!(first["scale"]["paper_unit"].as_str().map(str::to_lowercase).as_deref(), Some(page_unit), "{first}");
        assert_eq!(first["scale"]["preset"], "none", "a new drawing has no scale: {first}");
        for (family, first_scale, paper_unit, drawing_unit) in FAMILIES {
            // The page starts at a scale of another family, and not the first of its own, so the family's choice has something to change.
            let other = if family == "civil engineering" { "arch_1_4" } else { "civil_50" };
            run_command(&mut w, "page.scale", json!({"preset": other}));
            open_tab(&mut w);
            assert_eq!(tab(&w)["choice"], "predefined", "{units}: a page at {other} opens on Pre-defined scale");
            assert_eq!(tab(&w)["preset"], other);
            choose_family(&mut w, family);
            assert_eq!(tab(&w)["family"], family, "{units}");
            assert_eq!(tab(&w)["preset"], first_scale, "{units}: {family} opens on its first scale");
            assert_eq!(shown(&w, "Pre-defined drawing scale"), scale_name(first_scale), "{units}: the scale box shows {family}'s first scale");
            assert_eq!(shown(&w, "Drawing scale family"), family_words(family));
            ok(&mut w);
            let now = setup(&mut w);
            assert_eq!(now["scale"]["preset"], first_scale, "{units} {family}: {now}");
            assert_eq!(
                now["scale"]["paper_unit"].as_str().map(str::to_lowercase).as_deref(),
                Some(form(family, paper_unit)),
                "{units} {family}: {now}"
            );
            assert_eq!(
                now["scale"]["drawing_unit"].as_str().map(str::to_lowercase).as_deref(),
                Some(form(family, drawing_unit)),
                "{units} {family}: {now}"
            );
            assert!(near(now["width"].as_f64().unwrap(), first["width"].as_f64().unwrap()), "the page keeps its size on paper: {now}");
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The family's words in the box: each word with a capital.
fn family_words(family: &str) -> &'static str {
    match family {
        "architectural" => "Architectural",
        "civil engineering" => "Civil Engineering",
        "metric" => "Metric",
        _ => "Mechanical Engineering",
    }
}

/// The tab's layout: No scale (1:1), Pre-defined scale with the family box and the scale box under it, then Custom scale with its boxes, one
/// under the other; the boxes of a choice that is not made are greyed. The family box lists the four families in order, and the scale box the
/// family's scales in the order of the table.
#[test]
fn the_tab_has_three_choices_and_a_family_box_over_a_scale_box() {
    let mut w = drawing_in("us");
    open_tab(&mut w);
    assert_eq!(w.get_by_label("No scale (1:1)").accesskit_node().toggled(), Some(Toggled::True), "a new drawing has no scale");
    assert_eq!(w.get_by_label("Pre-defined scale").accesskit_node().toggled(), Some(Toggled::False));
    assert_eq!(w.get_by_label("Custom scale").accesskit_node().toggled(), Some(Toggled::False));
    assert_eq!(tab(&w)["choice"], "none");
    // Top to bottom.
    let order = [
        "pagesetup.scale.none",
        "pagesetup.scale.predefined",
        "pagesetup.scale.family",
        "pagesetup.scale.preset",
        "pagesetup.scale.custom",
        "pagesetup.scale.paper",
    ];
    for pair in order.windows(2) {
        let (above, below) = (rect_of(&w, pair[0]), rect_of(&w, pair[1]));
        assert!(above.bottom() <= below.top() + 0.5, "{} is above {}: {above:?} {below:?}", pair[0], pair[1]);
    }
    // The two boxes sit under the Pre-defined scale choice, indented, the one over the other.
    let (choice, family, scale) =
        (rect_of(&w, "pagesetup.scale.predefined"), rect_of(&w, "pagesetup.scale.family"), rect_of(&w, "pagesetup.scale.preset"));
    assert!(family.left() > choice.left() + 4.0, "the family box is indented under its choice: {family:?} {choice:?}");
    assert!((family.left() - scale.left()).abs() < 0.5, "the two boxes line up: {family:?} {scale:?}");
    // Greyed while their choice is not made.
    for name in ["pagesetup.scale.family", "pagesetup.scale.preset", "pagesetup.scale.paper", "pagesetup.scale.drawing"] {
        assert!(!is_enabled(&w, name), "{name} is greyed with No scale chosen");
    }
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    assert_eq!(tab(&w)["choice"], "predefined");
    assert!(is_enabled(&w, "pagesetup.scale.family") && is_enabled(&w, "pagesetup.scale.preset"));
    assert!(!is_enabled(&w, "pagesetup.scale.paper") && !is_enabled(&w, "pagesetup.scale.drawing"), "the custom boxes are greyed");
    // A US page with no scale chooses Metric, 1 : 1000, as every page does.
    assert_eq!(tab(&w)["family"], "metric");
    assert_eq!(tab(&w)["preset"], "metric_1_1000");
    // The family box lists the four families, in order.
    press(&mut w, "pagesetup.scale.family");
    w.rest();
    let mut rows = elements_named(&w, "pagesetup.scale.family.");
    rows.sort_by(|a, b| a.1.min.y.partial_cmp(&b.1.min.y).unwrap());
    let words: Vec<&str> = rows.iter().map(|(n, ..)| n.strip_prefix("pagesetup.scale.family.").unwrap()).collect();
    assert_eq!(words, ["architectural", "civil engineering", "metric", "mechanical engineering"]);
    for words in ["Architectural", "Civil Engineering", "Metric", "Mechanical Engineering"] {
        w.get_by_label(words);
    }
    press(&mut w, "pagesetup.scale.family.metric");
    w.rest();
    // The scale box lists the family's scales and no other, in the table's order.
    press(&mut w, "pagesetup.scale.preset");
    w.rest();
    // (The scale of no family, `none`, is a choice of its own: `pagesetup.scale.none` is its radio button and no row of the box.)
    let mut rows: Vec<(String, Rect, bool)> = elements_named(&w, "pagesetup.scale.")
        .into_iter()
        .filter(|(n, ..)| SCALES.iter().filter(|s| s.kind != 0).any(|s| n == &format!("pagesetup.scale.{}", s.id)))
        .collect();
    rows.sort_by(|a, b| a.1.min.y.partial_cmp(&b.1.min.y).unwrap());
    let ids: Vec<&str> = rows.iter().map(|(n, ..)| n.strip_prefix("pagesetup.scale.").unwrap()).collect();
    let want: Vec<&str> = SCALES.iter().filter(|s| s.kind == 4).map(|s| s.id).collect();
    assert_eq!(ids, want, "the scale box holds Metric's scales, in order");
    press(&mut w, "pagesetup.scale.metric_1_100");
    w.rest();
    assert_eq!(tab(&w)["preset"], "metric_1_100");
    // Custom scale lights its boxes and greys the other two.
    press(&mut w, "pagesetup.scale.custom");
    w.rest();
    assert_eq!(tab(&w)["choice"], "custom");
    assert!(is_enabled(&w, "pagesetup.scale.paper") && is_enabled(&w, "pagesetup.scale.drawing"));
    assert!(!is_enabled(&w, "pagesetup.scale.family") && !is_enabled(&w, "pagesetup.scale.preset"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// An A4 drawing with no scale chooses Metric when Pre-defined scale is first chosen, on its first scale; a page at a
/// listed scale opens on its own family and scale (ours: no such page was observed).
#[test]
fn a_metric_page_with_no_scale_chooses_metric_and_a_scaled_page_opens_on_its_own_family() {
    let mut w = drawing_in("metric");
    open_tab(&mut w);
    assert_eq!(tab(&w)["choice"], "none");
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    assert_eq!(tab(&w)["family"], "metric");
    assert_eq!(tab(&w)["preset"], "metric_1_1000");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    run_command(&mut w, "page.scale", json!({"preset": "mech_4_1"}));
    open_tab(&mut w);
    assert_eq!(tab(&w)["choice"], "predefined");
    assert_eq!(tab(&w)["family"], "mechanical engineering");
    assert_eq!(tab(&w)["preset"], "mech_4_1");
    assert_eq!(shown(&w, "Pre-defined drawing scale"), "4 : 1");
    assert_eq!(w.state().ui_panics(), 0);
}

/// OK sends the scale chosen as one command, one undo step that puts the page back exactly; nothing is sent before OK. No scale (1:1) is a
/// choice of its own, and so is a page that keeps the scale it had: OK then sends nothing.
#[test]
fn ok_applies_the_chosen_scale_in_one_undo_step() {
    let mut w = drawing_in("us");
    let before = setup(&mut w);
    let revision = w.state().session().revision();
    open_tab(&mut w);
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    choose_family(&mut w, "metric");
    choose(&mut w, "pagesetup.scale.preset", "pagesetup.scale.metric_1_100");
    assert_eq!(w.state().session().revision(), revision, "the tab has sent nothing yet");
    ok(&mut w);
    let now = setup(&mut w);
    assert_eq!(now["scale"]["preset"], "metric_1_100", "{now}");
    assert!(near(now["drawing"]["units_per_inch"].as_f64().unwrap(), 100.0), "{now}");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), before, "one undo step puts the page back exactly");
    // No scale (1:1) takes a scaled page back to 1:1.
    run_command(&mut w, "page.scale", json!({"preset": "arch_1_4"}));
    let scaled = setup(&mut w);
    open_tab(&mut w);
    press(&mut w, "pagesetup.scale.none");
    w.rest();
    assert_eq!(tab(&w)["choice"], "none");
    ok(&mut w);
    assert_eq!(setup(&mut w)["scale"]["preset"], "none");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(setup(&mut w), scaled, "one undo step");
    // A family chosen and then its scale chosen back: nothing changed, so nothing is sent.
    let revision = w.state().session().revision();
    open_tab(&mut w);
    choose_family(&mut w, "metric");
    choose_family(&mut w, "architectural");
    choose(&mut w, "pagesetup.scale.preset", "pagesetup.scale.arch_1_4");
    ok(&mut w);
    assert_eq!(w.state().session().revision(), revision, "the page keeps its scale and nothing is sent");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Cancel sends nothing, whatever the family boxes hold.
#[test]
fn cancel_after_a_family_is_chosen_sends_nothing() {
    let mut w = drawing_in("metric");
    let revision = w.state().session().revision();
    open_tab(&mut w);
    press(&mut w, "pagesetup.scale.predefined");
    w.rest();
    choose_family(&mut w, "civil engineering");
    press(&mut w, "pagesetup.cancel");
    w.rest();
    assert!(w.state().window_state()["pageSetup"].is_null());
    assert!(tab(&w).is_null(), "the window reports no tab with the dialog closed");
    assert_eq!(w.state().session().revision(), revision);
}

/// The tab in a narrow and a wide window: every control is inside the window across, and none overlaps another. With `SCALEFAMILY_EVIDENCE` set
/// to a folder, the frames are painted there for a person to look at.
#[test]
fn the_tab_fits_narrow_and_wide_windows_and_can_be_looked_at() {
    let evidence = std::env::var_os("SCALEFAMILY_EVIDENCE").map(std::path::PathBuf::from);
    for size in [[480.0_f32, 420.0], [1280.0, 900.0]] {
        let textures = crate::stencils::stencils::Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "page.scale", json!({"preset": "civil_20"}));
        open_tab(&mut w);
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]));
        let names =
            ["pagesetup.scale.none", "pagesetup.scale.predefined", "pagesetup.scale.family", "pagesetup.scale.preset", "pagesetup.scale.custom"];
        let rects: Vec<Rect> = names.iter().map(|n| rect_of(&w, n)).collect();
        for (name, rect) in names.iter().zip(&rects) {
            assert!(rect.min.x >= -0.5 && rect.max.x <= screen.max.x + 0.5, "{name} leaves a {size:?} window: {rect:?}");
        }
        for (i, a) in rects.iter().enumerate() {
            for (j, b) in rects.iter().enumerate().skip(i + 1) {
                assert!(!a.shrink(0.5).intersects(b.shrink(0.5)), "{} overlaps {} in a {size:?} window: {a:?} {b:?}", names[i], names[j]);
            }
        }
        if let Some(dir) = &evidence {
            std::fs::create_dir_all(dir).unwrap();
            let tag = format!("{}x{}", size[0], size[1]);
            crate::stencils::stencils::save_png(&dir.join(format!("scale-tab-{tag}.png")), crate::stencils::stencils::paint(&w, &textures));
            press(&mut w, "pagesetup.scale.family");
            w.rest();
            crate::stencils::stencils::save_png(&dir.join(format!("scale-tab-{tag}-families.png")), crate::stencils::stencils::paint(&w, &textures));
            press(&mut w, "pagesetup.scale.family.metric");
            w.rest();
            press(&mut w, "pagesetup.scale.preset");
            w.rest();
            crate::stencils::stencils::save_png(&dir.join(format!("scale-tab-{tag}-metric.png")), crate::stencils::stencils::paint(&w, &textures));
            let at = rect_of(&w, "pagesetup.scale.metric_1_1000").center();
            click(&mut w, at);
            w.rest();
            press(&mut w, "pagesetup.scale.custom");
            w.rest();
            crate::stencils::stencils::save_png(&dir.join(format!("scale-tab-{tag}-custom.png")), crate::stencils::stencils::paint(&w, &textures));
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

// ---- Pre-defined scale opens on Metric, 1 : 1000 -------------------------------------

/// The custom scale's boxes as the window reports them: the two lengths and their units.
fn custom(w: &Window) -> Value {
    tab(w)["custom"].clone()
}

/// On a new US drawing and a new metric drawing alike, the tab opens on No scale (1:1), and Pre-defined scale fills its two boxes, both live, with
/// Metric and 1 : 1000; the greyed Custom scale boxes show that pair, 1 mm and 1 m. A family drafted there and cancelled leaves nothing behind.
#[test]
fn pre_defined_scale_opens_on_metric_1_to_1000_on_a_us_page_and_a_metric_page() {
    for units in ["us", "metric"] {
        let mut w = drawing_in(units);
        open_tab(&mut w);
        assert_eq!(tab(&w)["choice"], "none", "{units}: a new drawing opens on No scale (1:1)");
        press(&mut w, "pagesetup.scale.predefined");
        w.rest();
        assert_eq!(tab(&w)["family"], "metric", "{units}");
        assert_eq!(tab(&w)["preset"], "metric_1_1000", "{units}");
        assert_eq!(shown(&w, "Drawing scale family"), "Metric", "{units}");
        assert_eq!(shown(&w, "Pre-defined drawing scale"), "1 : 1000", "{units}");
        assert!(is_enabled(&w, "pagesetup.scale.family") && is_enabled(&w, "pagesetup.scale.preset"), "{units}: both boxes are live");
        assert_eq!(custom(&w), json!({"paper": "1", "paper_unit": "mm", "drawing": "1", "drawing_unit": "m"}), "{units}: the greyed custom boxes");
        // Architectural and its first scale, drafted and cancelled.
        choose_family(&mut w, "architectural");
        assert_eq!(tab(&w)["preset"], "arch_3_32");
        press(&mut w, "pagesetup.cancel");
        w.rest();
        open_tab(&mut w);
        press(&mut w, "pagesetup.scale.predefined");
        w.rest();
        assert_eq!(
            (tab(&w)["family"].clone(), tab(&w)["preset"].clone()),
            (json!("metric"), json!("metric_1_1000")),
            "{units}: nothing is left behind"
        );
        press(&mut w, "pagesetup.cancel");
        w.rest();
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// On a page whose applied scale is a Custom one (1 in = 36 in on a US page, 1 mm = 36 mm on a metric one), Pre-defined scale shows Metric,
/// 1 : 1000 too, the greyed Custom boxes read 1 mm and 1 m, and Cancel keeps the applied Custom scale and both its lengths.
#[test]
fn cancel_after_pre_defined_keeps_an_applied_custom_scale() {
    for (units, unit) in [("us", "in"), ("metric", "mm")] {
        let mut w = drawing_in(units);
        run_command(&mut w, "page.scale", json!({"paper": 1, "paper_unit": unit, "drawing": 36, "drawing_unit": unit}));
        let applied = setup(&mut w);
        assert!(applied["scale"]["preset"].is_null(), "{units}: a custom scale: {applied}");
        let revision = w.state().session().revision();
        open_tab(&mut w);
        assert_eq!(tab(&w)["choice"], "custom", "{units}");
        assert_eq!(custom(&w), json!({"paper": "1", "paper_unit": unit, "drawing": "36", "drawing_unit": unit}), "{units}");
        press(&mut w, "pagesetup.scale.predefined");
        w.rest();
        assert_eq!(tab(&w)["family"], "metric", "{units}");
        assert_eq!(tab(&w)["preset"], "metric_1_1000", "{units}");
        assert_eq!(custom(&w), json!({"paper": "1", "paper_unit": "mm", "drawing": "1", "drawing_unit": "m"}), "{units}: the greyed custom boxes");
        assert!(!is_enabled(&w, "pagesetup.scale.paper") && !is_enabled(&w, "pagesetup.scale.drawing"));
        press(&mut w, "pagesetup.cancel");
        w.rest();
        assert_eq!(w.state().session().revision(), revision, "{units}: Cancel sends nothing");
        assert_eq!(setup(&mut w), applied, "{units}: the applied custom scale is kept");
        open_tab(&mut w);
        assert_eq!(tab(&w)["choice"], "custom", "{units}: reopened on the custom scale");
        assert_eq!(custom(&w), json!({"paper": "1", "paper_unit": unit, "drawing": "36", "drawing_unit": unit}), "{units}: both lengths kept");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
