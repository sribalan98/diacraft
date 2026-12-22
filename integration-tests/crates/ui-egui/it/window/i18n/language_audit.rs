//! The ribbon, Options, Language and the Distribute Shapes dialog in the pseudo language: the language that writes every text it looks up between `⟦` and `⟧`, so that a word drawn without
//! its marks was written outside the lookup. The tabs, their menus, sub-menus and tips, the folded groups, the tab overflow menu, the canvas menus and the
//! Language page are opened and every word they paint is judged.
//!
//! What is not the window's own words stays unmarked and is let through: the names the engine's tables give (themes, sizes, styles, designs, line ends), the
//! descriptions of the tips table (English until they are translated), shortcuts, numbers, document names, the font in the Font box and a few type samples. A tip's
//! title is judged and not its notes: why a control is off is a message of the engine or the window, translated with the messages. The engine's names are listed by
//! [`engine_names`].

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::Session;
use diacraft_engine::doc::lang;
use diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES;
use diacraft_engine::draw::container::{DESIGNS, GALLERY};
use diacraft_engine::draw::data_graphic::definition::ItemType;
use diacraft_engine::draw::decor::{self, Family};
use diacraft_engine::draw::paper::SIZES;
use diacraft_engine::draw::relayout::org_family;
use diacraft_engine::line_styles::{DASH_STYLES, END_DESIGNS};
use diacraft_engine::theme::{STANDARD_COLOURS, VARIANT_NAMES};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::ribbon::spec::{self, Body, Ctl, Kind, Slot, all_tabs};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Shape, pos2};
use serde_json::{Value, json};

use crate::support::{Window, click, input, move_to, run_command, stepped_window};

/// Wide enough that no group folds and no tab overflows.
const WIDE: [f32; 2] = [2600.0, 1000.0];
/// Narrow enough that groups fold into buttons and tabs go behind a menu.
const NARROW: [f32; 2] = [720.0, 900.0];

/// The height of the status bar at the window's foot, whose words are not the ribbon's.
const STATUS_BAR: f32 = 40.0;

/// The pages of the Options dialog's list, and those of them that open on the desktop.
const OPTIONS_PAGES: [&str; 10] =
    ["General", "Proofing", "Save", "Language", "Accessibility", "Advanced", "Customize Ribbon", "Quick Access Toolbar", "Add-ins", "Trust Center"];

const OPTIONS_PAGES_THAT_OPEN: [&str; 6] = ["General", "Proofing", "Save", "Language", "Advanced", "Customize Ribbon"];

/// What the audit lets through, and what it found.
struct Audit {
    exempt: BTreeSet<String>,
    descriptions: Vec<String>,
    /// A word drawn without its marks, and where it was first seen.
    found: BTreeMap<String, String>,
}

impl Audit {
    fn new() -> Audit {
        let mut exempt = engine_names();
        exempt.extend(["Aa", "Abc", "abc", "Learn more", "DiaCraft"].map(str::to_owned));
        Audit { exempt, descriptions: tip_descriptions(), found: BTreeMap::new() }
    }

    /// Judges every text of `texts`, which was seen `at`.
    fn judge(&mut self, texts: &[String], at: &str) {
        for text in texts {
            for line in text.lines() {
                let plain = unmarked(line);
                if !has_words(&plain) || self.let_through(&plain, text) {
                    continue;
                }
                self.found.entry(plain).or_insert_with(|| at.to_owned());
            }
        }
    }

    fn let_through(&self, plain: &str, whole: &str) -> bool {
        let trimmed = plain.trim().trim_end_matches([':', '\u{b7}', ' ']);
        if self.exempt.contains(trimmed) || is_shortcut(trimmed) || is_measure(trimmed) || is_drawing_name(trimmed) {
            return true;
        }
        // A name cut to its room ends in an ellipsis: the start of a name is let through.
        if let Some(start) = trimmed.strip_suffix('\u{2026}')
            && self.exempt.iter().any(|name| name.starts_with(start))
        {
            return true;
        }
        self.descriptions.iter().any(|d| d == whole || d == trimmed)
    }
}

