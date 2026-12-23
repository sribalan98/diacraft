use super::*;

use std::sync::atomic::AtomicUsize;

static HUNG: AtomicUsize = AtomicUsize::new(0);
static BLOCKED: AtomicUsize = AtomicUsize::new(0);

static GATE: AtomicUsize = AtomicUsize::new(0);

// ------------------------------------------------------------------------------------------------ the open thread beside a drawing that is held

const CHILD_FIRST: &str = "DIACRAFT_UI_OPEN_FIRST";
const CHILD_SECOND: &str = "DIACRAFT_UI_OPEN_SECOND";

#[test]
fn every_problem_has_words_that_name_the_file_and_no_class() {
    let problems = [
        OpenProblem::NotFound,
        OpenProblem::Denied,
        OpenProblem::NotAFile,
        OpenProblem::FileTooLarge,
        OpenProblem::OutOfMemory,
        OpenProblem::Unreadable,
        OpenProblem::NotAPackage,
        OpenProblem::TooBig,
        OpenProblem::Damaged,
    ];
    for problem in problems {
        let text = refusal_text("plan.vsdx", problem);
        assert!(text.contains("plan.vsdx"), "{text}");
        // The engine's fixed word for a problem is a snake_case class (`not_found`); a person is not shown one.
        assert!(!text.contains(problem.word()) || !problem.word().contains('_'), "{text}");
        assert!(!text.contains('_') && !text.contains("::"), "{text}");
        assert!(text.ends_with('.'), "{text}");
    }
}

/// The words for a file that is no drawing list every type `file.open` opens, the diagram's two among them, by their extensions and with no name of the format (the
/// words of a refusal hold no product's name: the label of the Open dialog is the one place).
#[test]
fn the_words_for_a_file_that_is_no_drawing_name_the_two_types_of_a_diagram() {
    let said = refusal_text("notes.drawio", OpenProblem::NotAPackage);
    assert!(said.starts_with("notes.drawio is not a drawing file DiaCraft can open."), "{said}");
    for kind in [".diacraft", ".vsdx", ".vstm", ".odg", ".otg", ".fodg", ".drawio", ".dio"] {
        assert!(said.contains(kind), "{kind} is not named: {said}");
    }
    assert!(!said.to_lowercase().contains("draw.io"), "{said}");
    assert!(said.ends_with('.'), "{said}");
}

/// The engine reports a file of a newer version of the format, and one that needs a part it does not know, as `NotAPackage`, and says which in its own words. The window
/// tells those by name; every other refusal is told by its kind, whatever the engine's words are, and nothing from the engine's words but a plain version reaches a person.
#[test]
fn a_newer_version_of_the_format_is_told_by_its_version_and_every_other_refusal_by_its_kind() {
    let newer = "made by a newer DiaCraft (format 2.0): this DiaCraft cannot open it, and a newer one can (newer_major)";
    let said = refusal_words("plan.diacraft", OpenProblem::NotAPackage, newer);
    assert!(said.starts_with("plan.diacraft was made by a newer DiaCraft (format 2.0), which this DiaCraft cannot open."), "{said}");
    assert!(said.contains("not damaged") && !said.contains("newer_major") && !said.contains("not a drawing file"), "{said}");
    // A version that is more than numbers and dots is not repeated (the words are the engine's, and the file chose the numbers), and the words are the same without one.
    for odd in [
        "made by a newer DiaCraft (format 2.0<b>): x",
        "made by a newer DiaCraft (format ): x",
        "made by a newer DiaCraft: x",
        "made by a newer DiaCraft (format 1234567890123456789012345.0): x",
    ] {
        let said = refusal_words("a.diacraft", OpenProblem::NotAPackage, odd);
        assert!(said.starts_with("a.diacraft was made by a newer DiaCraft, which this DiaCraft cannot open."), "{odd}: {said}");
    }
    let needs = "the file needs a part of the role \"x\" and this DiaCraft does not know it: this DiaCraft cannot open it (required_role)";
    let said = refusal_words("a.diacraft", OpenProblem::NotAPackage, needs);
    assert!(
        said.contains("needs a part that this DiaCraft does not know")
            && said.contains("not damaged")
            && !said.contains("required_role")
            && !said.contains("\"x\""),
        "{said}"
    );
    // Another reason, or the same words under another kind, is told as the kind says.
    assert_eq!(refusal_words("a", OpenProblem::NotAPackage, "this is not a drawing file (not_zip): x"), refusal_text("a", OpenProblem::NotAPackage));
    assert_eq!(refusal_words("a", OpenProblem::Damaged, newer), refusal_text("a", OpenProblem::Damaged));
    assert_eq!(refusal_words("a", OpenProblem::NotAPackage, ""), refusal_text("a", OpenProblem::NotAPackage));
}

