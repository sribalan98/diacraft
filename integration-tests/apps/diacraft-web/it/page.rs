//! The messages the page shows when the app cannot start, and the window the shell makes.

use diacraft_browser::page::{CANVAS_ID, GuardStep, LeaveGuard, language_of_query, missing_canvas, new_app, start_failed, with_languages};

#[test]
fn a_page_without_a_canvas_is_told_which_id_is_missing() {
    let lines = missing_canvas();
    assert!(lines.first().is_some_and(|l| l.contains(CANVAS_ID)), "{lines:?}");
    assert!(lines.len() > 1, "a message says what to do as well as what happened: {lines:?}");
}

#[test]
fn a_start_failure_shows_the_browsers_reason_and_what_the_browser_needs() {
    let lines = start_failed("no suitable graphics adapter");
    assert!(lines.first().is_some_and(|l| l.contains("no suitable graphics adapter")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("WebGPU or WebGL2")), "{lines:?}");
}

/// The reason is the browser's text: it is escaped (no control character reaches the page or a screen reader) and
/// cut short.
#[test]
fn a_start_failure_escapes_and_bounds_the_reason() {
    for line in start_failed("adapter\u{1b}[31m lost\u{0}\r\nnext\u{202e}line") {
        assert!(!line.chars().any(|c| c.is_control() || c == '\u{202e}'), "{line:?}");
    }
    let long = "x".repeat(100_000);
    let lines = start_failed(&long);
    let first = lines.first().unwrap();
    assert!(first.chars().count() < 400, "{} characters", first.chars().count());
    assert!(first.ends_with('…'), "{first:?}");
    // An empty reason is still a message.
    assert!(start_failed("").first().is_some_and(|l| l.starts_with("DiaCraft could not start")));
}

/// V17 (and -12): the page's window starts on a new, untitled, empty, unsaved drawing with no File view over it, and it holds nothing of its own: one
/// `file.new` with no parameters, the command of Ctrl+N.
#[test]
fn the_shell_starts_the_window_on_a_new_blank_drawing() {
    let app = new_app();
    assert_eq!(app.status_text(), "Drawing1 · 1 page");
    assert!(app.window_state()["backstage"].is_null(), "no File view over the start");
    assert!(!app.is_dirty() && app.session().path().is_none());
    assert_eq!(app.session().journal().to_vec(), [("file.new".to_owned(), serde_json::json!({}))]);
}

/// The web page starts with the splash popup, and says the same git release and year as the build it is made from: this crate's build script gave them, and the
/// engine answers them in `app.version`.
#[test]
fn the_shell_starts_the_window_with_the_splash_and_the_builds_git_release_and_year() {
    let mut app = new_app();
    assert_eq!(app.splash_kind(), Some(diacraft_ui_egui::splash::SplashKind::Start));
    assert_eq!(app.build_info().git, env!("DIACRAFT_BUILD_GIT"));
    assert_eq!(app.build_info().year, env!("DIACRAFT_BUILD_YEAR"));
    let answer = app.execute("app.version", &Default::default()).unwrap();
    assert_eq!((answer["git"].as_str(), answer["year"].as_str()), (Some(env!("DIACRAFT_BUILD_GIT")), Some(env!("DIACRAFT_BUILD_YEAR"))));
}

// ------------------------------------------------------------------------------------------------------------------------------ asking before the page is left

/// The handler for `beforeunload` is on the page exactly while the drawing has unsaved changes: put on by the first change, taken off by the save or the new drawing, and an idle page never has it.
#[test]
fn the_handler_is_on_the_page_only_while_the_drawing_has_unsaved_changes() {
    let mut guard = LeaveGuard::default();
    assert!(!guard.attached(), "a page starts with nothing to lose");
    assert_eq!(guard.want(false), GuardStep::Keep, "told there is nothing to lose: nothing to take off");
    assert_eq!(guard.want(true), GuardStep::Attach);
    assert!(guard.attached());
    assert_eq!(guard.want(true), GuardStep::Keep, "told again: not put on twice");
    assert_eq!(guard.want(false), GuardStep::Detach, "saved");
    assert!(!guard.attached());
    assert_eq!(guard.want(false), GuardStep::Keep);
}

