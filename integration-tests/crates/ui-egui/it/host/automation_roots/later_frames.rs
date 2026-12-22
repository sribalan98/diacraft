//! What a program asks for and the window does in a later frame keeps the program's roots: a comparison its press started, an open that waited on a save, a recovery copy, a file
//! for the bin, and a data file it was let read once. What the person asks for is under none, whatever a program did before.

use std::sync::Arc;

use diacraft_engine::file_access::confine_automation;
use diacraft_engine::prefs::RecentStore;
use diacraft_ui_egui::SavePicker;
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::system_bin::Outcome;
use serde_json::{Value, json};

use super::{World, call, execute, pump, wait_for_the_open};
use crate::files::recovery_start::{copies_on_disk, leave_a_copy};
use crate::host::system_bin::FolderBin;
use crate::support::{Rest, Window, controlled_with, press};

fn compared(window: &Window) -> Value {
    window.state().window_state()["compareDrawings"].clone()
}

/// OK of the Compare dialog and Compare Again of its pane, pressed by a program, read the other drawing under the roots of that press. The person's own Compare Again is under none, and
/// so is the comparison the person asks for after a program's.
#[test]
fn ok_and_compare_again_pressed_through_the_channel_read_only_inside_a_read_root() {
    let world = World::new();
    let (mut window, tx) = world.window();
    execute(&mut window, &tx, "file.new", json!({})).unwrap();
    execute(&mut window, &tx, "window.compareDrawings", json!({})).unwrap();
    window.rest();
    call(&mut window, &tx, "ui.click", json!({"element": "compare.other"})).unwrap();
    pump(&mut window);
    call(&mut window, &tx, "ui.text", json!({"text": world.p("outside", "drawing.diacraft")})).unwrap();
    pump(&mut window);
    call(&mut window, &tx, "ui.click", json!({"element": "compare.ok"})).unwrap();
    pump(&mut window);
    let said = compared(&window);
    assert!(said["run"].is_null(), "OK, pressed by a program, read a drawing outside the read roots: {said}");
    assert!(said["dialog"]["message"].as_str().is_some_and(|words| words.contains("automation")), "{said}");
    // The person compares with that drawing, and a program presses Compare Again.
    press(&mut window, "compare.ok");
    window.rest();
    let said = compared(&window);
    assert!(said["run"].is_object(), "the person is not kept to the roots: {said}");
    call(&mut window, &tx, "ui.click", json!({"element": "compare.again"})).unwrap();
    pump(&mut window);
    let said = compared(&window);
    assert!(said["refusal"].as_str().is_some_and(|words| words.contains("automation")), "Compare Again is the program's that pressed it: {said}");
    // The person presses it: the roots of the press before are not kept for it.
    press(&mut window, "compare.again");
    window.rest();
    let said = compared(&window);
    assert!(said["run"].is_object() && said["refusal"].is_null(), "Compare Again is the person's who pressed it: {said}");
    assert_eq!(window.state().ui_panics(), 0);
}

/// The person's Save Results after a comparison a program asked for is the person's: the file is written where the person says.
#[test]
fn the_persons_results_of_a_comparison_a_program_asked_for_are_written_where_the_person_says() {
    let world = World::new();
    let (mut window, tx) = world.window();
    execute(&mut window, &tx, "file.new", json!({})).unwrap();
    execute(&mut window, &tx, "window.compareDrawings", json!({"other": world.p("read", "drawing.diacraft")})).unwrap();
    window.rest();
    assert!(compared(&window)["run"].is_object(), "{}", compared(&window));
    window.state_mut().execute("window.compareDrawings", &json!({"results": world.p("outside", "results.csv")})).unwrap();
    window.rest();
    assert!(world.exists("outside", "results.csv"), "{}", compared(&window));
}

/// A recent drawing a program pressed is opened after the save it waited on, in whatever frame the person names the file: the open is still the program's.
#[test]
fn an_open_that_waited_on_a_save_is_kept_to_the_read_roots_of_the_program_that_asked_for_it() {
    let world = World::new();
    let wanted = world.dir.file("outside").join("drawing.diacraft");
    let mut recent = RecentStore::in_memory();
    recent.add(&wanted).unwrap();
    let saved = world.dir.file("outside").join("mine.diacraft");
    let chosen = saved.clone();
    let picker: SavePicker = Arc::new(move |_| Some(chosen.clone()));
    let roots = world.roots.clone();
    let (mut window, tx) = controlled_with(move |app| app.with_automation_roots(Some(roots)).with_save_picker(picker).with_recent(recent));
    window.state_mut().execute("file.new", &json!({})).unwrap();
    window.state_mut().execute("page.add", &json!({"name": "Edited"})).unwrap();
    execute(&mut window, &tx, "window.openView", json!({})).unwrap();
    window.rest();
    call(&mut window, &tx, "ui.click", json!({"element": "open.recent.row.0"})).unwrap();
    pump(&mut window);
    assert!(window.state().prompt_open(), "the window asks about the drawing on view first");
    call(&mut window, &tx, "ui.click", json!({"element": "prompt.save"})).unwrap();
    pump(&mut window);
    wait_for_the_open(&mut window);
    assert!(saved.exists(), "the person named the file in the Save dialog, and it is written");
    assert_ne!(window.state().session().path(), Some(wanted.as_path()), "the open that waited on the save read a drawing outside the read roots");
    let said = window.state().open_error().unwrap_or_default().to_owned();
    assert!(said.contains("automation"), "{said}");
}