/// Every `name` and `label` of `value`, at any depth.
fn names_in(value: &Value, names: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            names.extend(map.iter().filter(|(k, _)| matches!(k.as_str(), "name" | "label")).filter_map(|(_, v)| v.as_str().map(str::to_owned)));
            map.values().for_each(|v| names_in(v, names));
        }
        Value::Array(items) => items.iter().for_each(|v| names_in(v, names)),
        _ => {}
    }
}

/// The words the engine's tables give, which the window shows as they are.
fn engine_names() -> BTreeSet<String> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut names: BTreeSet<String> = BTreeSet::new();
    // Themes, colour sets and schemes, the org chart's card styles, and the stencils with their masters.
    for (command, params) in [("theme.list", json!({"page": 1})), ("orgchart.styles", json!({})), ("stencil.list", json!({}))] {
        names_in(&session.execute(command, &params).unwrap_or(Value::Null), &mut names);
    }
    names.extend(SIZES.iter().flat_map(|s| [s.name.to_owned(), s.group.to_owned()]));
    names.extend(FLOWCHART_STYLES.iter().map(|s| s.name.to_owned()));
    names.extend(DESIGNS.iter().map(|d| d.name.to_owned()));
    names.extend(GALLERY.iter().map(|s| s.name.to_owned()));
    names.extend([Family::Background, Family::Border].into_iter().flat_map(decor::designs).map(|d| d.name.to_owned()));
    names.extend(org_family::families().into_iter().map(|(_, name)| name.to_owned()));
    names.extend(ItemType::ALL.iter().flat_map(|k| k.styles()).map(|s| (*s).to_owned()));
    names.extend(DASH_STYLES.iter().map(|s| s.name.to_owned()));
    names.extend(END_DESIGNS.iter().map(|s| s.name.to_owned()));
    names.extend(STANDARD_COLOURS.iter().map(|(name, _)| (*name).to_owned()));
    names.extend(VARIANT_NAMES.iter().map(|name| (*name).to_owned()));
    // The editing languages are named in English by the engine's table, alone and with their tags.
    for tag in lang::known().iter().filter_map(|t| lang::parse(t).ok()) {
        let name = lang::english_name(&tag);
        names.insert(format!("{name} ({tag})"));
        names.insert(name);
    }
    names
}

/// The descriptions of the tips table, which stay English.
fn tip_descriptions() -> Vec<String> {
    let table = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../help/tips.tsv"));
    table.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').nth(1).map(str::to_owned)).collect()
}

/// `text` without what stands between `⟦` and `⟧`, a mark cut in two lines or by an ellipsis included.
fn unmarked(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    let closes_without_opening = text.find('⟧').is_some_and(|close| text.find('⟦').is_none_or(|open| close < open));
    if closes_without_opening {
        depth = 1;
    }
    for c in text.chars() {
        match c {
            '⟦' => depth += 1,
            '⟧' => depth = depth.saturating_sub(1),
            other if depth == 0 => out.push(other),
            _ => {}
        }
    }
    out
}

/// Two letters in a row make a word.
fn has_words(text: &str) -> bool {
    text.as_bytes().windows(2).any(|w| w[0].is_ascii_alphabetic() && w[1].is_ascii_alphabetic())
}

/// A key's name or a chord (`Ctrl+Shift+V`, `(Ctrl+X)`, `F5`, `Del`), which stays as it is.
fn is_shortcut(text: &str) -> bool {
    let bare = text.trim_matches(|c| matches!(c, '(' | ')' | ' '));
    bare.split([',', '/']).all(|part| {
        let part = part.trim();
        part.is_empty()
            || part.contains('+')
            || matches!(part, "Del" | "Esc" | "Ins" | "Enter" | "Space" | "Home" | "End")
            || (part.starts_with('F') && part[1..].chars().all(|c| c.is_ascii_digit()))
    })
}

/// A page size, a length or an angle written as numbers and unit symbols (`210 x 297 mm`, `0 deg`).
fn is_measure(text: &str) -> bool {
    text.split_whitespace().all(|w| w == "x" || w == "mm" || w == "in" || w == "deg" || w.parse::<f64>().is_ok())
}

