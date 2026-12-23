use super::*;
use diacraft_engine::Session;

fn app_with_stencil_picker() -> DiacraftApp {
    DiacraftApp::new(Session::new(), None).with_stencil_picker(std::sync::Arc::new(|| None))
}

fn stencil_file(name: &str) -> PathBuf {
    use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};

    let path = std::env::temp_dir().join(format!("diacraft-stencil-{}-{name}.vssx", std::process::id()));
    let cells = r#"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let bytes = VsdxBuilder::new()
        .document_type("application/vnd.ms-visio.stencil.main+xml") // brand-ok: a content type the format defines
        .master(MasterSpec::new(1, "Box").shapes(&shape(5, cells)))
        .build();
    std::fs::write(&path, bytes).unwrap();
    path
}

fn notes(n: usize) -> Vec<String> {
    (1..=n).map(|k| format!("Note {k}.")).collect()
}

#[test]
fn the_message_names_the_first_three_stencils_that_were_not_opened_again_and_counts_the_rest() {
    assert_eq!(notes_message(&[]), "");
    assert_eq!(notes_message(&notes(1)), "Note 1.");
    assert_eq!(notes_message(&notes(3)), "Note 1. Note 2. Note 3.", "three are named, and none is counted");
    assert_eq!(notes_message(&notes(4)), "Note 1. Note 2. Note 3. 1 more stencil was not opened again.");
    assert_eq!(notes_message(&notes(6)), "Note 1. Note 2. Note 3. 3 more stencils were not opened again.");
}

#[test]
fn a_stencil_that_did_not_open_again_is_told_by_the_kind_of_trouble_and_by_name() {
    let refused =
        EngineError::CannotOpen { cmd: "stencil.open".to_owned(), problem: diacraft_engine::OpenProblem::OutOfMemory, msg: "words".to_owned() };
    assert_eq!(not_opened_again("Big.vssx", &refused), "There is not enough memory to open Big.vssx. It was not opened again in the new drawing.");
    let other = EngineError::Failed { cmd: "stencil.open".to_owned(), msg: "this is a drawing, not a stencil".to_owned() };
    let words = not_opened_again("Plan.vsdx", &other);
    assert!(words.starts_with("The stencil Plan.vsdx was not opened again in the new drawing: ") && words.contains("not a stencil"), "{words}");
}

#[test]
fn a_stencil_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    use std::sync::Arc;

    let failing: FilePicker = Arc::new(|| panic!("the dialog could not be started"));
    let ctx = Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_stencil_picker(failing);
    app.pick_stencil(&ctx);
    assert!(app.stencil_dialog_open(), "the chooser is running");
    for _ in 0..200 {
        app.advance_stencil_dialog(&ctx);
        if !app.stencil_dialog_open() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!app.stencil_dialog_open(), "no dialog is left waiting");
    assert_eq!(app.notice(), Some("The file chooser closed."));
}

#[test]
fn a_program_asking_for_a_stencil_without_a_path_is_refused_with_words_and_a_person_still_gets_the_chooser() {
    let mut app = app_with_stencil_picker();
    app.in_control_request = true;
    let refused = app.command_open_stencil(None).unwrap_err().to_string();
    assert!(refused.contains("give a") && refused.contains("path"), "{refused}");
    assert!(!app.ui.stencils.want_dialog && !app.stencil_dialog_open(), "a program opens no dialog");
    for (in_control_request, synthetic_frame) in [(false, true), (false, false)] {
        let mut app = app_with_stencil_picker();
        app.in_control_request = in_control_request;
        app.synthetic_frame = synthetic_frame;
        let answer = app.command_open_stencil(None).unwrap();
        assert_eq!(answer, json!({"dialog": true}));
        assert!(app.ui.stencils.want_dialog && app.stencil_dialog_open(), "a person asks for the chooser");
    }
}

