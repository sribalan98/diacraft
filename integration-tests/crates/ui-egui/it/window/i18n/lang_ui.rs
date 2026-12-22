//! Languages in the window: the Language window and the status bar's language that
//! opens it, Options, Language's editing languages, the ribbon's controls shown by kind of language, and the preferred language of a drawing that states none.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::doc::lang;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Vec2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window, edit_window_with, key, shape_ids, type_text};
use crate::support::{Rest, TempDir, Window, click, controlled_with, elements_named, run_command, send};

const SIZE: [f32; 2] = [1280.0, 800.0];

/// The window commands the ribbon's Language menu runs.
const WINDOW_COMMANDS: [&str; 2] = ["window.language", "window.languagePreferences"];

const DIRECTION: [&str; 2] = ["ribbon.Home.TextDirectionLeftToRight", "ribbon.Home.TextDirectionRightToLeft"];
const VERTICAL: &str = "ribbon.Home.TextDirectionVertical";

/// A profile on a host of its own, holding `config`.
fn profile(config: &str) -> (Arc<MemoryHost>, Profile<WindowPrefs>) {
    let host = Arc::new(MemoryHost::default());
    host.set_config(config);
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    (host, profile)
}

/// Clicks the control noted as `name`, then lets the window rest.
fn pick(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn query(w: &mut Window, id: &str, params: Value) -> Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// The language of the characters `start..end` of the shape, as `language.at` says it.
fn language_of(w: &mut Window, id: u32, start: usize, end: usize) -> Value {
    query(w, "language.at", json!({"ids": [id], "start": start, "end": end}))["language"].clone()
}

/// The drawing's `DocLangID`.
fn drawing_language(w: &Window) -> String {
    let doc = w.state().session().document().expect("a drawing");
    lang::document_language(doc, None).to_string()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().expect("a drawing").undo_len()
}

/// The value of the status bar menu's Language item, which names what the bar names.
fn bar_language(w: &Window) -> Value {
    let items = w.state().window_state()["statusBar"].as_array().cloned().unwrap_or_default();
    items.into_iter().find(|i| i["item"] == "language").map_or(Value::Null, |i| i["value"].clone())
}

/// Finds `name` in the Language window's filter and clicks the language `tag`.
fn choose(w: &mut Window, tag: &str, name: &str) {
    type_text(w, name);
    pick(w, &format!("language.item.{tag}"));
}

/// A rectangle on a new drawing holding `text`, selected.
fn with_text(w: &mut Window, text: &str) -> u32 {
    drag_tile_to(w, "Rectangle", 4.0, 4.0);
    let id = shape_ids(w)[0];
    run_command(w, "shape.set_text", json!({"id": id, "text": text}));
    run_command(w, "edit.select", json!({"ids": [id]}));
    id
}

#[test]
fn the_window_commands_are_registered_and_need_a_drawing_where_they_act_on_one() {
    for id in WINDOW_COMMANDS {
        assert!(diacraft_ui_egui::commands::known(id), "{id}");
    }
    let (mut w, _) = crate::support::controlled();
    w.rest();
    let refused = w.state_mut().execute("window.language", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("no document open"), "{refused}");
    run_command(&mut w, "window.languagePreferences", json!({}));
    assert_eq!(w.state().options_dialog_tab(), Some("Language"));
}

/// The characters selected in the open text box take the language from the window that the status bar's language opens; the box stays open with the same
/// characters selected, and it is one undo step.
#[test]
fn a_click_on_the_status_bar_sets_the_language_of_the_characters_selected() {
    let mut w = edit_window(SIZE);
    let id = with_text(&mut w, "one two six");
    run_command(&mut w, "window.editText", json!({"id": id}));
    key(&mut w, Key::Home, Modifiers::COMMAND);
    for _ in 0..4 {
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
    }
    for _ in 0..3 {
        key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "the word two is selected");
    pick(&mut w, "status.language");
    assert_eq!(w.state().language_dialog_scope(), Some("text"));
    assert_eq!(w.state().edited_text_shape(), Some(id), "the press did not end the text box");
    assert_eq!(w.state().language_dialog_chosen(), Some("en-US"), "what the characters are in");
    w.get_by_label("Mark selected text as");
    choose(&mut w, "de-DE", "German (Germany)");
    pick(&mut w, "language.ok");
    assert_eq!(w.state().language_dialog_scope(), None);
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "the same characters stay selected");
    let read = [language_of(&mut w, id, 0, 3), language_of(&mut w, id, 4, 7), language_of(&mut w, id, 8, 11)];
    assert_eq!(read, [json!("en-US"), json!("de-DE"), json!("en-US")]);
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Set Language"));
    let steps = undo_steps(&w);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(undo_steps(&w), steps - 1);
    assert_eq!(language_of(&mut w, id, 4, 7), "en-US", "one step takes it all back");
}

