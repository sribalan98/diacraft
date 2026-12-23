//! A data file is read beside the window's thread, in whatever frame its turn comes: it is read under the roots of whoever asked for it. The refresh by the clock is the window's own work and is
//! under none, also in a frame that was handed a program's input, but for a file that only a program said yes to, which is read under that program's roots.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::time::Duration;

use diacraft_engine::FileWork;
use diacraft_ui_egui::ControlRequest;
use serde_json::{Value, json};

use super::{World, call, drawing_with_data, execute, open_as_the_person, pump};
use crate::edit::text::editing::type_text;
use crate::features::data::file_reads::{Held, until};
use crate::support::{Rest, Window, controlled_with, press, run_command};

/// A window under the roots of `world` that reads data files on threads, as the shipped window does, through `held`.
fn window_reading(world: &World, held: &Held) -> (Window, Sender<ControlRequest>) {
    let (roots, reader) = (world.roots.clone(), held.clone());
    controlled_with(move |app| app.with_automation_roots(Some(roots)).with_data_reader(move |work: FileWork| reader.read(work)))
}

fn total(window: &mut Window, set: u64) -> Value {
    window.state_mut().execute("data.rows", &json!({"set": set})).unwrap()["total"].clone()
}

/// Lets a minute pass, so that the clock looks for data sets that are due in the next frame: one that was handed a program's key, one that answers a program's request, or one of the window's
/// own.
fn a_minute_later(window: &mut Window, tx: &Sender<ControlRequest>, frame: &str) {
    match frame {
        "input" => {
            call(window, tx, "ui.key", json!({"key": "F6"})).unwrap();
            assert!(window.state().pending_input() > 0, "the key waits for its frame");
            window.advance(Duration::from_secs(60));
            pump(window);
        }
        "request" => {
            window.advance(Duration::from_secs(60));
            call(window, tx, "ui.inspect", json!({})).unwrap();
        }
        _ => window.advance(Duration::from_secs(60)),
    }
    window.rest();
}

/// The files the person said yes to are read by the clock wherever they are, in whatever frame its minute falls.
#[test]
fn the_clock_reads_the_persons_file_also_in_a_frame_that_was_handed_a_programs_input() {
    for frame in ["input", "request", "own"] {
        let world = World::new();
        let (drawing, [first, second]) = drawing_with_data(&world, "outside");
        let (mut window, tx) = window_reading(&world, &Held::free());
        open_as_the_person(&mut window, PathBuf::from(drawing));
        window.state_mut().execute("data.refresh", &json!({"sets": [first], "trust": [first]})).unwrap();
        window.rest();
        assert_eq!((total(&mut window, first), total(&mut window, second)), (json!(3), json!(2)), "the clock has not looked yet");
        a_minute_later(&mut window, &tx, frame);
        let said = window.state().notice().unwrap_or_default().to_owned();
        assert!(!said.contains("automation"), "{frame}: the person is told of a program's roots: {said}");
        assert_eq!(total(&mut window, second), json!(3), "{frame}: the file the person said yes to was not read: {said}");
    }
}

/// A file that only a program said yes to is read by the clock while it is inside that program's roots, and is not once a link that leads out of them stands in its place.
#[cfg(unix)]
#[test]
fn the_clock_reads_a_file_only_a_program_said_yes_to_only_inside_its_roots() {
    for frame in ["input", "request", "own"] {
        for leads_out in [false, true] {
            let world = World::new();
            let (drawing, [first, second]) = drawing_with_data(&world, "read");
            let (mut window, tx) = window_reading(&world, &Held::free());
            execute(&mut window, &tx, "file.open", json!({"path": drawing})).unwrap();
            execute(&mut window, &tx, "data.refresh", json!({"sets": [first], "trust": [first]})).unwrap();
            assert_eq!((total(&mut window, first), total(&mut window, second)), (json!(3), json!(2)), "the clock has not looked yet");
            if leads_out {
                let (inside, outside) = (world.dir.file("read").join("costs.csv"), world.dir.file("outside").join("costs.csv"));
                std::fs::write(&outside, "ID,Name\n1,Ann\n2,Bo\n3,Cy\n4,Secret\n").unwrap();
                std::fs::remove_file(&inside).unwrap();
                std::os::unix::fs::symlink(&outside, &inside).unwrap();
            }
            a_minute_later(&mut window, &tx, frame);
            assert_eq!(total(&mut window, second), json!(if leads_out { 2 } else { 3 }), "{frame}, the file leads out of the roots: {leads_out}");
        }
    }
}

