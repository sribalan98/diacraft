//! The theme colour sets in the Design tab's Variants gallery, Colors menu: a row for each set with its name, its swatches and its own miniature landscape, a press
//! that gives the page the colours, and the preview under the pointer. The pointer is given to egui as a person's would be; what is checked is the document the engine's commands
//! changed and what the window drew.

use diacraft_engine::theme;
use egui::accesskit::Toggled;
use egui::epaint::{ClippedShape, Shape};
use egui::{Color32, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::dialogs::colors::theme_color::{colour_at, design_window, tile_centre};
use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, elements_named, move_to, run_command};
use crate::window::widgets::tall_menus::bring_into_view;

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn theme_list(w: &mut Window) -> Value {
    w.state_mut().execute("theme.list", &json!({})).unwrap()
}

/// The ids and names of the colour sets, in the order `theme.list` gives them.
fn sets(w: &mut Window) -> Vec<(String, String)> {
    theme_list(w)["color_sets"]
        .as_array()
        .expect("theme.list names the colour sets")
        .iter()
        .map(|s| (s["id"].as_str().unwrap().to_owned(), s["name"].as_str().unwrap().to_owned()))
        .collect()
}

/// Opens the arrow of the Variants gallery and its Colors menu.
fn open_colors(w: &mut Window) {
    click_on(w, "ribbon.Design.ThemeVariantsGallery.more");
    click_on(w, "menu.ThemeColorsGallery");
}

/// The rows of the colour sets the last frame drew, in order (the elements `menu.colorset.<id>`; the picture of a row has a longer name).
fn row_names(w: &Window) -> Vec<String> {
    elements_named(w, "menu.colorset.").into_iter().map(|(name, _, _)| name).filter(|name| !name.ends_with(".art")).collect()
}

fn design_tab(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    w
}

// ---- what the menu holds -----------------------------------------------------------------------------------------------------------------

#[test]
fn the_colors_menu_lists_every_colour_set_by_name_and_a_press_gives_the_page_its_colours_in_one_step() {
    // Tall enough for every row to be on the screen.
    let mut w = design_tab([1600.0, 1600.0]);
    // The Colors menu lives in the Variants gallery, which waits for a theme.
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    let all = sets(&mut w);
    assert_eq!(all.len(), 24);
    open_colors(&mut w);
    let rows: Vec<String> = all.iter().map(|(id, _)| format!("menu.colorset.{id}")).collect();
    assert_eq!(row_names(&w), rows, "a row for each set, in the catalogue's order");
    for (row, (_, name)) in rows.iter().zip(&all) {
        assert!(is_enabled(&w, row), "{name}: a set can be given to the page");
        assert_ne!(w.get_by_label(name).accesskit_node().toggled(), Some(Toggled::True), "{name}: no set is the page's yet");
    }
    let revision = w.state().session().revision();
    click_on(&mut w, "menu.colorset.fennel_bank");
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!(page["color_set"], "fennel_bank", "{page}");
    assert_eq!(w.state().session().revision(), revision + 1, "one command, one step");
    assert!(w.state().element("menu.colorset.fennel_bank").is_none(), "a row chosen closes the menu");
    open_colors(&mut w);
    assert_eq!(w.get_by_label("Fennel Bank").accesskit_node().toggled(), Some(Toggled::True), "the page's set is marked");
    assert_ne!(w.get_by_label("Brine Ledger").accesskit_node().toggled(), Some(Toggled::True));
    w.key_press(egui::Key::Escape);
    w.rest();
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(theme_list(&mut w)["page"]["color_set"], Value::Null, "one undo takes the set back");
}

#[test]
fn a_press_on_a_set_of_a_themed_page_keeps_the_theme_and_changes_the_colours() {
    let mut w = design_tab([1600.0, 1600.0]);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool", "variant": 3}));
    open_colors(&mut w);
    click_on(&mut w, "menu.colorset.copper_flake");
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!((page["color_set"].clone(), page["layout_theme"].clone()), (json!("copper_flake"), json!("tidepool")), "{page}");
    assert_eq!(page["styles"], 3, "the style variant stays");
}