/// The window's own close takes the handler off before it asks the browser to close, and it stays off until the page knows the browser kept the window: no second question after DiaCraft's.
#[test]
fn the_handler_goes_before_the_window_closes_and_stays_away_until_the_browser_keeps_the_window() {
    let mut guard = LeaveGuard::default();
    assert_eq!(guard.want(true), GuardStep::Attach);
    // Ctrl+W: the window says Don't Save or Save, and its close tells the host first (the drawing, unsaved, is still `wanted`).
    assert_eq!(guard.want(false), GuardStep::Detach, "the window clears it before the close");
    assert_eq!(guard.closing(), GuardStep::Keep);
    // The frame that follows tells the host again that the drawing has changes (Don't Save left it so): the handler must not come back while the close is under way.
    assert_eq!(guard.want(true), GuardStep::Keep, "closing: held off");
    assert!(!guard.attached());
    // The browser kept the window (a tab a script did not open): the drawing is still unsaved, so the handler is on again.
    assert_eq!(guard.kept(), GuardStep::Attach);
    assert!(guard.attached());
}

/// A close that finds nothing to lose, or one the browser keeps with a saved drawing, never puts the handler on; and a close takes the handler off even when the window did not say so first.
#[test]
fn a_close_with_nothing_to_lose_never_puts_the_handler_on() {
    let mut guard = LeaveGuard::default();
    assert_eq!(guard.closing(), GuardStep::Keep);
    assert_eq!(guard.kept(), GuardStep::Keep, "kept, and the drawing has no changes");
    assert!(!guard.attached());
    let mut guard = LeaveGuard::default();
    assert_eq!(guard.want(true), GuardStep::Attach);
    assert_eq!(guard.closing(), GuardStep::Detach);
    assert_eq!(guard.kept(), GuardStep::Attach);
}

/// The one place the page listens for the event names it: the event that fires is `beforeunload`. The web runner's own handler is registered as `onbeforeunload`, which no browser fires (that is
/// why a closed tab lost the drawing with no word); a handler of ours under that name would fail the same way.
#[test]
fn the_handler_listens_for_the_event_that_fires() {
    let page = crate::module("src/page/web");
    assert!(page.contains("const LEAVE_EVENT: &str = \"beforeunload\";"), "the event's name is `beforeunload`");
    assert!(!page.contains("\"onbeforeunload\""), "no event has this name");
    // The browser asks when the event is cancelled (the standard way) and when `returnValue` is set (what the browsers before it need).
    assert!(page.contains("prevent_default()") && page.contains("set_return_value("));
}

/// The page's address may ask for a language (`?lang=de`, which translated pages link with): `auto` or an offered code, in any case, and nothing else.
#[test]
fn the_address_asks_for_a_language_with_lang_and_only_an_offered_one() {
    for (query, code) in [("?lang=de", "de"), ("lang=de", "de"), ("?x=1&lang=SV", "sv"), ("?lang=auto", "auto"), ("?lang=en&lang=de", "en")] {
        assert_eq!(language_of_query(query).as_deref(), Some(code), "{query}");
    }
    for query in ["", "?", "?lang=", "?lang=xx", "?lang=de-DE", "?xlang=de", "?language=de", "?lang=de%00", "?lang=%64%65"] {
        assert_eq!(language_of_query(query), None, "{query:?}");
    }
    let long = format!("?{}&lang=de", "a".repeat(10_000));
    assert_eq!(language_of_query(&long), None, "only the start of a long address is read");
}

/// With nothing chosen the window follows the browser's preferred languages, and the address's `lang` wins for the visit.
#[test]
fn the_window_follows_the_browsers_languages_and_the_addresss_lang() {
    let german = with_languages(new_app(), vec!["de-DE".to_owned(), "en".to_owned()], "");
    assert_eq!(german.display_language_code(), "de");
    let french = with_languages(new_app(), vec!["de-DE".to_owned()], "?lang=fr");
    assert_eq!(french.display_language_code(), "fr");
    let none = with_languages(new_app(), vec!["xx".to_owned()], "?lang=xx");
    assert_eq!(none.display_language_code(), "en");
}
