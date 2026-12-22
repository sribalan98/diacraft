//! The window's language: the language it starts in, `window.displayLanguage` and `window.regionalFormat`, the ribbon's words and File, Options, Language.
//!
//! A window here is told no system language unless a test says one, so it is English on any machine.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::ribbon::spec::{Ctl, all_tabs};
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, OutputCommand, Shape, TouchPhase, Vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::support::{Rest, Window, click, press, run_command, window};

const WIDE: [f32; 2] = [1280.0, 720.0];

/// Where the line under the list leads.
const GUIDE: &str = "https://github.com/intergrado/diacraft/blob/main/docs/translating.md";

fn app() -> DiacraftApp {
    DiacraftApp::new(Session::new(), None)
}

fn system(tags: &[&str]) -> Vec<String> {
    tags.iter().map(|t| (*t).to_owned()).collect()
}

fn started(app: DiacraftApp, size: impl Into<Vec2>) -> Window {
    let mut w = window(app, size);
    w.rest();
    w
}

/// A profile on a host of its own, and the window that opens it.
fn profile(config: &str) -> (Arc<MemoryHost>, DiacraftApp) {
    let host = Arc::new(MemoryHost::default());
    host.set_config(config);
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    (host, app().with_prefs(profile))
}

fn state(w: &Window, key: &str) -> serde_json::Value {
    w.state().window_state()[key].clone()
}

/// Every text the last frame painted.
fn painted(w: &Window) -> Vec<String> {
    fn open(shape: &Shape, into: &mut Vec<String>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Text(t) => into.push(t.galley.text().to_owned()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut found);
    }
    found
}

fn open_language_page(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Language"}));
}

#[test]
fn a_window_told_no_system_language_is_english() {
    let w = started(app(), WIDE);
    w.get_by_label("Home");
    w.get_by_label("Insert");
    assert_eq!(state(&w, "displayLanguage"), "auto");
    assert_eq!(state(&w, "displayLanguageNow"), "en");
}

/// Before a choice the window follows the system's preferred languages, and English when none of them is offered.
#[test]
fn with_nothing_chosen_the_window_follows_the_systems_preferred_languages() {
    let german = started(app().with_system_languages(system(&["de-AT", "en"])), WIDE);
    german.get_by_label("Datei");
    german.get_by_label("Zeichnen");
    assert_eq!(state(&german, "displayLanguageNow"), "de");
    assert_eq!(state(&german, "displayLanguage"), "auto");
    let unknown = started(app().with_system_languages(system(&["ja-JP"])), WIDE);
    unknown.get_by_label("Home");
    assert_eq!(state(&unknown, "displayLanguageNow"), "en");
}

/// The command takes `auto` and an offered code in any case, shows it from the next frame, and refuses anything else in words, with no dialog.
#[test]
fn the_command_takes_auto_and_an_offered_code_and_refuses_the_rest_in_words() {
    let mut w = started(app(), WIDE);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    w.get_by_label("Datei");
    assert_eq!(state(&w, "displayLanguage"), "de");
    run_command(&mut w, "window.displayLanguage", json!({"code": "SV"}));
    w.get_by_label("Arkiv");
    assert_eq!(state(&w, "displayLanguage"), "sv");
    run_command(&mut w, "window.displayLanguage", json!({"code": "en"}));
    w.get_by_label("Home");
    run_command(&mut w, "window.displayLanguage", json!({"code": "auto"}));
    assert_eq!(state(&w, "displayLanguage"), "auto");
    for code in [json!("xx"), json!("de-DE"), json!(""), json!("de; drop"), json!(5), json!(null)] {
        let refused = w.state_mut().execute("window.displayLanguage", &json!({"code": code})).unwrap_err().to_string();
        assert!(refused.contains("code"), "{code}: {refused}");
        assert_eq!(state(&w, "displayLanguage"), "auto", "a refused code changes nothing");
    }
    let refused = w.state_mut().execute("window.displayLanguage", &json!({"code": "xx"})).unwrap_err().to_string();
    assert!(refused.contains("auto") && refused.contains("de") && refused.contains("xx"), "{refused}");
    assert_eq!(w.state().options_dialog_tab(), None);
}

/// A switch redraws at once, with no restart, and a translated tab keeps its identity: the names programs and tests read stay the English ones, and a click on the
/// translated words opens the tab.
#[test]
fn a_switch_redraws_at_once_and_a_translated_tab_keeps_its_identity() {
    let mut w = started(app(), WIDE);
    let before = w.state().element("tab.Insert").expect("the tab").rect;
    w.state_mut().execute("window.displayLanguage", &json!({"code": "de"})).unwrap();
    w.step();
    // Draw is clicked, not Insert: German has one word for Insert and for Paste, so two controls of the window share that name.
    w.get_by_label("Zeichnen").click();
    w.step();
    assert_eq!(state(&w, "tab"), "Draw");
    assert!(w.state().element("tab.File").is_some() && w.state().element("tab.Draw").is_some());
    assert_ne!(w.state().element("tab.Insert").expect("the tab").rect, before, "the row is measured again with the German words");
    run_command(&mut w, "window.displayLanguage", json!({"code": "en"}));
    w.get_by_label("Insert");
}