// ---- what a row shows ----------------------------------------------------------------------------------------------------------------------

/// Every colour painted by `shape` and the shapes inside it.
fn colours_of(shape: &Shape, into: &mut Vec<Color32>) {
    match shape {
        Shape::Vec(all) => all.iter().for_each(|s| colours_of(s, into)),
        Shape::Rect(r) => into.extend([r.fill, r.stroke.color]),
        Shape::Circle(c) => into.extend([c.fill, c.stroke.color]),
        Shape::Ellipse(e) => into.extend([e.fill, e.stroke.color]),
        Shape::Path(p) => {
            into.push(p.fill);
            if let egui::epaint::ColorMode::Solid(c) = &p.stroke.color {
                into.push(*c);
            }
        }
        Shape::LineSegment { stroke, .. } => into.push(stroke.color),
        Shape::Mesh(m) => into.extend(m.vertices.iter().map(|v| v.color)),
        Shape::Text(t) => {
            into.extend(t.galley.job.sections.iter().map(|s| s.format.color));
            into.push(t.fallback_color);
            into.extend(t.override_text_color);
        }
        _ => {}
    }
}

/// The painted shapes whose middle lies inside `area`.
fn inside(shapes: &[ClippedShape], area: Rect) -> Vec<&Shape> {
    fn walk<'a>(shape: &'a Shape, area: Rect, out: &mut Vec<&'a Shape>) {
        match shape {
            Shape::Vec(all) => all.iter().for_each(|s| walk(s, area, out)),
            Shape::Noop => {}
            other => {
                let bounds = other.visual_bounding_rect();
                if bounds.is_finite()
                    && area.expand(1.0).contains(bounds.center())
                    && bounds.width() <= area.width() + 3.0
                    && bounds.height() <= area.height() + 3.0
                {
                    out.push(other);
                }
            }
        }
    }
    let mut out = Vec::new();
    for clipped in shapes {
        walk(&clipped.shape, area, &mut out);
    }
    out
}