/// A file named as a legacy XML type that holds no XML is told in the words the command line gives, and only under the kind the engine gives them.
#[test]
fn a_legacy_xml_name_with_no_xml_is_told_in_the_engine_s_words() {
    let words = diacraft_engine::legacyxmlfile::NO_XML;
    assert_eq!(refusal_words("a.vdx", OpenProblem::NotAPackage, words), format!("a.vdx cannot be read: {words}."));
    assert_eq!(refusal_words("a.vdx", OpenProblem::Damaged, words), refusal_text("a.vdx", OpenProblem::Damaged));
    assert_eq!(refusal_words("a.vdx", OpenProblem::NotAPackage, "this is not a legacy XML drawing"), refusal_text("a.vdx", OpenProblem::NotAPackage));
}

#[test]
fn a_mermaid_file_is_refused_in_the_engine_s_words_with_the_line() {
    let words = "flow.mmd is a Mermaid flowchart DiaCraft cannot read: line 3: a quote is not closed.";
    for problem in [OpenProblem::Damaged, OpenProblem::NotAPackage, OpenProblem::TooBig] {
        assert_eq!(refusal_words("flow.mmd", problem, words), words);
        assert_eq!(refusal_words("flow.vsdx", problem, words), refusal_text("flow.vsdx", problem), "the words of another file are not repeated");
    }
}

#[test]
fn a_failure_says_the_old_drawing_is_still_open_only_when_there_is_one() {
    let failure = Failure::Refused(EngineError::CannotOpen { cmd: "file.open".into(), problem: OpenProblem::Damaged, msg: "raw reader text".into() });
    let with = failure_text("a.vsdx", &failure, true);
    assert!(with.contains("still open") && with.contains("damaged") && !with.contains("raw reader text"), "{with}");
    assert!(!failure_text("a.vsdx", &failure, false).contains("still open"));
    let panic = failure_text("a.vsdx", &Failure::Panicked("index out of bounds: secret.txt".into()), true);
    assert!(!panic.contains("secret") && panic.contains("internal problem"), "{panic}");
}

#[test]
fn a_file_name_has_no_folders_and_no_control_characters() {
    assert_eq!(name_of(Path::new("/home/someone/Plans/floor.vsdx")), "floor.vsdx");
    assert!(!name_of(Path::new("a\u{1b}[31m.vsdx")).contains('\u{1b}'));
}

fn panicking(_: &Path, _: bool) -> Result<Opened, Failure> {
    panic!("the reader broke on secret.vsdx")
}

/// As [`wait_for_the_reading`], for a read that takes as long as the machine makes it (two parses of 80,000 shapes, one after the other, on a loaded one): a hang is still an end, after
/// two minutes of looks (the window reads no time of its own: `integration-tests/crates/ui-egui/it/window/clock/clock.rs`).
fn wait_for_a_long_reading(app: &mut DiacraftApp, ctx: &Context) {
    for _ in 0..24_000 {
        app.advance_open(ctx);
        if app.opening_now().is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the reading did not end in two minutes");
}

fn wait_for_the_reading(app: &mut DiacraftApp, ctx: &Context) {
    for _ in 0..2000 {
        app.advance_open(ctx);
        if app.opening_now().is_none() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the reading did not end");
}

/// A panic in reading shows an error, the app goes on, and the old document is kept.
#[test]
fn a_panic_in_reading_is_a_message_and_the_old_document_stays() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({"name": "Second"})).unwrap();
    let revision = session.revision();
    let mut app = DiacraftApp::new(session, None);
    app.opening.reader = panicking;
    let ctx = Context::default();
    let (reply, answer) = channel();
    app.start_open(&ctx, PathBuf::from("/somewhere/plans.vsdx"), Some(reply), OpenKind::Open { edit_template: false }).unwrap();
    assert!(app.opening_now().is_some(), "reading has begun on its thread");
    wait_for_the_reading(&mut app, &ctx);
    let message = app.open_error().expect("an error is shown").to_owned();
    assert!(message.contains("plans.vsdx") && message.contains("internal problem") && message.contains("still open"), "{message}");
    assert!(!message.contains("secret") && !message.contains("somewhere"), "nothing of the panic or the folder: {message}");
    assert_eq!(app.session().revision(), revision, "the session is the one that was open");
    assert_eq!(app.session().document().map(|d| d.pages.len()), Some(2));
    assert_eq!(app.ui_panics(), 0, "caught on the reading thread, not by a frame");
    let told = answer.try_recv().expect("the control channel is answered").unwrap_err();
    assert!(!told.contains("secret"), "{told}");
    // The app goes on: another file can be opened at once.
    app.opening.reader = panicking;
    assert!(app.start_open(&ctx, PathBuf::from("/x/other.vsdx"), None, OpenKind::Open { edit_template: false }).is_ok());
    wait_for_the_reading(&mut app, &ctx);
    assert!(app.open_error().is_some_and(|m| m.contains("other.vsdx")));
}