/// R28 with shapes: the language is written on every run, and one undo step takes it back.
#[test]
fn shapes_selected_take_the_language_on_every_run() {
    let mut w = edit_window(SIZE);
    let id = with_text(&mut w, "one two");
    let steps = undo_steps(&w);
    run_command(&mut w, "window.language", json!({}));
    assert_eq!(w.state().language_dialog_scope(), Some("shapes"));
    w.get_by_label("Language");
    choose(&mut w, "fr-FR", "French (France)");
    pick(&mut w, "language.ok");
    assert_eq!(language_of(&mut w, id, 0, 7), "fr-FR");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(bar_language(&w), "French (France)", "the bar names the shape's language");
}

/// Do not check spelling writes each shape's cell and no language.
#[test]
fn do_not_check_spelling_is_written_on_every_shape_selected_and_changes_no_language() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 3.0, 4.0);
    drag_tile_to(&mut w, "Ellipse", 6.0, 4.0);
    let ids = shape_ids(&w);
    for id in &ids {
        run_command(&mut w, "shape.set_text", json!({"id": id, "text": "word"}));
    }
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    let steps = undo_steps(&w);
    run_command(&mut w, "window.language", json!({}));
    pick(&mut w, "language.noProofing");
    pick(&mut w, "language.ok");
    for id in &ids {
        let at = query(&mut w, "language.at", json!({"ids": [id]}));
        assert_eq!((at["no_proofing"].clone(), at["language"].clone()), (json!(true), json!("en-US")), "{id}");
    }
    assert_eq!(undo_steps(&w), steps + 1, "one step");
}

/// With nothing selected the window is the drawing's, and OK changes the drawing and no run.
#[test]
fn with_nothing_selected_the_window_sets_the_drawings_language() {
    let mut w = edit_window(SIZE);
    let id = with_text(&mut w, "word");
    run_command(&mut w, "format.text", json!({"language": "de-DE"}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let steps = undo_steps(&w);
    run_command(&mut w, "window.language", json!({}));
    assert_eq!(w.state().language_dialog_scope(), Some("drawing"));
    w.get_by_label("Language of the drawing");
    assert!(w.state().element("language.noProofing").is_none(), "the drawing has no such box");
    choose(&mut w, "nl-NL", "Dutch (Netherlands)");
    pick(&mut w, "language.ok");
    assert_eq!(drawing_language(&w), "nl-NL");
    assert_eq!(language_of(&mut w, id, 0, 4), "de-DE", "no run is rewritten");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(bar_language(&w), "Dutch (Netherlands)");
}

#[test]
fn cancel_escape_and_an_unchanged_ok_change_nothing() {
    let mut w = edit_window(SIZE);
    with_text(&mut w, "word");
    let steps = undo_steps(&w);
    let revision = w.state().session().revision();
    for way in ["language.cancel", "escape", "language.ok"] {
        run_command(&mut w, "window.language", json!({}));
        if way == "language.ok" {
            pick(&mut w, way);
        } else {
            choose(&mut w, "de-DE", "German (Germany)");
            if way == "escape" { key(&mut w, Key::Escape, Modifiers::NONE) } else { pick(&mut w, way) }
        }
        assert_eq!(w.state().language_dialog_scope(), None, "{way}");
        assert_eq!((undo_steps(&w), w.state().session().revision()), (steps, revision), "{way}");
    }
    run_command(&mut w, "window.language", json!({}));
    run_command(&mut w, "window.language", json!({"close": true}));
    assert_eq!(w.state().language_dialog_scope(), None);
}

/// Enter on the window as it opens is OK and keeps what is marked; with words in the filter it marks the first language they keep, and Enter again is OK.
#[test]
fn enter_is_ok_unless_words_narrow_the_list() {
    let mut w = edit_window(SIZE);
    let id = with_text(&mut w, "word");
    let steps = undo_steps(&w);
    run_command(&mut w, "window.language", json!({}));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().language_dialog_scope(), None, "Enter is OK");
    assert_eq!((language_of(&mut w, id, 0, 4), undo_steps(&w)), (json!("en-US"), steps), "nothing changed");
    run_command(&mut w, "window.language", json!({}));
    type_text(&mut w, "Dutch (Netherlands)");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().language_dialog_chosen(), Some("nl-NL"), "the first language the words keep");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(w.state().language_dialog_scope(), None);
    assert_eq!(language_of(&mut w, id, 0, 4), "nl-NL");
}

