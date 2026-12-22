use super::*;

#[test]
fn a_step_never_wraps_nor_leaves_the_pages() {
    assert_eq!(stepped(0, 3, Step::Next), 1);
    assert_eq!(stepped(2, 3, Step::Next), 2, "at the last page, next does nothing");
    assert_eq!(stepped(0, 3, Step::Previous), 0, "at the first, previous does nothing");
    assert_eq!(stepped(1, 3, Step::Previous), 0);
    assert_eq!(stepped(0, 0, Step::Next), 0, "no pages: the first place, which the caller finds empty");
    assert_eq!(stepped(usize::MAX, 3, Step::Next), 2);
    assert_eq!(stepped(7, 3, Step::Previous), 2, "a place past the end comes back inside");
}

#[test]
fn the_keys_are_matched_exactly_and_only_the_observed_ones_do_anything() {
    let find = |m: Modifiers, k: Key| KEYS.iter().find(|(km, kk, _)| *kk == k && m.matches_exact(*km)).map(|(.., d)| *d);
    assert_eq!(find(Modifiers::NONE, Key::F5), Some(KeyDoes::Leave));
    assert_eq!(find(Modifiers::SHIFT, Key::F5), None);
    assert_eq!(find(Modifiers::ALT, Key::Escape), None);
    assert_eq!(find(Modifiers::SHIFT, Key::F10), Some(KeyDoes::Menu));
    assert_eq!(find(Modifiers::NONE, Key::F10), None);
    assert_eq!(find(Modifiers::COMMAND, Key::PageDown), None, "Ctrl+Page Down is not Page Down");
    for key in [Key::Space, Key::Backspace, Key::Enter, Key::Home, Key::End] {
        assert_eq!(find(Modifiers::NONE, key), None, "{key:?} stays on the page");
    }
}

#[test]
fn the_window_comes_back_as_it_was() {
    let restored = Before { full_screen: false, maximized: false, size: Some(vec2(1200.0, 614.0)), position: Some(pos2(40.0, 30.0)) };
    assert_eq!(
        restored.back(),
        vec![ViewportCommand::Fullscreen(false), ViewportCommand::InnerSize(vec2(1200.0, 614.0)), ViewportCommand::OuterPosition(pos2(40.0, 30.0))]
    );
    let maximized = Before { maximized: true, ..restored };
    assert_eq!(maximized.back(), vec![ViewportCommand::Fullscreen(false), ViewportCommand::Maximized(true)]);
    let full = Before { full_screen: true, ..restored };
    assert!(full.back().is_empty(), "a window in full screen before stays in it");
}

#[test]
fn the_spoken_words_name_the_page_and_its_place() {
    assert_eq!(spoken("Page-2", 2, 3), "Presentation Mode, Page-2, page 2 of 3");
}

#[test]
fn a_failed_link_list_is_not_remembered_as_no_link() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.ui.presentation = Some(Presentation {
        before: None,
        asked_page: false,
        seen_full: false,
        generation: 0,
        backgrounds: false,
        chooser: None,
        menu_asked: false,
        menu_at: None,
        links: ((0, 0, 0), HashMap::new()),
        drawn: Drawn::default(),
    });
    let _ = app.has_link(1, 7);
    let links = &app.ui.presentation.as_ref().expect("the mode").links.1;
    assert!(links.is_empty(), "a failure is not cached as no link");
}