fn colour32(hex: &str) -> Color32 {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Every colour painted inside `area` of the last frame.
fn painted_in(w: &Window, area: Rect) -> Vec<Color32> {
    let mut painted = Vec::new();
    inside(&w.output().shapes, area).iter().for_each(|s| colours_of(s, &mut painted));
    painted
}

/// The `theme.list` row of the colour set `id`.
fn set_of(w: &mut Window, id: &str) -> Value {
    theme_list(w)["color_sets"]
        .as_array()
        .expect("theme.list names the colour sets")
        .iter()
        .find(|s| s["id"] == id)
        .unwrap_or_else(|| panic!("theme.list has no set {id}"))
        .clone()
}

/// The six colours of variant `place` of `set`.
fn variant_colours(set: &Value, place: usize) -> Vec<Color32> {
    set["variants"][place]["colours"].as_array().unwrap().iter().take(6).map(|v| colour32(v.as_str().unwrap())).collect()
}

/// Asserts that every colour of variant `place` of `set` is painted inside `area`.
fn assert_variant_painted(w: &Window, area: Rect, set: &Value, place: usize, what: &str) {
    let painted = painted_in(w, area);
    for colour in variant_colours(set, place) {
        assert!(painted.contains(&colour), "{what} shows variant {place}'s colour {colour:?}");
    }
}

#[test]
fn a_row_paints_the_sets_exact_swatches_and_its_own_motif_in_its_own_inks() {
    let mut w = design_tab([1600.0, 1600.0]);
    // The Variants gallery, and so its Colors menu, waits for a theme.
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    let listed = theme_list(&mut w)["color_sets"].clone();
    open_colors(&mut w);
    let mut signatures = std::collections::BTreeMap::new();
    for set in listed.as_array().unwrap() {
        let (id, name) = (set["id"].as_str().unwrap(), set["name"].as_str().unwrap());
        let c = &set["colours"];
        let hexes = |keys: &[&str]| keys.iter().map(|k| colour32(c[*k].as_str().unwrap())).collect::<Vec<_>>();
        let accents: Vec<Color32> = c["accents"].as_array().unwrap().iter().map(|v| colour32(v.as_str().unwrap())).collect();
        let others = hexes(&["light_background", "dark_background", "text_on_light", "text_on_dark"]);
        let (row, art) = (rect_of(&w, &format!("menu.colorset.{id}")), rect_of(&w, &format!("menu.colorset.{id}.art")));
        assert!(row.contains_rect(art), "{name}: the motif is in its row");
        let shapes = &w.output().shapes;
        let mut painted = Vec::new();
        inside(shapes, row).iter().for_each(|s| colours_of(s, &mut painted));
        for (n, colour) in accents.iter().enumerate() {
            assert!(painted.contains(colour), "{name}: accent {} {colour:?} is not drawn", n + 1);
        }
        for (colour, what) in others.iter().zip(["light background", "dark background", "text on light", "text on dark"]) {
            assert!(painted.contains(colour), "{name}: the {what} {colour:?} is not drawn");
        }
        // The motif: shapes in its own area (the frame round it, an outline with no fill, is not one), in the set's own inks (the accents and the light background, which is its sky),
        // and no picture.
        let motif: Vec<&Shape> = inside(shapes, art).into_iter().filter(|s| !matches!(s, Shape::Rect(r) if r.fill == Color32::TRANSPARENT)).collect();
        assert!(motif.len() >= 3, "{name}: a landscape is several shapes, not {}", motif.len());
        assert!(
            !motif.iter().any(|s| matches!(s, Shape::Mesh(m) if m.texture_id != egui::TextureId::default())),
            "{name}: the motif is drawn from shapes, never a picture"
        );
        let mut inked = Vec::new();
        motif.iter().for_each(|s| colours_of(s, &mut inked));
        let allowed: Vec<Color32> = accents.iter().copied().chain([others[0], Color32::TRANSPARENT]).collect();
        for colour in &inked {
            assert!(allowed.contains(colour), "{name}: the motif paints {colour:?}, which is no ink of the set");
        }
        let used = accents.iter().filter(|a| inked.contains(a)).count();
        assert!(used >= 3, "{name}: the motif uses {used} of the accents");
        // Its shape, told by what is drawn relative to the area, differs from every other set's.
        let outline: Vec<String> = motif
            .iter()
            .map(|s| {
                let b = s.visual_bounding_rect();
                format!("{:.0},{:.0},{:.0},{:.0}", b.min.x - art.min.x, b.min.y - art.min.y, b.width(), b.height())
            })
            .collect();
        if let Some(other) = signatures.insert(outline.join(";"), name.to_owned()) {
            panic!("{name} and {other} draw the same motif");
        }
    }
    assert_eq!(signatures.len(), 24);
}

// ---- the preview ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_row_under_the_pointer_previews_the_set_on_the_page_and_leaving_shows_the_page_as_it_was() {
    let (mut w, page_last, preview_last, _) = design_window();
    w.state_mut().execute("theme.apply", &json!({"theme": "tidepool"})).unwrap();
    w.rest();
    let revision = w.state().session().revision();
    let before = colour_at(&page_last, 3.0, 4.0);
    open_colors(&mut w);
    bring_into_view(&mut w, "menu.colorset.brine_ledger").expect("the first set can be brought into view");
    let at = tile_centre(&w, "menu.colorset.brine_ledger");
    for _ in 0..4 {
        move_to(&mut w, at);
    }
    w.rest();
    assert!(w.state().canvas_report().preview, "the page shows the preview");
    let shown = colour_at(&preview_last, 3.0, 4.0);
    assert_ne!(shown, before, "the colours of the set");
    // Brine Ledger's first accent as the first style of the first variant draws it: a tint of 40 percent in linear light.
    let listed = theme_list(&mut w)["color_sets"][0].clone();
    assert_eq!(listed["id"], "brine_ledger");
    let accent = colour32(listed["colours"]["accents"][0].as_str().unwrap());
    let tint = |c: u8| {
        let x = f64::from(c) / 255.0;
        let l = if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
        let l = l * 0.4 + 0.6;
        let y = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
        (y * 255.0).round() as u8
    };
    assert_eq!(shown, [tint(accent.r()), tint(accent.g()), tint(accent.b())]);
    assert_eq!(w.state().session().revision(), revision, "a preview is no edit");
    assert_eq!(theme::selection_of(w.state().session().document().unwrap(), 1).unwrap().colours, 1001);
    // The pointer leaves: the page is its own again.
    move_to(&mut w, egui::pos2(5.0, 5.0));
    move_to(&mut w, egui::pos2(6.0, 6.0));
    w.rest();
    assert!(!w.state().canvas_report().preview, "the preview is gone");
}