/// A drawing's window name (`Drawing1`), which the person or the program gave.
fn is_drawing_name(text: &str) -> bool {
    text.strip_prefix("Drawing").is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Every text the last frame painted and where, but the status bar's and the values of the Font boxes, which are the document's and not the window's words.
fn painted(w: &Window) -> Vec<(String, Pos2)> {
    fn open(shape: &Shape, into: &mut Vec<(String, Pos2)>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Text(t) => into.push((t.galley.text().to_owned(), t.pos)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut found);
    }
    let foot = w.ctx.content_rect().bottom() - STATUS_BAR;
    let fonts: Vec<Rect> = w.state().elements().iter().filter(|e| e.name.ends_with(".Font")).map(|e| e.rect.expand(2.0)).collect();
    found.retain(|(_, at)| at.y < foot && !fonts.iter().any(|r| r.contains(*at)));
    found
}

fn words_of(texts: Vec<(String, Pos2)>) -> Vec<String> {
    texts.into_iter().map(|(t, _)| t).collect()
}

/// The texts painted now that were not painted in `before`, and where.
fn new_texts_at(w: &Window, before: &[(String, Pos2)]) -> Vec<(String, Pos2)> {
    let mut old: BTreeMap<&str, usize> = BTreeMap::new();
    before.iter().for_each(|(t, _)| *old.entry(t.as_str()).or_default() += 1);
    painted(w)
        .into_iter()
        .filter(|(t, _)| match old.get_mut(t.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// The texts painted now that were not painted in `before`.
fn new_texts(w: &Window, before: &[(String, Pos2)]) -> Vec<String> {
    words_of(new_texts_at(w, before))
}

fn frames(w: &mut Window, n: usize) {
    for _ in 0..n {
        w.step();
    }
}

/// Where the pointer is out of the way: low in the page.
fn away(w: &mut Window) {
    let size = w.ctx.content_rect().size();
    move_to(w, pos2(size.x / 2.0, size.y - 120.0));
    frames(w, 3);
}

/// Presses Escape until no menu is open, once at least. No more: a press with nothing open clears the selection, which a contextual tab needs.
fn escape(w: &mut Window) {
    for _ in 0..4 {
        for pressed in [true, false] {
            input(w, Event::Key { key: Key::Escape, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
        }
        frames(w, 2);
        if !egui::Popup::is_any_open(&w.ctx) {
            break;
        }
    }
}

fn right_click(w: &mut Window, pos: Pos2) {
    move_to(w, pos);
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    frames(w, 3);
}

fn element(w: &Window, name: &str) -> Option<(Pos2, bool)> {
    w.state().element(name).map(|e| (e.rect.center(), e.enabled))
}

/// The controls of a group, the menus and sub-menus of each included.
fn controls_of(slot: &'static Slot) -> Vec<&'static Ctl> {
    match slot {
        Slot::Big(ctl) | Slot::Gallery(ctl) => vec![ctl],
        Slot::Stack(ctls) => ctls.iter().collect(),
        Slot::Rows(rows) => rows.iter().flat_map(|r| r.iter()).collect(),
    }
}

fn has_menu(ctl: &Ctl) -> bool {
    matches!(ctl.kind, Kind::Menu | Kind::Split | Kind::Gallery | Kind::Combo)
        && (!ctl.items.is_empty() || ctl.palette.is_some() || ctl.body != Body::None || ctl.kind == Kind::Combo)
}

/// The labels painted on the tab: the ribbon's rows of the window, judged.
fn judge_ribbon(w: &Window, audit: &mut Audit, at: &str) {
    let top = element(w, "tab.Home").map_or(0.0, |(p, _)| p.y - 12.0);
    let bottom = w.state().elements().iter().filter(|e| e.name.starts_with("ribbon.")).map(|e| e.rect.bottom()).fold(top, f32::max);
    let texts = words_of(painted(w).into_iter().filter(|(_, p)| p.y >= top && p.y <= bottom).collect());
    audit.judge(&texts, at);
}

/// Opens the menu of `ctl` on `tab`, judges it and each sub-menu of it, and closes it.
fn judge_menu(w: &mut Window, audit: &mut Audit, tab: &str, ctl: &'static Ctl) {
    let base = format!("ribbon.{tab}.{}", ctl.id);
    let opener = [format!("{base}.menu"), format!("{base}.more"), base].into_iter().find_map(|n| element(w, &n).map(|e| (n, e)));
    let Some((name, (at, true))) = opener else { return };
    away(w);
    let before = painted(w);
    click(w, at);
    frames(w, 3);
    let opened = new_texts(w, &before);
    audit.judge(&opened, &name);
    for item in ctl.items.iter().filter(|i| !i.items.is_empty() || i.body != Body::None) {
        let Some((at, true)) = element(w, &format!("menu.{}", item.id)) else { continue };
        let before = painted(w);
        move_to(w, at);
        frames(w, 6);
        let sub = new_texts(w, &before);
        audit.judge(&sub, &format!("{name} > {}", item.id));
    }
    escape(w);
}

/// Rests the pointer on each enabled control of `tab` and judges the title of the tip it opens (its first text): a group's own area is not a control.
fn judge_tips(w: &mut Window, audit: &mut Audit, tab: &str) {
    let prefix = format!("ribbon.{tab}.");
    let targets: Vec<(String, Pos2)> = w
        .state()
        .elements()
        .iter()
        .filter(|e| e.enabled && e.name.starts_with(&prefix) && !e.name.contains(".group.") && !e.name.contains(".caption."))
        .map(|e| (e.name.clone(), e.rect.center()))
        .collect();
    for (name, at) in targets {
        away(w);
        let before = painted(w);
        move_to(w, at);
        frames(w, 8);
        let title: Vec<String> = new_texts(w, &before).into_iter().take(1).collect();
        audit.judge(&title, &format!("tip of {name}"));
    }
}

/// Every control of the tab, tips and menus.
fn judge_tab(w: &mut Window, audit: &mut Audit, tab: &str) {
    if w.state_mut().execute("window.tab", &json!({"tab": tab})).is_err() {
        return;
    }
    frames(w, 4);
    judge_ribbon(w, audit, &format!("tab {tab}"));
    judge_tips(w, audit, tab);
    let Some(found) = spec::tab_by_label(tab) else { return };
    for group in found.groups {
        for slot in group.slots {
            for ctl in controls_of(slot) {
                // The Font list is fonts, and the Show Sections card is the sheet's section names, which stay English.
                if has_menu(ctl) && ctl.id != "Font" && ctl.body != Body::SheetSections {
                    judge_menu(w, audit, tab, ctl);
                }
            }
        }
    }
}

/// A window in the pseudo language on a drawing with a theme, shapes and a connector between two of them.
fn pseudo_window(size: [f32; 2]) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = stepped_window(app, size, 0.25);
    frames(&mut w, 3);
    for (command, params) in [
        ("window.displayLanguage", json!({"code": "pseudo"})),
        ("window.developer", json!({"on": true})),
        ("theme.apply", json!({"theme": "tidepool"})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 2.0})),
        ("edit.selectAll", json!({})),
    ] {
        // Without the theme or the shapes the galleries that need them stay shut, and nothing in them is judged.
        w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
        frames(&mut w, 2);
    }
    w
}

/// Fails listing every word drawn without its marks, with where it was seen.
fn judged(audit: Audit) {
    let list: Vec<String> = audit.found.iter().map(|(word, at)| format!("{word:?} ({at})")).collect();
    assert!(list.is_empty(), "words drawn outside the lookup:\n{}", list.join("\n"));
}

fn tabs_of(names: &[&str]) -> Vec<&'static str> {
    all_tabs().into_iter().map(|t| t.label).filter(|l| names.contains(l)).collect()
}

/// The pseudo language marks a text it is asked for, which is what the rest of this file rests on.
#[test]
fn the_pseudo_language_marks_the_ribbons_words() {
    let mut w = pseudo_window(WIDE);
    w.step();
    assert!(painted(&w).iter().any(|(t, _)| t.contains("⟦Home⟧")), "the tab row is marked: {:?}", painted(&w));
    let mut audit = Audit::new();
    audit.judge(&["plain words".to_owned()], "a control");
    audit.judge(&["⟦marked words⟧ (Ctrl+V)".to_owned()], "a control");
    assert_eq!(audit.found.keys().collect::<Vec<_>>(), ["plain words"], "a word outside the marks is found");
}

#[test]
fn the_home_and_insert_tabs_draw_no_word_outside_the_lookup() {
    judge_tabs(&["Home", "Insert", "Draw"]);
}

#[test]
fn the_design_data_and_process_tabs_draw_no_word_outside_the_lookup() {
    judge_tabs(&["Design", "Data", "Process"]);
}

#[test]
fn the_review_view_help_and_developer_tabs_draw_no_word_outside_the_lookup() {
    judge_tabs(&["Review", "View", "Help", "Developer"]);
}

fn judge_tabs(names: &[&str]) {
    let mut w = pseudo_window(WIDE);
    let mut audit = Audit::new();
    for tab in tabs_of(names) {
        judge_tab(&mut w, &mut audit, tab);
    }
    judged(audit);
}

/// Judges a contextual tab of `w`, which `make` has brought, and checks that the tab stayed on the row while its menus opened.
fn judge_contextual(tab: &str, make: impl FnOnce(&mut Window)) {
    let mut audit = Audit::new();
    let mut w = pseudo_window(WIDE);
    make(&mut w);
    frames(&mut w, 3);
    judge_tab(&mut w, &mut audit, tab);
    assert_eq!(w.state().window_state()["tab"], tab, "the tab is on the row");
    judged(audit);
}

#[test]
fn the_container_format_tab_draws_no_word_outside_the_lookup() {
    judge_contextual("Container Format", |w| {
        let made = w.state_mut().execute("container.add", &json!({"x": 3.0, "y": 8.0, "width": 4.0, "height": 2.0})).unwrap();
        let container = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        run_command(w, "edit.select", json!({"ids": [container]}));
    });
}

#[test]
fn the_cross_functional_flowchart_tab_draws_no_word_outside_the_lookup() {
    judge_contextual("Cross-Functional Flowchart", |w| {
        let lanes = json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2});
        w.state_mut().execute("swimlane.create", &lanes).unwrap();
    });
}

#[test]
fn the_org_chart_tab_draws_no_word_outside_the_lookup() {
    judge_contextual("Org Chart", |w| {
        w.state_mut().execute("shape.drop", &json!({"master": "orgchart.position", "page": 1, "x": 3.0, "y": 8.0})).unwrap();
    });
}

#[test]
fn the_shapesheet_design_tab_draws_no_word_outside_the_lookup() {
    judge_contextual("ShapeSheet Design", |w| {
        w.state_mut().execute("window.shapesheet", &json!({"of": "page"})).unwrap();
    });
}

#[test]
fn the_distribute_shapes_dialog_draws_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    let mut w = pseudo_window(WIDE);
    // A third shape: Distribute needs three.
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    w.state_mut().execute("edit.selectAll", &json!({})).unwrap();
    frames(&mut w, 2);
    let before = painted(&w);
    w.state_mut().execute("window.distributeShapes", &json!({})).unwrap();
    frames(&mut w, 4);
    let opened = new_texts(&w, &before);
    assert!(opened.iter().any(|t| t.contains("⟦Distribute Shapes⟧")), "the dialog is open and its title is looked up: {opened:?}");
    audit.judge(&opened, "the Distribute Shapes dialog");
    judged(audit);
}