fn selector(window: &Window) -> Value {
    window.state().window_state()["dataSelector"].clone()
}

/// The Data Selector on its file page with the text file `path` typed, by the person.
fn on_the_file_page(window: &mut Window, path: &Path) {
    window.state_mut().execute("file.new", &json!({})).unwrap();
    run_command(window, "window.dataSelector", json!({}));
    press(window, "data.selector.source.csv");
    press(window, "data.selector.next");
    press(window, "data.selector.file");
    type_text(window, path.to_str().unwrap());
}

/// Presses the control `name` as a program does, and draws the frames of the press.
fn program_presses(window: &mut Window, tx: &Sender<ControlRequest>, name: &str) {
    call(window, tx, "ui.click", json!({"element": name})).unwrap();
    while window.state().pending_input() > 0 {
        let events = window.state_mut().next_input_frame();
        window.input_mut().events.extend(events);
        window.step();
    }
    // The dialog of the next page takes its place on the screen.
    for _ in 0..4 {
        window.step();
    }
}

/// A program presses Next while the person's read of the same file, let go of since, is still under way: its own read begins in a later frame, which is the person's, and is kept to the
/// program's roots.
#[test]
fn a_read_that_waited_for_another_is_kept_to_the_roots_of_whoever_asked_for_it() {
    let world = World::new();
    let costs = world.dir.file("outside").join("costs.csv");
    std::fs::write(&costs, "ID,Name\n1,Ann\n2,Secret\n").unwrap();
    let held = Held::default();
    let (mut window, tx) = window_reading(&world, &held);
    on_the_file_page(&mut window, &costs);
    press(&mut window, "data.selector.next");
    held.until_begun(&mut window, 1);
    program_presses(&mut window, &tx, "data.selector.back");
    program_presses(&mut window, &tx, "data.selector.next");
    program_presses(&mut window, &tx, "data.selector.next");
    held.until_begun(&mut window, 1);
    assert_eq!((&selector(&window)["page"], &selector(&window)["reading"]), (&json!("file"), &json!(true)), "{}", selector(&window));
    held.allow_all();
    until(&mut window, "the program's read ends", |window| selector(window)["reading"] == json!(false));
    let said = selector(&window);
    assert_eq!(held.begun().len(), 2);
    assert_eq!((&said["page"], &said["headings"]), (&json!("file"), &Value::Null), "a program was shown a file outside the read roots: {said}");
    assert!(said["message"].as_str().is_some_and(|words| words.contains("automation")), "{said}");
}

/// What the Data Selector kept of a file the person read is no answer to a program whose roots do not hold the file.
#[test]
fn an_answer_kept_for_the_person_is_not_given_to_a_program_outside_its_roots() {
    let world = World::new();
    let costs = world.dir.file("outside").join("costs.csv");
    std::fs::write(&costs, "ID,Name\n1,Ann\n2,Bo\n").unwrap();
    let held = Held::free();
    let (mut window, tx) = window_reading(&world, &held);
    on_the_file_page(&mut window, &costs);
    for _ in 0..2 {
        press(&mut window, "data.selector.next");
        window.rest();
        assert_eq!((selector(&window)["page"].clone(), held.begun().len()), (json!("table"), 1), "the person's second Next reads nothing");
        press(&mut window, "data.selector.back");
    }
    program_presses(&mut window, &tx, "data.selector.next");
    window.rest();
    let said = selector(&window);
    assert_eq!(said["page"], json!("file"), "{said}");
    assert!(said["message"].as_str().is_some_and(|words| words.contains("automation")), "{said}");
}
