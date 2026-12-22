use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Duration;

use super::*;

/// The creator returns while a slow scan (held back here, as a cold disk would) is still going: the first frame does not wait for the
/// faces. The scan is let go afterwards, and then everything has the one database it found.
#[test]
fn the_creator_returns_while_a_slow_scan_is_still_going() {
    let (release, gate) = channel::<()>();
    let fonts = begin_with(move || {
        let _ = gate.recv();
        FontDb::empty()
    });
    let (tx, rx) = channel();
    let creator = fonts.clone();
    std::thread::spawn(move || {
        let started = start(creator);
        let _ = tx.send(started.session.document().is_some());
    });
    assert_eq!(rx.recv_timeout(Duration::from_secs(10)), Ok(true), "the creator waited for the scan, or did not open the first drawing");
    assert!(!fonts.is_ready(), "and the scan is still going");
    release.send(()).unwrap();
    let found = fonts.get();
    assert_eq!(found.face_count(), FontDb::empty().face_count(), "the scan's own database");
    assert!(Arc::ptr_eq(&measure::measure_fonts().unwrap(), &found), "the engine's commits have it too");
    measure::set_measure_fonts(None);
}

/// V16 (and -2): the desktop's start gives the drawing the browser's does, `start_session`'s: one `file.new` with no parameters, nothing to save.
#[test]
fn the_desktops_start_gives_the_shared_blank_drawing() {
    let started = start(begin_with(FontDb::empty));
    let shared = diacraft_ui_egui::start_session();
    for session in [&started.session, &shared] {
        assert_eq!(session.journal().to_vec(), [("file.new".to_owned(), serde_json::json!({}))]);
        assert!(session.path().is_none() && !session.is_dirty());
    }
    let pages = |s: &Session| s.document().map(|d| d.pages.iter().map(|p| p.name.to_string()).collect::<Vec<_>>());
    assert_eq!(pages(&started.session), pages(&shared));
    assert_eq!(started.session.stencils().open_builtins(), shared.stencils().open_builtins());
    measure::set_measure_fonts(None);
}

/// A scan that panics (a font file that breaks the reader) does not stop the app: the faces are the bundled ones, for the window and the
/// engine alike.
#[test]
fn a_scan_that_panics_falls_back_to_the_bundled_faces() {
    let fonts = begin_with(|| panic!("a font the scan cannot read"));
    let started = start(fonts.clone());
    assert!(started.session.document().is_some(), "the window still opens on a drawing");
    let found = fonts.get();
    assert_eq!(found.face_count(), FontDb::bundled().face_count(), "the bundled faces");
    assert!(Arc::ptr_eq(&measure::measure_fonts().unwrap(), &found) && Arc::ptr_eq(&measure::renderer_fonts(), &found));
    measure::set_measure_fonts(None);
}

/// The real scan: `begin` shares what it finds with the engine, the machine's faces and the bundled ones.
#[test]
fn begin_shares_the_machines_faces_with_the_engine() {
    let fonts = begin();
    let found = fonts.get();
    assert!(found.face_count() >= FontDb::bundled().face_count());
    assert!(Arc::ptr_eq(&measure::measure_fonts().unwrap(), &found));
    measure::set_measure_fonts(None);
}