/// The choice is the person's setting: the next window opens in it.
#[test]
fn the_choice_is_kept_and_the_next_window_opens_in_it() {
    let (host, app_one) = profile("schema_version = 1\n");
    let mut w = started(app_one, WIDE);
    run_command(&mut w, "window.displayLanguage", json!({"code": "sv"}));
    w.state_mut().prefs_mut().expect("the window has its settings").flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.contains("language = \"sv\""), "{text}");
    let (again, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    let next = started(app().with_prefs(again), WIDE);
    next.get_by_label("Arkiv");
    next.get_by_label("Infoga");
    assert_eq!(state(&next, "displayLanguage"), "sv");
}

/// A flag, a variable or the page's address starts the run in a language: it is not saved, and a choice made in the window replaces it.
#[test]
fn a_run_started_in_a_language_saves_nothing_until_a_choice_replaces_it() {
    let (host, app_one) = profile("schema_version = 1\n[interface]\nlanguage = \"sv\"\n");
    let mut w = started(app_one.with_language_override("fr"), WIDE);
    w.get_by_label("Fichier");
    assert_eq!(state(&w, "displayLanguage"), "fr");
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    assert!(!host.config_text().unwrap().contains("\"fr\""), "the run's language is not saved");
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    w.get_by_label("Datei");
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    assert!(host.config_text().unwrap().contains("language = \"de\""));
}

/// Every label the ribbon draws is looked up by its English text in the context `ribbon`: a catalog row is all a translation takes. A label with no row is English, and the
/// names programs read stay the English ones.
#[test]
fn a_catalog_row_translates_a_ribbon_label_wherever_the_ribbon_draws_it() {
    let paste = paste_button();
    let row = paste.items.get(1).expect("Paste has a menu with Paste Special");
    let mut rows = String::new();
    for label in ["Home", "Clipboard", "Paste", row.label] {
        rows.push_str(&format!("ribbon\t{label}\tÜ {label}\n"));
    }
    install(Catalogs::from_owned("de", &rows));
    // A shape, selected: Paste's arrow opens its menu only when one of its rows can be used (Duplicate).
    let mut w = started(DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None), WIDE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    run_command(&mut w, "edit.selectAll", json!({}));
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    w.get_by_label("Ü Home");
    w.get_by_label("Ü Paste");
    assert!(painted(&w).iter().any(|text| text == "Ü Clipboard"), "the group's name is painted translated");
    assert!(w.state().element("ribbon.Home.group.Clipboard").is_some(), "the group keeps its name for programs");
    assert!(painted(&w).iter().any(|text| text == "Copy"), "a label with no row is painted in English");
    let menu = w.state().element(&format!("ribbon.Home.{}.menu", paste.id)).expect("the arrow of Paste").rect;
    click(&mut w, menu.center());
    w.rest();
    w.get_by_label(&format!("Ü {}", row.label));
}

/// One English word that means two things has a row for each place: the Line of the drawing tools is not the Line beside Fill, and the Insert tab is not an Insert
/// button. A place with no row of its own takes the ribbon's row.
#[test]
fn a_word_with_two_meanings_takes_the_row_of_its_place() {
    let rows = "ribbon\tLine\tÜ outline\nribbon.tool\tLine\tÜ tool\nribbon\tInsert\tÜ button\nribbon.tab\tInsert\tÜ tab\nribbon\tDesign\tÜ design\n";
    install(Catalogs::from_owned("de", rows));
    let mut w = started(DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None), [1800.0, 720.0]);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    w.get_by_label("Ü tab");
    w.get_by_label("Ü design");
    assert!(painted(&w).iter().any(|text| text == "Ü outline"), "the menu beside Fill keeps the ribbon's row: {:?}", painted(&w));
    assert!(!painted(&w).iter().any(|text| text == "Ü tool" || text == "Ü button"), "no tab and no control on view is the tool or a button");
    let arrow = w.state().element("ribbon.Home.DrawingToolsMenu.menu").expect("the arrow of Drawing Tools").rect;
    click(&mut w, arrow.center());
    w.rest();
    w.get_by_label("Ü tool");
}

/// The Paste button of Home's Clipboard group.
fn paste_button() -> Ctl {
    let home = all_tabs().into_iter().find(|tab| tab.label == "Home").expect("Home");
    let mut found = None;
    for group in home.groups {
        group.walk(&mut |ctl| {
            if ctl.label == "Paste" && found.is_none() {
                found = Some(*ctl);
            }
        });
    }
    found.expect("Paste is on Home")
}