/// The recovery copies are files outside the roots: a program that presses Open reads none, and one that presses Discard deletes none. The person's press does.
#[test]
fn a_recovery_copy_is_opened_and_discarded_by_a_program_only_inside_the_roots() {
    let world = World::new();
    let store = world.dir.file("outside").join("recovery");
    std::fs::create_dir_all(&store).unwrap();
    leave_a_copy(&store);
    let (roots, root) = (world.roots.clone(), store.clone());
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let (mut window, tx) = controlled_with(move |app| app.with_prefs(prefs).with_recovery(root).with_automation_roots(Some(roots)));
    window.rest();
    let copies = |window: &Window| window.state().window_state()["recovery"]["copies"].clone();
    assert_eq!(copies(&window), json!(1), "the copy is offered");
    call(&mut window, &tx, "ui.click", json!({"element": "recovery.open.0"})).unwrap();
    pump(&mut window);
    assert!(!window.state().display_name().contains("(Recovered)"), "a program opened a copy outside the read roots");
    call(&mut window, &tx, "ui.click", json!({"element": "recovery.discard.0"})).unwrap();
    pump(&mut window);
    assert_eq!((copies_on_disk(&store), copies(&window)), (1, json!(1)), "a program deleted a copy outside the write roots");
    press(&mut window, "recovery.discard.0");
    window.rest();
    assert_eq!((copies_on_disk(&store), copies(&window)), (0, json!(0)), "the person's own Discard is not kept to the roots");
}

/// A file goes to the bin at a program's word only from inside a write root, whoever raised the question.
#[test]
fn a_program_moves_a_file_to_the_bin_only_inside_a_write_root() {
    let world = World::new();
    let bin = FolderBin::new(world.dir.file("bin"));
    let (roots, given) = (world.roots.clone(), bin.clone());
    let (mut window, tx) = controlled_with(move |app| app.with_automation_roots(Some(roots)).with_system_bin(given));
    window.rest();
    let refused = |window: &Window| match window.state().bin_outcome() {
        Some(Outcome::Refused(words)) => words.clone(),
        other => panic!("no refusal: {other:?}"),
    };
    let outside = world.dir.file("outside").join("drawing.diacraft");
    // The person raised the question, and a program answers it.
    assert!(window.state_mut().ask_to_bin(&outside), "the question is asked");
    window.rest();
    call(&mut window, &tx, "ui.click", json!({"element": "bin.move"})).unwrap();
    pump(&mut window);
    assert!(outside.exists(), "a program moved a file outside the write roots to the bin");
    assert!(refused(&window).contains("automation"), "{}", refused(&window));
    // A program that raises it is told at once.
    let asked = confine_automation(Some(&world.roots), || window.state_mut().ask_to_bin(&outside));
    assert!(!asked && refused(&window).contains("--automation-write-root"), "{}", refused(&window));
    // Inside a write root it moves the file.
    let inside = world.dir.file("write").join("drawing.diacraft");
    assert!(confine_automation(Some(&world.roots), || window.state_mut().ask_to_bin(&inside)), "the question is asked");
    window.rest();
    call(&mut window, &tx, "ui.click", json!({"element": "bin.move"})).unwrap();
    pump(&mut window);
    assert!(!inside.exists() && bin.holds("drawing.diacraft").exists(), "{:?}", window.state().bin_outcome());
    // The person's own yes is under no roots.
    assert!(window.state_mut().ask_to_bin(&outside));
    window.rest();
    press(&mut window, "bin.move");
    window.rest();
    assert!(!outside.exists(), "{:?}", window.state().bin_outcome());
}

/// The yes a program gave for a data file goes with its roots to the drawing the window opens next: the person's Refresh All reads the file while it is inside them, and asks once it is not.
#[cfg(unix)]
#[test]
fn a_programs_yes_for_a_data_file_goes_to_the_next_drawing_with_its_roots() {
    let world = World::new();
    let costs = world.dir.file("read").join("costs.csv");
    std::fs::write(&costs, "ID,Name\n1,Ann\n2,Bo\n").unwrap();
    std::fs::write(world.dir.file("outside").join("costs.csv"), "ID,Name\n1,Ann\n2,Bo\n3,Cy\n4,Secret\n").unwrap();
    let (mut window, tx) = world.window();
    execute(&mut window, &tx, "file.new", json!({})).unwrap();
    let set =
        execute(&mut window, &tx, "data.import", json!({"kind": "csv", "path": costs.to_str().unwrap(), "key": ["ID"]})).unwrap()["set"].clone();
    execute(&mut window, &tx, "file.save_as", json!({"path": world.p("write", "linked.diacraft")})).unwrap();
    super::open_as_the_person(&mut window, world.dir.file("write").join("linked.diacraft"));
    let total = |window: &mut Window| window.state_mut().execute("data.rows", &json!({"set": set})).unwrap()["total"].clone();
    std::fs::write(&costs, "ID,Name\n1,Ann\n2,Bo\n3,Cy\n").unwrap();
    let answer = window.state_mut().execute("window.refreshAll", &json!({})).unwrap();
    window.rest();
    assert_eq!(answer.get("asked"), None, "the file was said yes to in this window: {answer}");
    assert_eq!(total(&mut window), json!(3), "{answer}");
    // A link to a file outside the roots stands in its place.
    std::fs::remove_file(&costs).unwrap();
    std::os::unix::fs::symlink(world.dir.file("outside").join("costs.csv"), &costs).unwrap();
    let answer = window.state_mut().execute("window.refreshAll", &json!({})).unwrap();
    window.rest();
    assert_eq!(answer["asked"], json!(true), "the yes of a program holds only inside its roots, and the person is asked: {answer}");
    assert_eq!(total(&mut window), json!(3));
    press(&mut window, "refresh_trust.read");
    window.rest();
    assert_eq!(total(&mut window), json!(4), "the person's own yes reads the file where it is");
}