// ---- a short window ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_short_window_scrolls_to_the_last_set() {
    let mut w = design_tab([900.0, 420.0]);
    // The Variants gallery waits for a theme, and then its colour variants work.
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    open_colors(&mut w);
    for n in 0..4 {
        assert!(is_enabled(&w, &format!("menu.variant.colors.{n}")), "colour variant {n} works on a themed page");
    }
    bring_into_view(&mut w, "menu.colorset.lantern_sound").expect("the last set can be reached by scrolling");
    click_on(&mut w, "menu.colorset.lantern_sound");
    assert_eq!(theme_list(&mut w)["page"]["color_set"], "lantern_sound");
}

// ---- the variants after a set --------------------------------------------------------------------------------------------------------------

#[test]
fn a_themed_page_with_a_colour_set_keeps_the_sets_variants_usable_and_applies_them() {
    let mut w = design_tab([1600.0, 1600.0]);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool", "variant": 3}));
    open_colors(&mut w);
    click_on(&mut w, "menu.colorset.copper_flake");
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!(page["theme"], "custom", "a set's colours are no theme of the list: {page}");
    assert_eq!((page["color_set"].clone(), page["layout_theme"].clone()), (json!("copper_flake"), json!("tidepool")), "{page}");
    // The theme marker stays truthful: the page's colours are the set's, not Tidepool's.
    assert_ne!(w.get_by_label("Tidepool").accesskit_node().toggled(), Some(Toggled::True), "no built-in theme is pressed");
    let set = set_of(&mut w, "copper_flake");
    // The Variants strip: four working tiles, each in the applied set's own colours.
    for place in 0..4 {
        let tile = format!("ribbon.Design.variant.{place}");
        assert!(is_enabled(&w, &tile), "variant {place} works on a page with a colour set");
        assert_variant_painted(&w, rect_of(&w, &tile), &set, place, &tile);
    }
    // The Colors menu: four working rows in those colours too.
    open_colors(&mut w);
    for place in 0..4 {
        let row = format!("menu.variant.colors.{place}");
        assert!(is_enabled(&w, &row), "colour variant {place} works on a page with a colour set");
        assert_variant_painted(&w, rect_of(&w, &row), &set, place, &row);
    }
    // A row moves the colours alone; the style variant, the set and the layout stay.
    click_on(&mut w, "menu.variant.colors.1");
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!((page["colors"].as_u64(), page["styles"].as_u64()), (Some(1), Some(3)), "{page}");
    assert_eq!((page["color_set"].clone(), page["layout_theme"].clone()), (json!("copper_flake"), json!("tidepool")), "{page}");
    // A ribbon tile moves both, and still keeps the set and the layout.
    click_on(&mut w, "ribbon.Design.variant.3");
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!((page["colors"].as_u64(), page["styles"].as_u64()), (Some(3), Some(3)), "{page}");
    assert_eq!((page["color_set"].clone(), page["layout_theme"].clone()), (json!("copper_flake"), json!("tidepool")), "{page}");
}