#[test]
fn a_second_open_while_one_is_read_is_told_to_wait_and_starts_nothing() {
    fn slow(_: &Path, _: bool) -> Result<Opened, Failure> {
        std::thread::sleep(Duration::from_millis(300));
        Err(Failure::NotText)
    }
    let mut app = DiacraftApp::new(Session::new(), None);
    app.opening.reader = slow;
    let ctx = Context::default();
    app.start_open(&ctx, PathBuf::from("/x/first.vsdx"), None, OpenKind::Open { edit_template: false }).unwrap();
    let refused = app.start_open(&ctx, PathBuf::from("/x/second.vsdx"), None, OpenKind::Open { edit_template: false }).unwrap_err();
    assert!(refused.contains("first.vsdx") && refused.contains("wait"), "{refused}");
    assert_eq!(app.opening_now().map(|(n, _)| n), Some("first.vsdx"));
    wait_for_the_reading(&mut app, &ctx);
}

/// A disk that does not answer: blocked until the test lets it go (and for at most thirty seconds, so a failing test ends).
fn hung(_: &Path, _: bool) -> Result<Opened, Failure> {
    for _ in 0..3000 {
        if HUNG.load(Ordering::SeqCst) == 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({"name": "From the hung disk"})).unwrap();
    Ok(Opened { session, result: json!({}), stencil_notes: Vec::new() })
}

fn quick(_: &Path, _: bool) -> Result<Opened, Failure> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({"name": "Second"})).unwrap();
    session.execute("page.add", &json!({"name": "Third"})).unwrap();
    Ok(Opened { session, result: json!({}), stencil_notes: Vec::new() })
}

/// An open on a hung network mount does not leave "Opening..." up for ever, and a later Open is not told to wait. Cancel lets
/// the person go on; the hung thread's answer, if it ever comes, is thrown away; a caller on the control channel is told.
#[test]
fn an_open_on_a_hung_disk_can_be_cancelled_and_the_next_open_goes_through() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let revision = session.revision();
    let mut app = DiacraftApp::new(session, None);
    let ctx = Context::default();
    HUNG.store(0, Ordering::SeqCst);
    app.opening.reader = hung;
    let (reply, answer) = channel();
    app.start_open(&ctx, PathBuf::from("/mnt/hung/plans.vsdx"), Some(reply), OpenKind::Open { edit_template: false }).unwrap();
    app.advance_open(&ctx);
    assert_eq!(app.opening_now().map(|(n, _)| n), Some("plans.vsdx"));
    assert!(
        app.start_open(&ctx, PathBuf::from("/x/other.vsdx"), None, OpenKind::Open { edit_template: false }).unwrap_err().contains("wait"),
        "while it hangs, another waits"
    );
    assert!(app.cancel_open());
    assert!(app.opening_now().is_none(), "the progress card goes");
    assert_eq!(answer.try_recv().expect("the control channel is told").unwrap_err(), "Opening plans.vsdx was cancelled.");
    assert!(app.notice().is_some_and(|n| n == "Cancelled opening plans.vsdx."), "{:?}", app.notice());
    assert!(!app.cancel_open(), "nothing left to cancel");
    // The next open goes through, though the hung thread is still alive.
    app.opening.reader = quick;
    app.start_open(&ctx, PathBuf::from("/x/other.vsdx"), None, OpenKind::Open { edit_template: false }).unwrap();
    wait_for_the_reading(&mut app, &ctx);
    assert_eq!(app.session().document().map(|d| d.pages.len()), Some(3), "the file that was not cancelled is open");
    // The disk answers at last: what it brings is thrown away, not put in the place of the drawing the person went on to.
    HUNG.store(1, Ordering::SeqCst);
    for _ in 0..50 {
        app.advance_open(&ctx);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(app.session().document().map(|d| d.pages.len()), Some(3));
    assert!(app.open_error().is_none() && app.opening_now().is_none());
    assert_ne!(app.session().revision(), revision);
}