/// The person's editing languages first, a line, then every other language by name.
#[test]
fn the_list_starts_with_the_editing_languages() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "language.editing", json!({"languages": ["en-US", "de-DE"]}));
    run_command(&mut w, "window.language", json!({}));
    let mut rows = elements_named(&w, "language.item.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    let names: Vec<&str> = rows.iter().map(|(n, ..)| n.as_str()).collect();
    assert_eq!(&names[..2], ["language.item.en-US", "language.item.de-DE"]);
    assert!(rows[2].1.top() - rows[1].1.bottom() > 10.0, "a line parts them: {:?}", &rows[1..3]);
    assert!(rows.len() > 3, "the other languages follow: {names:?}");
}

#[test]
fn the_window_names_its_parts_and_fits_a_small_a_medium_and_a_large_window() {
    for size in [[640.0, 480.0], [1024.0, 768.0], [1920.0, 1080.0]] {
        let mut w = edit_window(size);
        with_text(&mut w, "word");
        run_command(&mut w, "window.language", json!({}));
        let screen = w.ctx.content_rect();
        for name in ["language.filter", "language.list", "language.noProofing", "language.ok", "language.cancel", "dialog.help.language"] {
            let rect = w.state().element(name).unwrap_or_else(|| panic!("{size:?}: {name} is not drawn")).rect;
            assert!(screen.contains_rect(rect), "{size:?} {name}: {rect:?} in {screen:?}");
        }
        run_command(&mut w, "window.language", json!({"close": true}));
        run_command(&mut w, "window.languagePreferences", json!({}));
        for name in ["options.ok", "options.cancel", "options.editing.remove", "options.editing.prefer", "options.editing.add"] {
            let rect = w.state().element(name).unwrap_or_else(|| panic!("{size:?}: {name} is not drawn")).rect;
            assert!(rect.left() >= screen.left() && rect.right() <= screen.right(), "{size:?} {name}: {rect:?}");
        }
    }
}

fn editing(w: &Window) -> Vec<String> {
    w.state().session().editing_languages().iter().map(|t| t.to_string()).collect()
}

fn shown(w: &Window) -> Vec<String> {
    w.state().options_dialog_editing_languages().expect("the dialog is open")
}

fn editing_window(host_config: &str) -> (Arc<MemoryHost>, Window) {
    let (host, profile) = profile(host_config);
    let w = edit_window_with(SIZE, |app| app.with_prefs(profile));
    (host, w)
}