#[test]
fn the_array_shapes_and_move_shapes_dialogs_draw_no_word_outside_the_lookup() {
    for (command, title) in [("arrange.array_shapes", "⟦Array Shapes⟧"), ("arrange.move_shapes", "⟦Move Shapes⟧")] {
        let mut audit = Audit::new();
        let mut w = pseudo_window(WIDE);
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
        w.state_mut().execute("edit.selectAll", &json!({})).unwrap();
        frames(&mut w, 2);
        let before = painted(&w);
        w.state_mut().execute(command, &json!({})).unwrap();
        frames(&mut w, 4);
        let opened = new_texts(&w, &before);
        assert!(opened.iter().any(|t| t.contains(title)), "{command}: the dialog is open and its title is looked up: {opened:?}");
        audit.judge(&opened, "the dialog");
        judged(audit);
    }
}

/// A narrow window folds groups into buttons and puts tabs behind a menu.
#[test]
fn folded_groups_and_the_tab_overflow_draw_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    let mut w = pseudo_window(NARROW);
    for tab in tabs_of(&["Home", "Design", "View"]) {
        if w.state_mut().execute("window.tab", &json!({"tab": tab})).is_err() {
            continue;
        }
        frames(&mut w, 4);
        judge_ribbon(&w, &mut audit, &format!("narrow {tab}"));
        let prefix = format!("ribbon.{tab}.fold.");
        let folds: Vec<(String, Pos2)> =
            w.state().elements().iter().filter(|e| e.name.starts_with(&prefix)).map(|e| (e.name.clone(), e.rect.center())).collect();
        for (name, at) in folds {
            away(&mut w);
            let before = painted(&w);
            click(&mut w, at);
            frames(&mut w, 3);
            let card = new_texts(&w, &before);
            audit.judge(&card, &name);
            escape(&mut w);
        }
    }
    if let Some((at, _)) = element(&w, "tab.overflow") {
        let before = painted(&w);
        click(&mut w, at);
        frames(&mut w, 3);
        let menu = new_texts(&w, &before);
        audit.judge(&menu, "the tab overflow menu");
    }
    judged(audit);
}