/// Options, Language lists the system's language, with the name of the one it picks here, and then every offered language by its own name.
#[test]
fn the_language_page_lists_the_system_and_every_language_by_its_own_name() {
    let mut w = started(app().with_system_languages(system(&["de-DE"])), WIDE);
    open_language_page(&mut w);
    w.get_by_label("Sprache des Systems verwenden (derzeit: Deutsch)");
    for name in ["English", "Dansk", "Deutsch", "Español", "Français", "Italiano", "Português (Brasil)", "Svenska"] {
        w.get_by_label(name);
    }
    for code in ["auto", "en", "da", "de", "es", "fr", "it", "pt-br", "sv"] {
        assert!(w.state().element(&format!("options.language.{code}")).is_some(), "{code}");
    }
    assert!(w.state().element("options.section.Language").is_some_and(|e| e.enabled), "Language is no quiet section");
    let mut none = started(app(), WIDE);
    open_language_page(&mut none);
    none.get_by_label("Use the system's language (now: English)");
}

/// The lines under the list are the chosen language's: the AI line with its link, and the sentence that says which parts of the window are translated so far. English has
/// neither.
#[test]
fn a_translated_language_says_an_ai_translated_it_and_links_to_the_guide() {
    let mut w = started(app(), WIDE);
    open_language_page(&mut w);
    assert!(w.state().element("options.language.ai").is_none() && w.state().element("options.language.partial").is_none(), "English has no line");
    press(&mut w, "options.language.de");
    w.get_by_label("Mit KI übersetzt; Korrekturen willkommen");
    assert!(painted(&w).iter().any(|text| text == "Bisher sind die Befehlsleiste, die Minileiste, das Kontextmenü der Zeichnung, diese Seite und einige Dialoge übersetzt. Der Rest ist auf Englisch."));
    let link = w.state().element("options.language.ai").expect("the line").rect;
    click(&mut w, link.center());
    // The command is in the output of the frame that took the release, which is the last one now.
    let opened: Vec<&str> = w
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            OutputCommand::OpenUrl(o) => Some(o.url.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(opened, [GUIDE]);
    assert_eq!(w.state().options_dialog_tab(), Some("Language"), "the dialog stays");
    press(&mut w, "options.language.en");
    assert!(w.state().element("options.language.ai").is_none());
}

/// A system in Brazilian Portuguese starts the window in it, and so does a system in any other Portuguese while European Portuguese is not offered. The ribbon is in
/// Portuguese, and the lines under the list of languages are Portuguese too.
#[test]
fn a_portuguese_system_starts_the_window_in_brazilian_portuguese() {
    for tags in [&["pt_BR.UTF-8"][..], &["pt-PT", "en"], &["pt"]] {
        let w = started(app().with_system_languages(system(tags)), WIDE);
        for label in ["Arquivo", "Início", "Inserir", "Exibir", "Ajuda", "Colar"] {
            w.get_by_label(label);
        }
        assert_eq!(state(&w, "displayLanguageNow"), "pt-br", "{tags:?}");
        assert_eq!(state(&w, "displayLanguage"), "auto");
        let words = painted(&w);
        for group in ["Área de transferência", "Fonte", "Parágrafo", "Ferramentas"] {
            assert!(words.iter().any(|text| text == group), "{tags:?}: the group {group} is painted");
        }
        assert!(w.state().element("ribbon.Home.group.Clipboard").is_some(), "the group keeps its name for programs");
    }
    let mut w = started(app().with_system_languages(system(&["pt-BR"])), WIDE);
    open_language_page(&mut w);
    w.get_by_label("Usar o idioma do sistema (agora: Português (Brasil))");
    w.get_by_label("Traduzido com IA; correções são bem-vindas");
    let words = painted(&w);
    for line in [
        "Idioma de exibição",
        "Por enquanto, estão traduzidos a barra de comandos, a minibarra de ferramentas, o menu de contexto do desenho, esta página e algumas caixas de diálogo. O restante está em inglês.",
    ] {
        assert!(words.iter().any(|text| text == line), "{line}");
    }
    assert!(w.state().element("options.language.ai").is_some() && w.state().element("options.language.partial").is_some());
}

/// Nothing changes until OK; OK applies the row at once, Cancel drops it.
#[test]
fn ok_applies_the_chosen_row_at_once_and_cancel_drops_it() {
    let mut w = started(app(), WIDE);
    open_language_page(&mut w);
    press(&mut w, "options.language.de");
    w.get_by_label("Home");
    press(&mut w, "options.cancel");
    assert_eq!(state(&w, "displayLanguage"), "auto");
    w.get_by_label("Home");
    open_language_page(&mut w);
    press(&mut w, "options.language.de");
    press(&mut w, "options.ok");
    w.rest();
    assert_eq!(state(&w, "displayLanguage"), "de");
    w.get_by_label("Datei");
}

/// OK with nothing changed keeps a setting that is a tag, and the page marks the language it shows.
#[test]
fn a_setting_that_is_a_tag_marks_the_row_of_its_language_and_stays() {
    let (host, app_one) = profile("schema_version = 1\n[interface]\nlanguage = \"de-AT\"\n");
    let mut w = started(app_one, WIDE);
    w.get_by_label("Datei");
    open_language_page(&mut w);
    press(&mut w, "options.ok");
    w.rest();
    assert_eq!(state(&w, "displayLanguage"), "de-AT");
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    assert!(host.config_text().unwrap().contains("language = \"de-AT\""));
}

/// Turns the wheel over the page of the dialog down to its foot, where the regional format stands.
fn scroll_to_the_foot(w: &mut Window) {
    let over = w.state().element("options.language.auto").expect("the page is drawn").rect.center();
    let events = &mut w.input_mut().events;
    events.push(Event::PointerMoved(over));
    events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: Vec2::new(0.0, -2000.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    // The wheel is smoothed over a few frames.
    for _ in 0..30 {
        w.step();
    }
}

/// The dates of print headers and footers follow the system's regional settings, or the display language's when the person says so.
#[test]
fn the_regional_format_says_which_formats_print_dates_take() {
    let (host, app_one) = profile("schema_version = 1\n");
    let mut w = started(app_one, WIDE);
    assert_eq!(state(&w, "regionalFormat"), "system");
    assert_eq!(w.state().print_origin().region, None);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    run_command(&mut w, "window.regionalFormat", json!({"format": "language"}));
    assert_eq!(state(&w, "regionalFormat"), "language");
    assert_eq!(w.state().print_origin().region.as_deref(), Some("de"));
    let refused = w.state_mut().execute("window.regionalFormat", &json!({"format": "de"})).unwrap_err().to_string();
    assert!(refused.contains("system") && refused.contains("language"), "{refused}");
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    assert!(host.config_text().unwrap().contains("region = \"language\""));
    open_language_page(&mut w);
    scroll_to_the_foot(&mut w);
    press(&mut w, "options.regional.system");
    press(&mut w, "options.ok");
    w.rest();
    assert_eq!(state(&w, "regionalFormat"), "system");
    assert_eq!(w.state().print_origin().region, None);
}

/// A narrow window still reaches the page from the row of buttons over it, and no row runs past the window's edge.
#[test]
fn a_narrow_window_reaches_the_language_page() {
    let mut w = started(app().with_system_languages(system(&["de-DE"])), [420.0, 640.0]);
    run_command(&mut w, "window.options", json!({"tab": "General"}));
    press(&mut w, "options.page.Language");
    let screen = w.ctx.content_rect();
    for name in ["options.language.auto", "options.language.sv", "options.regional.system"] {
        let rect = w.state().element(name).unwrap_or_else(|| panic!("{name}")).rect;
        assert!(rect.left() >= screen.left() && rect.right() <= screen.right(), "{name}: {rect:?}");
    }
}

/// The control channel's help names the two commands, and both are commands of the registry.
#[test]
fn both_window_commands_are_in_the_registry() {
    for id in ["window.displayLanguage", "window.regionalFormat"] {
        assert!(diacraft_ui_egui::commands::known(id), "{id}");
    }
}

/// Pictures of the tab row, the ribbon's Home tab and Options, Language in German and in Danish, light and dark, wide and narrow, written to the folder `LANGUAGE_DUMP`
/// names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the translated window to LANGUAGE_DUMP, for a person to look at"]
fn a_look_at_the_language_page_and_the_ribbon() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("LANGUAGE_DUMP").expect("LANGUAGE_DUMP names the folder to write to"));
    for (language, theme, width) in [
        ("de", "light", 1280.0),
        ("de", "dark", 1280.0),
        ("da", "light", 1280.0),
        ("da", "dark", 1280.0),
        ("de", "light", 480.0),
        ("da", "dark", 480.0),
    ] {
        for page in ["ribbon", "options"] {
            let textures = Textures::default();
            let session = diacraft_testkit::fixtures::landscape_session();
            let app = DiacraftApp::new(session, None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
                .with_system_languages(vec![language.to_owned()]);
            let height = if page == "options" { 640.0 } else { 400.0 };
            let mut w: Window = egui_kittest::Harness::builder()
                .with_size([width, height])
                .with_pixels_per_point(1.0)
                .with_step_dt(1.0 / 60.0)
                .renderer(textures.clone())
                .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            if page == "options" {
                open_language_page(&mut w);
            }
            w.rest();
            save_png(&dir.join(format!("{language}-{theme}-{width}-{page}.png")), paint(&w, &textures));
        }
    }
}
