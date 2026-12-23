use std::sync::Arc;
use std::sync::mpsc::channel;
use std::time::Duration;

use diacraft_engine::measure::scan_fonts_with;
use diacraft_fonts::FontDb;

use super::*;

/// One set of faces for the window, found on a thread of its own. `with_fonts` gives the same faces to the page's pictures, the Print view's
/// sheets, a print, the Font box's list and the window's watch of the scan (the format view's), builds none of its own, and **does not wait for the
/// scan** (the first frame comes before the faces): the scan here is held back, and the test holds one holder and each of the others. When the scan
/// is done they all have the one database.
#[test]
fn with_fonts_shares_one_set_of_faces_with_everything_that_sets_text_and_does_not_wait_for_it() {
    let (release, gate) = channel::<()>();
    // A scan that is let go after five seconds whatever happens, so that a `with_fonts` that waited would fail below and not hang.
    let backstop = release.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5));
        let _ = backstop.send(());
    });
    let fonts = scan_fonts_with(move || {
        let _ = gate.recv();
        FontDb::bundled()
    });
    let mut app = DiacraftApp::new(Session::new(), None).with_fonts(fonts.clone());
    assert!(!fonts.is_ready(), "`with_fonts` did not wait for the scan");
    assert_eq!(
        fonts.holders(),
        9,
        "the test, the engine's commits, the pictures, the theme preview's pictures, the Print view's preview, the print, the Font box, the window's watch and the interface-font worker hold the faces"
    );
    assert!(matches!(&app.ui.print.fonts, crate::print::PrintFonts::Shared(held) if held.same_as(&fonts)));
    release.send(()).unwrap();
    // The renderer a print job builds draws in the database the scan found.
    let db = fonts.get();
    crate::hold::join_font_workers().unwrap();
    app.watch_fonts(&egui::Context::default());
    assert!(app.interface_fonts.is_none(), "the completed answer was consumed once");
    let before = Arc::strong_count(&db);
    let renderer = app.ui.print.fonts.clone().renderer();
    assert_eq!(Arc::strong_count(&db), before + 1, "the print's renderer holds the same database and not a copy");
    drop(renderer);
    diacraft_engine::measure::set_measure_fonts(None);
    // A window given none keeps to the machine's faces, read by the job's own thread, and the tests' windows to the bundled faces.
    let plain = DiacraftApp::new(Session::new(), None);
    assert!(matches!(plain.ui.print.fonts, crate::print::PrintFonts::System));
}

#[test]
fn interface_font_preparation_never_blocks_frames_after_metadata_is_ready() {
    let (release, gate) = channel();
    let (started, began) = channel();
    let (finished, prepared) = channel();
    let mut db = FontDb::empty();
    assert_eq!(db.add_font_data(diacraft_fonts::synth::SynthFont::new("Inter").ascii(550).build()).added, 1);
    let fonts = diacraft_engine::measure::SharedFonts::ready(Arc::new(db));
    assert!(fonts.is_ready(), "the metadata scan is already complete");
    let mut app = DiacraftApp::new(Session::new(), None).with_font_watch(fonts.clone());
    app.interface_fonts = crate::fonts::Preparation::start(move || {
        started.send(std::thread::current().id()).unwrap();
        gate.recv_timeout(Duration::from_secs(5)).unwrap();
        let definitions = crate::fonts::font_definitions_with(&fonts.get());
        finished.send(()).unwrap();
        definitions
    });
    assert!(app.interface_fonts.is_some());
    assert_ne!(began.recv_timeout(Duration::from_secs(5)).unwrap(), std::thread::current().id());
    let mut window = egui_kittest::Harness::builder().with_size([800.0, 500.0]).build_eframe(|_| app);
    let first_frame = window.state().frames();
    for _ in 0..5 {
        window.step();
    }
    assert!(window.state().frames() >= first_frame + 5, "frames continue while face loading is held");
    assert!(window.state().interface_fonts.is_some());
    assert!(prepared.try_recv().is_err(), "preparation has not been released");
    release.send(()).unwrap();
    prepared.recv_timeout(Duration::from_secs(5)).unwrap();
    crate::hold::join_font_workers().unwrap();
    window.step();
    assert!(window.state().interface_fonts.is_none(), "the completed answer was consumed once");
    window.step();
    window.ctx.fonts(|fonts| assert!(fonts.definitions().font_data.contains_key("Inter-UI-Regular")));
}