#[test]
fn a_colour_set_on_an_unthemed_page_gives_the_variants_and_the_pickers_work() {
    let mut w = design_tab([1600.0, 1600.0]);
    // Before any theme the gallery and the pickers stay quiet, so the set is given by its command.
    assert!(!is_enabled(&w, "ribbon.Design.ThemeVariantsGallery"), "the Variants gallery needs a theme");
    for place in 0..4 {
        assert!(!is_enabled(&w, &format!("ribbon.Design.variant.{place}")), "variant {place} needs a theme");
    }
    run_command(&mut w, "theme.color_set", json!({"set": "fennel_bank"}));
    w.rest();
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!(page["theme"], "custom", "{page}");
    assert_eq!(page["color_set"], "fennel_bank", "{page}");
    assert_eq!(page["layout_theme"], Value::Null, "the set is the page's whole theme part: {page}");
    let set = set_of(&mut w, "fennel_bank");
    for place in 0..4 {
        let tile = format!("ribbon.Design.variant.{place}");
        assert!(is_enabled(&w, &tile), "variant {place} works on a page with a set's whole part");
        assert_variant_painted(&w, rect_of(&w, &tile), &set, place, &tile);
    }
    open_colors(&mut w);
    for place in 0..4 {
        let row = format!("menu.variant.colors.{place}");
        assert!(is_enabled(&w, &row), "colour variant {place} works on a page with a set's whole part");
        assert_variant_painted(&w, rect_of(&w, &row), &set, place, &row);
    }
    click_on(&mut w, "menu.variant.colors.2");
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!((page["colors"].as_u64(), page["styles"].as_u64()), (Some(2), Some(0)), "{page}");
    assert_eq!((page["color_set"].clone(), page["layout_theme"].clone()), (json!("fennel_bank"), Value::Null), "{page}");
    click_on(&mut w, "ribbon.Design.variant.1");
    let page = theme_list(&mut w)["page"].clone();
    assert_eq!((page["colors"].as_u64(), page["styles"].as_u64()), (Some(1), Some(1)), "{page}");
    assert_eq!((page["color_set"].clone(), page["layout_theme"].clone()), (json!("fennel_bank"), Value::Null), "{page}");
}

/// The Variants strip and the Colors menu after a set, written to the folder `COLORSET_DUMP` names: not a test of anything, but the picture a person looks at.
#[test]
#[ignore = "writes the variant controls after a set to COLORSET_DUMP, for a person to look at"]
fn a_look_at_the_variants_after_a_set() {
    let dir = std::path::PathBuf::from(std::env::var_os("COLORSET_DUMP").expect("COLORSET_DUMP names the folder to write to"));
    let mut w = design_tab([1600.0, 1600.0]);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool", "variant": 3}));
    open_colors(&mut w);
    click_on(&mut w, "menu.colorset.copper_flake");
    let strip = (0..4).map(|n| rect_of(&w, &format!("ribbon.Design.variant.{n}"))).reduce(Rect::union).expect("the four tiles").expand(6.0);
    crate::stencils::stencil_tiles::pixels(&w, strip).write_png(&dir.join("variants-strip-after-set.png"));
    open_colors(&mut w);
    let rows = (0..4).map(|n| rect_of(&w, &format!("menu.variant.colors.{n}"))).reduce(Rect::union).expect("the four rows");
    let chosen = rect_of(&w, "menu.colorset.copper_flake");
    crate::stencils::stencil_tiles::pixels(&w, rows.union(chosen).expand(6.0)).write_png(&dir.join("colors-menu-after-set.png"));
}