/// The menus of a right click: on the empty page, on a shape and on a connector.
#[test]
fn the_canvas_menus_draw_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    let mut w = pseudo_window(WIDE);
    let ids: Vec<u32> = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect();
    let &[a, b] = &ids[ids.len() - 2..] else { panic!("two shapes were dropped: {ids:?}") };
    w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
    w.state_mut().select(&[]);
    frames(&mut w, 3);
    for (what, at) in [("the empty page", (9.0, 1.0)), ("a shape", (2.0, 2.0)), ("a connector", (4.0, 2.0))] {
        let pos = w.state().screen_point_at(at).expect("the page is drawn");
        let before = painted(&w);
        right_click(&mut w, pos);
        let menu = new_texts(&w, &before);
        audit.judge(&menu, what);
        escape(&mut w);
    }
    judged(audit);
}

/// The mini toolbar over the menu of a right click on a shape: the tips of its controls and the menus they open.
#[test]
fn the_mini_toolbar_draws_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    let mut w = pseudo_window(WIDE);
    w.state_mut().select(&[]);
    frames(&mut w, 2);
    let open_strip = |w: &mut Window| {
        let pos = w.state().screen_point_at((2.0, 2.0)).expect("the page is drawn");
        right_click(w, pos);
    };
    open_strip(&mut w);
    assert!(element(&w, "mini_toolbar").is_some(), "the strip is open");
    judge_tips(&mut w, &mut audit, "mini");
    let openers =
        ["MiniStyles", "MiniAlign", "MiniAlignText", "MiniBringToFront.menu", "MiniSendToBack.menu", "ReplaceShape", "DrawingToolsMenu.menu"];
    for id in openers {
        escape(&mut w);
        open_strip(&mut w);
        let Some((at, true)) = element(&w, &format!("ribbon.mini.{id}")) else { continue };
        let before = painted(&w);
        click(&mut w, at);
        frames(&mut w, 3);
        let menu = new_texts(&w, &before);
        if id == "MiniStyles" {
            assert!(menu.iter().any(|t| t.contains("⟦Theme Styles⟧")), "the gallery of styles is open: {menu:?}");
        }
        audit.judge(&menu, &format!("the strip's {id}"));
    }
    judged(audit);
}