/// A disk that answers when the test lets it (and at the latest after thirty seconds, so a failing test ends).
fn gated(_: &Path, _: bool) -> Result<Opened, Failure> {
    for _ in 0..3000 {
        if GATE.load(Ordering::SeqCst) == 1 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({"name": "From the file"})).unwrap();
    Ok(Opened { session, result: json!({}), stencil_notes: Vec::new() })
}

/// The window takes no edits meanwhile, rather than asking when the file arrives: while a file is being read the
/// drawing under the progress card takes no drag, no key and no click on the toolbar, so nothing the person did is replaced without a word.
#[test]
fn while_a_file_is_read_the_window_takes_no_edits_from_the_person() {
    use egui::{Event, Key, Modifiers, PointerButton};
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let id = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0})).unwrap()["id"].as_u64().unwrap();
    let mut w = egui_kittest::Harness::builder().with_size([1280.0, 900.0]).with_step_dt(1.0 / 60.0).build_eframe(|_| {
        // A clock that stands still, as in every test window (`clock.rs`): the window's timers do not run out in the middle of the `run`s below.
        DiacraftApp::new(session, None).with_inline_pictures(crate::render_worker::bundled_drawer()).with_clock(crate::clock::Clock::manual())
    });
    w.run();
    w.state_mut().execute("view.zoom", &json!({"percent": 100})).unwrap();
    w.run();
    w.state_mut().select(&[id as u32]);
    w.run();
    let centre = w.state().screen_point_at((3.0, 3.0)).unwrap();
    let undo = w.state().element("qat.Undo").unwrap().rect.center();
    GATE.store(0, Ordering::SeqCst);
    w.state_mut().opening.reader = gated;
    let ctx = w.ctx.clone();
    w.state_mut().start_open(&ctx, PathBuf::from("/x/other.vsdx"), None, OpenKind::Open { edit_template: false }).unwrap();
    w.step();
    w.step();
    assert!(w.state().opening_now().is_some() && w.state().is_modal_open(), "a file is being read");
    let revision = w.state().session().revision();
    let send = |w: &mut egui_kittest::Harness<'static, DiacraftApp>, event: Event| {
        w.input_mut().events.push(event);
        w.step();
    };
    // A drag of the selected rectangle.
    for _ in 0..3 {
        send(&mut w, Event::PointerMoved(centre));
    }
    send(&mut w, Event::PointerButton { pos: centre, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    for step in 1..=5 {
        send(&mut w, Event::PointerMoved(centre + egui::vec2(0.0, -20.0 * step as f32)));
    }
    let end = centre + egui::vec2(0.0, -100.0);
    send(&mut w, Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    // Delete, Undo by the keys, Undo by the toolbar.
    for (key, modifiers) in [(Key::Delete, Modifiers::NONE), (Key::Z, Modifiers::COMMAND)] {
        send(&mut w, Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
        send(&mut w, Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers });
    }
    for pressed in [true, false] {
        send(&mut w, Event::PointerMoved(undo));
        send(&mut w, Event::PointerButton { pos: undo, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    assert!(w.state().opening_now().is_some(), "still being read");
    assert_eq!(w.state().session().revision(), revision, "the drawing was not changed while the file was read");
    assert_eq!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len(), 1, "and the shape is still there");
    // The file arrives, and replaces a drawing the person did not change in the meantime.
    GATE.store(1, Ordering::SeqCst);
    for _ in 0..500 {
        w.step();
        if w.state().opening_now().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(w.state().opening_now().is_none());
    assert_eq!(w.state().session().document().map(|d| d.pages.len()), Some(2), "the file that was read is open");
}

/// Cancelling over and over does not pile threads up without end: past four that are still blocked, an Open is refused in words.
#[test]
fn threads_left_blocked_by_cancelled_opens_are_bounded() {
    fn blocked(_: &Path, _: bool) -> Result<Opened, Failure> {
        for _ in 0..3000 {
            if BLOCKED.load(Ordering::SeqCst) == 1 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(Failure::NotText)
    }
    BLOCKED.store(0, Ordering::SeqCst);
    let mut app = DiacraftApp::new(Session::new(), None);
    app.opening.reader = blocked;
    let ctx = Context::default();
    for n in 0..MAX_READERS {
        app.start_open(&ctx, PathBuf::from(format!("/mnt/hung/{n}.vsdx")), None, OpenKind::Open { edit_template: false }).unwrap();
        assert!(app.cancel_open());
    }
    let refused = app.start_open(&ctx, PathBuf::from("/mnt/hung/last.vsdx"), None, OpenKind::Open { edit_template: false }).unwrap_err();
    assert!(refused.contains("still waiting on the disk") && !refused.contains("::"), "{refused}");
    assert!(app.opening_now().is_none(), "nothing was started");
    // They end when the disk gives up, and Open works again.
    BLOCKED.store(1, Ordering::SeqCst);
    for _ in 0..300 {
        if app.opening.readers.load(Ordering::SeqCst) == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(app.opening.readers.load(Ordering::SeqCst), 0, "the threads ended and were counted out");
    app.opening.reader = quick;
    assert!(app.start_open(&ctx, PathBuf::from("/x/ok.vsdx"), None, OpenKind::Open { edit_template: false }).is_ok());
    wait_for_the_reading(&mut app, &ctx);
}

/// A line of `/proc/self/status`, in kibibytes.
fn status_kib(key: &str) -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap();
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|rest| rest.trim_start_matches(':').split_whitespace().next().and_then(|n| n.parse().ok()))
        .unwrap()
}

/// The child: a window whose session holds a drawing of 80,000 shapes, and the real reader of the open thread (a session of its own, on a thread) asked for a second file.
#[test]
#[ignore = "run by the test below under `ulimit -v`; alone it needs the files in the environment"]
fn window_child() {
    let (Ok(first), Ok(second)) = (std::env::var(CHILD_FIRST), std::env::var(CHILD_SECOND)) else { return };
    let mut session = Session::new();
    session.execute("file.open", &json!({ "path": first })).unwrap();
    let mut app = DiacraftApp::new(session, None);
    let ctx = Context::default();
    app.start_open(&ctx, PathBuf::from(&second), None, OpenKind::Open { edit_template: false }).unwrap();
    wait_for_the_reading(&mut app, &ctx);
    println!("\nWINDOW message={}", app.open_error().unwrap_or("none"));
    println!("WINDOW pages={} VmPeak={}KiB", app.session().document().map_or(0, |d| d.pages.len()), status_kib("VmPeak"));
}

/// The window's own reader, on a machine that takes the thread off its core at the moment the read gives its room back: the thread still has the drawing it read then. It goes on when another
/// read has taken the room, or when none has in a second of looks.
fn read_and_pause(path: &Path, edit_template: bool) -> Result<Opened, Failure> {
    let mut paused = false;
    let pause = move || {
        for _ in 0..100 {
            if paused || diacraft_engine::memory::reserved() > 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        paused = true;
    };
    let read = Opening::default().reader;
    diacraft_engine::memory::seams::when_room_given_back(pause, || read(path, edit_template))
}

/// The child of the cancelled read: a window with no drawing is asked to open a drawing of 80,000 shapes, Cancel is pressed at once, and the same file is opened again while the
/// cancelled thread (a thread cannot be stopped) still parses. **The order is the one of a loaded machine**: the cancelled read gives its room back and stops there with its drawing in hand.
#[test]
#[ignore = "run by the test below under `ulimit -v`; alone it needs the file in the environment"]
fn cancelled_child() {
    let Ok(path) = std::env::var(CHILD_FIRST) else { return };
    // The wait for the cancelled thread is as long as a loaded machine needs to parse 80,000 shapes (the product's is 30 seconds).
    diacraft_engine::memory::seams::set_read_wait(Duration::from_secs(120));
    let mut app = DiacraftApp::new(Session::new(), None);
    let ctx = Context::default();
    let reader = std::mem::replace(&mut app.opening.reader, read_and_pause);
    app.start_open(&ctx, PathBuf::from(&path), None, OpenKind::Open { edit_template: false }).unwrap();
    app.opening.reader = reader;
    assert!(app.cancel_open(), "a file was being opened");
    // The cancelled thread loads its file and then holds the budget while it parses; the next Open is made when it does, so that it finds the budget held and waits. (Made before, its
    // thread would hold the budget first, and the cancelled one would be the one to wait: the wait is then not what is tested.) A bound of looks, and no time of the machine's.
    for _ in 0..12_000 {
        if diacraft_engine::memory::reserved() > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(diacraft_engine::memory::reserved() > 0, "the cancelled thread holds the budget while it parses");
    // The same file again, or the file the test names (`CHILD_SECOND`): a small one, which waits for the cancelled thread and is read when it ends.
    let next = std::env::var(CHILD_SECOND).unwrap_or_else(|_| path.clone());
    app.start_open(&ctx, PathBuf::from(&next), None, OpenKind::Open { edit_template: false }).unwrap();
    wait_for_a_long_reading(&mut app, &ctx);
    // The cancelled thread runs to its end, and gives back what it held.
    while app.opening.readers.load(Ordering::SeqCst) > 0 {
        std::thread::sleep(Duration::from_millis(10));
    }
    println!("\nWINDOW message={}", app.open_error().unwrap_or("none"));
    println!("WINDOW pages={} VmPeak={}KiB", app.session().document().map_or(0, |d| d.pages.len()), status_kib("VmPeak"));
    println!("WINDOW reserved={}", diacraft_engine::memory::reserved());
}

/// Runs `cancelled_child` under the limit on `first`, and then `second` (the same file when there is none): what it printed.
///
/// The limit is on address space, and it has to measure what the window holds. The C library of this test program gives each thread an arena of its own, and the arena of a thread that has
/// ended keeps the address space of a drawing that is gone, 1.5 GB for 80,000 shapes: the next thread takes as much again. So the child has one arena for all threads. (The app's allocator,
/// mimalloc, gives a thread the memory another has freed.) Two such drawings that are alive at once do not fit under the limit with one arena either.
fn run_cancelled_child(first: &Path, second: Option<&Path>) -> String {
    let exe = std::env::current_exe().unwrap();
    let script = "ulimit -v 3000000 && exec \"$0\" --exact files::file_open::tests::cancelled_child --ignored --nocapture --test-threads=1";
    let mut command = std::process::Command::new("/bin/sh");
    command.arg("-c").arg(script).arg(exe).env("MALLOC_ARENA_MAX", "1").env(CHILD_FIRST, first);
    if let Some(second) = second {
        command.env(CHILD_SECOND, second);
    }
    let out = command.output().unwrap();
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned());
    assert!(out.status.success(), "the window aborted under `ulimit -v 3000000`: {:?}\n{stdout}\n{stderr}", out.status);
    assert!(stdout.contains("WINDOW reserved=0"), "the reads that ended gave back what they held: {stdout}");
    stdout
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_small_file_opened_after_a_cancelled_read_of_80000_shapes_waits_for_it_and_is_opened() {
    // The wait is what this holds: the next Open after a Cancel, while the cancelled thread still parses, finds the budget held, and is read when that thread ends (a read that was
    // refused for it, or that took the part of the budget a drawing gave back, is a file that main opens and this does not).
    let dir = std::env::temp_dir().join(format!("diacraft-ui-cancel-small-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (big, small) = (dir.join("big.vsdx"), dir.join("small.vsdx"));
    std::fs::write(&big, diacraft_testkit::package::typical_drawing(20, 4_000, None)).unwrap();
    std::fs::write(&small, diacraft_testkit::package::typical_drawing(1, 10, None)).unwrap();
    let stdout = run_cancelled_child(&big, Some(&small));
    let _ = std::fs::remove_dir_all(&dir);
    let message = stdout.lines().find(|l| l.starts_with("WINDOW message=")).unwrap_or("no message line");
    let state = stdout.lines().find(|l| l.starts_with("WINDOW pages=")).unwrap_or("no state line");
    assert_eq!(message, "WINDOW message=none", "the small file was opened: {stdout}");
    assert!(state.starts_with("WINDOW pages=1 "), "and it is the drawing that is open: {state}");
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_file_opened_again_while_its_cancelled_read_still_parses_is_read_when_that_drawing_is_gone_and_does_not_abort() {
    // Cancel, then Open, while the cancelled thread still parses (`MAX_READERS` lets four live): a read holds the budget until its drawing has been handed over or dropped, so the second
    // read of 80,000 shapes is given all of the budget, and the two do not make a process of 3.3 GB that aborts under `ulimit -v 3000000`.
    let dir = std::env::temp_dir().join(format!("diacraft-ui-cancel-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bytes = diacraft_testkit::package::typical_drawing(20, 4_000, None);
    let path = dir.join("a.vsdx");
    std::fs::write(&path, &bytes).unwrap();
    drop(bytes);
    let stdout = run_cancelled_child(&path, None);
    let _ = std::fs::remove_dir_all(&dir);
    let message = stdout.lines().find(|l| l.starts_with("WINDOW message=")).unwrap_or("no message line");
    let state = stdout.lines().find(|l| l.starts_with("WINDOW pages=")).unwrap_or("no state line");
    assert_eq!(message, "WINDOW message=none", "the file opens alone, and so it opens after a cancelled read of it: {stdout}");
    assert!(state.starts_with("WINDOW pages=20 "), "and it is the drawing that is open: {state}");
    let kib: u64 = state.split("VmPeak=").nth(1).and_then(|r| r.split("KiB").next()).and_then(|n| n.parse().ok()).unwrap();
    assert!(kib < 3_000_000 / 100 * 90, "the address space reached {kib} KiB of the 3,000,000 the limit allows: {state}");
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "macOS cannot limit a process's address space (`ulimit -v` fails there), and this test runs its child under that limit"
)]
fn a_file_the_open_thread_reads_beside_the_drawing_of_80000_shapes_the_window_holds_is_refused_in_words_and_the_drawing_stays_open() {
    // File > Open, `diacraft FILE` and the control channel's `file.open` read in a session of their own on a thread while the window's session holds the drawing: the second
    // read was given the whole budget, and the process, 3.3 GB, aborted under `ulimit -v 3000000`. The ledger of the engine holds the first.
    let dir = std::env::temp_dir().join(format!("diacraft-ui-open-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bytes = diacraft_testkit::package::typical_drawing(20, 4_000, None);
    let (first, second) = (dir.join("a.vsdx"), dir.join("b.vsdx"));
    std::fs::write(&first, &bytes).unwrap();
    std::fs::write(&second, &bytes).unwrap();
    drop(bytes);
    let exe = std::env::current_exe().unwrap();
    let script = "ulimit -v 3000000 && exec \"$0\" --exact files::file_open::tests::window_child --ignored --nocapture --test-threads=1";
    let out =
        std::process::Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(CHILD_FIRST, &first).env(CHILD_SECOND, &second).output().unwrap();
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned());
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "the window's open thread aborted under `ulimit -v 3000000`: {:?}\n{stdout}\n{stderr}", out.status);
    let message = stdout.lines().find(|l| l.starts_with("WINDOW message=")).unwrap_or("no message line");
    assert!(message.contains("b.vsdx") && message.contains("not enough memory") && message.contains("still open"), "{message}");
    assert!(!message.contains("diacraft-ui-open") && !message.contains('_'), "nothing of the folder and no class word: {message}");
    let state = stdout.lines().find(|l| l.starts_with("WINDOW pages=")).unwrap_or("no state line");
    assert!(state.contains("pages=20"), "the drawing that was open is open still: {state}");
    let kib: u64 = state.split("VmPeak=").nth(1).and_then(|r| r.split("KiB").next()).and_then(|n| n.parse().ok()).unwrap();
    assert!(kib < 3_000_000 / 100 * 90, "the address space reached {kib} KiB of the 3,000,000 the limit allows: {state}");
}