/// What the host's settings hold of the editing languages, once saved.
fn saved(w: &mut Window, host: &Arc<MemoryHost>) -> Vec<String> {
    w.state_mut().prefs_mut().expect("the window has its settings").flush().unwrap();
    let (again, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    again.get().engine.language.editing.clone()
}

#[test]
fn options_language_adds_prefers_and_removes_editing_languages() {
    let (host, mut w) = editing_window("schema_version = 1\n[language]\nediting = [\"en-US\"]\n");
    assert_eq!(editing(&w), ["en-US"]);
    run_command(&mut w, "window.languagePreferences", json!({}));
    assert_eq!(shown(&w), ["en-US"]);
    assert!(!w.state().element("options.editing.remove").expect("Remove").enabled, "the last language stays");
    assert!(!w.state().element("options.editing.prefer").expect("Prefer").enabled, "it is preferred");
    pick(&mut w, "options.editing.add");
    type_text(&mut w, "French (France)");
    pick(&mut w, "options.editing.add.item.fr-FR");
    assert_eq!(shown(&w), ["en-US", "fr-FR"]);
    pick(&mut w, "options.editing.prefer");
    assert_eq!(shown(&w), ["fr-FR", "en-US"]);
    assert_eq!(editing(&w), ["en-US"], "nothing changes before OK");
    pick(&mut w, "options.ok");
    assert_eq!(editing(&w), ["fr-FR", "en-US"]);
    assert_eq!(saved(&mut w, &host), ["fr-FR", "en-US"]);
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(drawing_language(&w), "fr-FR", "a new drawing is in the preferred language");
    run_command(&mut w, "window.languagePreferences", json!({}));
    pick(&mut w, "options.editing.row.en-US");
    pick(&mut w, "options.editing.remove");
    pick(&mut w, "options.ok");
    assert_eq!(editing(&w), ["fr-FR"]);
    run_command(&mut w, "window.languagePreferences", json!({}));
    pick(&mut w, "options.editing.add");
    type_text(&mut w, "German (Germany)");
    pick(&mut w, "options.editing.add.item.de-DE");
    pick(&mut w, "options.cancel");
    assert_eq!(editing(&w), ["fr-FR"], "Cancel drops it");
}

/// What a program changes with `language.editing` is saved with the person's settings as the window saves them.
#[test]
fn a_command_that_changes_the_editing_languages_is_saved_with_the_settings() {
    let (host, mut w) = editing_window("schema_version = 1\n[language]\nediting = [\"en-US\"]\n");
    run_command(&mut w, "language.editing", json!({"languages": ["sv-SE", "en-US"]}));
    assert_eq!(saved(&mut w, &host), ["sv-SE", "en-US"]);
}

/// A drawing opened from a file replaces the session: the person's editing languages go with it, and a new drawing after it is in them.
#[test]
fn a_file_opened_in_the_window_keeps_the_editing_languages() {
    let (_, profile) = profile("schema_version = 1\n[language]\nediting = [\"fr-FR\"]\n");
    let (mut w, tx) = controlled_with(|app| app.with_prefs(profile));
    w.rest();
    run_command(&mut w, "file.new", json!({}));
    let dir = TempDir::new("lang-open");
    let path = dir.file("a.vsdx");
    run_command(&mut w, "file.save_as", json!({"path": path.to_str().unwrap()}));
    let answer = send(&tx, "engine.execute", json!({"command": "file.open", "params": {"path": path.to_str().unwrap()}}));
    let mut opened = false;
    for _ in 0..4_000 {
        w.step();
        if let Ok(reply) = answer.try_recv() {
            reply.expect("the file opened");
            opened = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(opened, "the file was not opened");
    w.rest();
    assert_eq!(editing(&w), ["fr-FR"], "the person's languages");
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(drawing_language(&w), "fr-FR");
}

/// Which of the direction buttons and Vertical Text the ribbon shows.
fn kind_buttons(w: &Window) -> (bool, bool) {
    let shown: Vec<bool> = DIRECTION.iter().map(|n| w.state().element(n).is_some()).collect();
    assert_eq!(shown[0], shown[1], "the two direction buttons go together");
    (shown[0], w.state().element(VERTICAL).is_some())
}

/// The buttons a right-to-left or an East Asian language needs show with such a language, or with a drawing that holds such text.
#[test]
fn the_direction_and_vertical_buttons_follow_the_kinds_of_language_in_play() {
    let mut w = edit_window([1600.0, 800.0]);
    assert_eq!(kind_buttons(&w), (false, false), "an English profile and an English drawing");
    for (languages, expected) in [
        (["en-US", "ar-SA"], (true, false)),
        (["en-US", "ja-JP"], (false, true)),
        (["he-IL", "zh-CN"], (true, true)),
        (["en-US", "th-TH"], (false, false)),
    ] {
        run_command(&mut w, "language.editing", json!({"languages": languages}));
        assert_eq!(kind_buttons(&w), expected, "{languages:?}");
    }
    run_command(&mut w, "language.editing", json!({"languages": ["en-US"]}));
    let id = with_text(&mut w, "word");
    assert_eq!(kind_buttons(&w), (false, false));
    run_command(&mut w, "text.format", json!({"ids": [id], "direction": "rtl"}));
    assert_eq!(kind_buttons(&w), (true, false), "the drawing holds a right-to-left paragraph");
    run_command(&mut w, "text.format", json!({"ids": [id], "vertical": true}));
    assert_eq!(kind_buttons(&w), (true, true), "and vertical text");
}

/// The preferred language reads a drawing that states none: the status bar and the window's picture follow it.
#[test]
fn the_status_bar_names_the_preferred_language_of_a_drawing_that_states_none() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("test: no language", |doc| {
            std::sync::Arc::make_mut(&mut doc.sheet).remove_cell(&diacraft_engine::doc::CellAddr::direct("DocLangID"));
            std::sync::Arc::make_mut(&mut doc.props).language = None;
            Ok(())
        })
        .unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = crate::support::fast_window(app, SIZE);
    w.rest();
    assert_eq!(bar_language(&w), "English (United States)");
    run_command(&mut w, "language.editing", json!({"languages": ["ja-JP"]}));
    assert_eq!(bar_language(&w), "Japanese (Japan)");
}

/// Once `language.list` says each language's proofing state and `language.add_dictionary` exists, a language with no dictionary offers one.
#[test]
fn a_language_without_a_dictionary_says_so_and_offers_to_add_one() {
    let (_, mut w) = editing_window("schema_version = 1\n[language]\nediting = [\"cy-GB\"]\n");
    run_command(&mut w, "window.languagePreferences", json!({}));
    assert!(w.state().element("options.editing.dictionary").is_some(), "Add a dictionary from a file");
    w.get_by_label_contains("Proofing not installed");
}

/// The button opens the chooser and adds what it gives: a Hunspell pair from its `.dic`, into the person's folder.
#[test]
fn add_a_dictionary_from_a_file_adds_the_pair_the_chooser_gives() {
    let from = TempDir::new("pair");
    std::fs::write(from.file("cy_GB.aff"), "SET UTF-8\n").unwrap();
    std::fs::write(from.file("cy_GB.dic"), "1\ncath\n").unwrap();
    let chosen = from.file("cy_GB.dic");
    let person = TempDir::new("person");
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.set_proofing(diacraft_engine::proof::ProofingSetup { person_dictionaries: Some(person.path().to_path_buf()), ..Default::default() });
    let app = DiacraftApp::new(session, None).with_dictionary_picker(Arc::new(move || Some(chosen.clone()))).with_inline_pictures(bundled_drawer());
    let mut w = crate::support::fast_window(app, SIZE);
    w.rest();
    run_command(&mut w, "language.editing", json!({"languages": ["cy-GB"]}));
    run_command(&mut w, "window.languagePreferences", json!({}));
    pick(&mut w, "options.editing.dictionary");
    w.rest();
    assert!(person.file("cy_GB.dic").is_file() && person.file("cy_GB.aff").is_file(), "the pair is copied into the person's folder");
    w.rest();
    assert!(w.state().element("options.editing.dictionary").is_none(), "the language has one now");
}

/// Pictures of the Language window, Options, Language, the ribbon's Home tab and the status bar, light and dark, at three widths, written to the folder
/// `LANG_DUMP` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the language windows to LANG_DUMP, for a person to look at"]
fn a_look_at_the_language_windows() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LANG_DUMP").expect("LANG_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        for width in [640.0_f32, 1024.0, 1920.0] {
            for view in ["language", "drawing", "options", "ribbon", "home-rtl"] {
                let textures = Textures::default();
                let (_, profile) = profile("schema_version = 1\n[language]\nediting = [\"en-US\", \"ar-SA\", \"ja-JP\"]\n");
                let session = diacraft_testkit::fixtures::landscape_session();
                let mut app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
                if view != "ribbon" {
                    app = app.with_prefs(profile);
                }
                let height = if width < 700.0 { 480.0 } else { 768.0 };
                let mut w: Window = egui_kittest::Harness::builder()
                    .with_size(Vec2::new(width, height))
                    .with_pixels_per_point(1.0)
                    .with_step_dt(1.0 / 60.0)
                    .renderer(textures.clone())
                    .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
                w.rest();
                run_command(&mut w, "window.theme", json!({"theme": theme}));
                if view == "language" || view == "drawing" {
                    if view == "language" {
                        with_text(&mut w, "one two six");
                    }
                    run_command(&mut w, "window.language", json!({}));
                } else if view == "options" {
                    run_command(&mut w, "window.languagePreferences", json!({}));
                } else {
                    with_text(&mut w, "one two six");
                }
                w.rest();
                save_png(&dir.join(format!("{view}-{theme}-{width}.png")), paint(&w, &textures));
            }
        }
    }
}