#[test]
fn a_program_asking_for_a_stencil_with_a_path_still_opens_it_with_no_dialog() {
    let mut app = app_with_stencil_picker();
    app.execute("file.new", &json!({})).unwrap();
    let path = stencil_file("open");
    app.in_control_request = true;
    let answer = app.command_open_stencil(Some(path.to_str().unwrap())).unwrap();
    assert!(answer.get("id").is_some(), "{answer}");
    assert!(!app.ui.stencils.want_dialog && !app.stencil_dialog_open());
    let _ = std::fs::remove_file(&path);
}

/// A stencil file of `masters` masters, each called `Zorblax`: a word no built-in stencil has.
fn write_zorblax(name: &str, masters: u32) -> PathBuf {
    use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};

    let path = std::env::temp_dir().join(format!("diacraft-zorblax-{}-{name}.vssx", std::process::id()));
    let cells = r#"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let package = (1..=masters).fold(
        VsdxBuilder::new().document_type("application/vnd.ms-visio.stencil.main+xml"), // brand-ok: a content type the format defines
        |b, n| b.master(MasterSpec::new(n, "Zorblax").shapes(&shape(5, cells))),
    );
    std::fs::write(&path, package.build()).unwrap();
    path
}

/// The ids `file-N` of the stencils each result of the search is in, in order of id, with the id of its heading.
fn results_of(app: &DiacraftApp) -> Vec<(String, String)> {
    let found = app.ui.stencils.search.as_ref().expect("a search is on");
    let mut ids: Vec<(String, String)> =
        found.stencil.masters.iter().map(|m| (m.stencil.clone().unwrap(), m.home.as_ref().unwrap().id.clone())).collect();
    ids.sort();
    ids
}

#[test]
fn the_ids_the_window_keeps_follow_the_stencil_files_a_drawing_that_is_read_opens_again() {
    let [alpha, beta, gamma, delta] = ["alpha", "beta", "gamma", "delta"].map(|name| write_zorblax(name, 1));
    let mut app = DiacraftApp::new(Session::new(), None);
    for path in [&alpha, &beta, &gamma, &delta] {
        app.open_stencil_file(path).unwrap();
    }
    app.close_stencil("file-1").unwrap();
    app.ui.stencils.order = ["file-4", "file-3", "file-2"].map(str::to_owned).to_vec();
    assert!(app.show_stencil("file-3"));
    app.command_search(Some("Zorblax"), None).unwrap();
    app.ui.stencils.pane.selection.only("file-3\u{1}1");
    app.ui.stencils.search.as_mut().unwrap().more.insert("file-3".to_owned(), 1);
    assert_eq!(app.ui.stencils.search.as_ref().unwrap().stencil.masters.len(), 3, "beta, gamma and delta have a result");

    // Two of the files are saved again with other contents, so they are read again and numbered anew (beta takes the number alpha had, gamma the one beta had), and the third is gone.
    write_zorblax("beta", 2);
    write_zorblax("gamma", 3);
    std::fs::remove_file(&delta).unwrap();
    let mut session = Session::new();
    reopen(&mut session, &app.stencil_paths());
    app.session = session;
    app.stencils_after_open();

    let renumbered = |id: &str| (id.to_owned(), id.to_owned());
    let kept: Vec<&str> = app.ui.stencils.files.iter().map(|(id, ..)| id.as_str()).collect();
    assert_eq!(kept, ["file-1", "file-2"], "beta and gamma opened again");
    assert_eq!(
        results_of(&app),
        [renumbered("file-1"), renumbered("file-2")],
        "the results name the files they were found in; delta's left the list"
    );
    assert_eq!(app.ui.stencils.search.as_ref().unwrap().matches, 2);
    assert_eq!(app.ui.stencils.before_search.as_deref(), Some("file-2"), "Stop search goes back to gamma");
    assert_eq!(app.ui.stencils.order, ["file-2", "file-1"]);
    assert_eq!(app.ui.stencils.pane.selection.keys(), ["file-2\u{1}1"]);
    assert_eq!(app.ui.stencils.search.as_ref().unwrap().more.get("file-2"), Some(&1));
    for path in [alpha, beta, gamma] {
        std::fs::remove_file(path).unwrap();
    }
}