/// File, Options, Language: the page's words, which are all the window's own.
#[test]
fn the_language_page_draws_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    let before = painted(&w);
    w.state_mut().execute("window.options", &json!({"tab": "Language"})).unwrap();
    frames(&mut w, 4);
    let mut audit = Audit::new();
    // The languages are named in themselves.
    audit.exempt.extend(diacraft_i18n::offered().iter().map(|info| info.name.to_owned()));
    // The page is right of the dialog's list of tabs, whose names the dialogs' own extraction takes.
    let left = w.state().element("options.language.auto").expect("the first row of the page").rect.left() - 4.0;
    let page = words_of(new_texts_at(&w, &before).into_iter().filter(|(_, p)| p.x >= left).collect());
    for words in ["⟦Display language⟧", "⟦Editing languages⟧", "⟦Regional format⟧"] {
        assert!(page.iter().any(|t| t.contains(words)), "{words} is drawn: {page:?}");
    }
    audit.judge(&page, "Options, Language");
    // The list of languages a person can add.
    let before = painted(&w);
    let add = element(&w, "options.editing.add").expect("the box that adds a language").0;
    click(&mut w, add);
    frames(&mut w, 3);
    audit.judge(&new_texts(&w, &before), "the list of languages to add");
    judged(audit);
}

/// The marked texts among `texts` that hold `words`.
fn count_of(texts: &[String], words: &str) -> usize {
    texts.iter().filter(|t| t.contains(words)).count()
}

/// File, Options: the dialog's frame, which is its title, its list of pages, the heading of each page, the tip of a page that is not built, and OK and Cancel.
#[test]
fn the_frame_of_the_options_dialog_draws_no_word_outside_the_lookup() {
    let mut audit = Audit::new();
    // The Language page names the languages in themselves.
    audit.exempt.extend(diacraft_i18n::offered().iter().map(|info| info.name.to_owned()));
    let mut w = pseudo_window(WIDE);
    let before = painted(&w);
    // The Language page's words are all looked up, so every word of the dialog is judged with it open.
    w.state_mut().execute("window.options", &json!({"tab": "Language"})).unwrap();
    frames(&mut w, 4);
    let opened = new_texts(&w, &before);
    for words in ["⟦Options⟧", "⟦OK⟧", "⟦Cancel⟧"] {
        assert_eq!(count_of(&opened, words), 1, "{words} is drawn once: {opened:?}");
    }
    for name in OPTIONS_PAGES {
        assert!(count_of(&opened, &format!("⟦{name}⟧")) >= 1, "the list names {name} through the lookup: {opened:?}");
    }
    audit.judge(&opened, "Options, with the Language page open");
    // The tip of a page that is not built.
    let before = painted(&w);
    let quiet = element(&w, "options.section.Accessibility").expect("the row of a page that is not built").0;
    move_to(&mut w, quiet);
    frames(&mut w, 8);
    let tip = new_texts(&w, &before);
    assert!(tip.iter().any(|t| t.contains("not available yet")), "the tip is shown: {tip:?}");
    audit.judge(&tip, "the tip of a page that is not built");
    away(&mut w);
    // The heading of each page that has words of its own: the page's name is drawn in the list and over the page.
    let headings =
        [("General", "⟦General⟧", 2), ("Save", "⟦Save⟧", 2), ("Advanced", "⟦Advanced⟧", 2), ("Customize Ribbon", "⟦Customize the ribbon⟧", 1)];
    for (page, heading, times) in headings {
        w.state_mut().execute("window.options", &json!({"tab": page})).unwrap();
        frames(&mut w, 3);
        let drawn = words_of(painted(&w));
        assert_eq!(count_of(&drawn, heading), times, "{page}: its heading is looked up: {drawn:?}");
    }
    // A window too narrow for the list shows the pages as a row of buttons.
    let mut w = pseudo_window([470.0, 900.0]);
    let before = painted(&w);
    w.state_mut().execute("window.options", &json!({"tab": "Language"})).unwrap();
    frames(&mut w, 4);
    assert!(element(&w, "options.page.General").is_some(), "the pages are a row of buttons");
    let opened = new_texts(&w, &before);
    for name in OPTIONS_PAGES_THAT_OPEN {
        assert!(count_of(&opened, &format!("⟦{name}⟧")) >= 1, "the button of {name} is looked up: {opened:?}");
    }
    audit.judge(&opened, "Options in a narrow window");
    judged(audit);
}

/// Every caption of the ribbon's tables is a row of the list the translators work from, under the context `ribbon`; the engine's names among the captions are not.
#[test]
fn every_caption_of_the_tables_is_in_the_list() {
    let list = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/source.tsv"));
    let listed: BTreeSet<&str> = list
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('\t');
            (columns.next() == Some("ribbon")).then(|| columns.next()).flatten()
        })
        .collect();
    let engine = engine_names();
    let mut captions: Vec<&str> = Vec::new();
    let mut walk: Vec<&Ctl> = Vec::new();
    for tab in all_tabs() {
        captions.push(tab.label);
        for group in tab.groups {
            captions.push(group.label);
            walk.extend(group.launcher.iter());
            walk.extend(group.slots.iter().flat_map(controls_of));
        }
    }
    while let Some(ctl) = walk.pop() {
        captions.push(ctl.label);
        walk.extend(ctl.items.iter());
        if let Some(palette) = &ctl.palette {
            captions.extend(palette.none.map(|c| c.text));
            captions.extend([palette.more.text, palette.default.text]);
        }
    }
    let missing: BTreeSet<&str> =
        captions.into_iter().filter(|c| c.chars().any(char::is_alphabetic) && !listed.contains(c) && !engine.contains(*c)).collect();
    assert!(missing.is_empty(), "captions with no row in i18n/app/source.tsv: {missing:?}");
}
