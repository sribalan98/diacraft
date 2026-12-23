use super::*;
use diacraft_engine::stencil::Units;
use egui_kittest::kittest::Queryable;

#[test]
fn wizard_host_stop_keeps_listening_for_the_completed_result() {
    let mut existing = diacraft_engine::Session::new();
    existing.execute("file.new", &json!({"template":"basic_flowchart"})).unwrap();
    let mut app = DiacraftApp::new(existing, None);
    let mut setup = Setup::new(&app, "organization_chart_wizard", Units::Metric, None).unwrap();
    let progress = Arc::new(Progress::default());
    progress.report("Scanning a controlled source", true);
    let (send, done) = mpsc::channel();
    setup.job = Some(Job { progress: progress.clone(), revision: app.session.revision(), done, params: Arc::new(json!({})), waits: 0 });
    app.ui.new_page.wizard = Some(setup);
    let mut w = egui_kittest::Harness::builder().with_size([800.0, 600.0]).build_eframe(|_| app);
    w.step();
    w.get_by_label("Scanning a controlled source");
    w.get_by_label("Stop").click();
    w.step();
    w.step();
    assert!(progress.stop_requested() && !progress.cancelled());
    assert!(w.state().wizard_working());
    assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);
    let ready = Prepared::create(json!({"template":"organization_chart_wizard","wizard":{"empty":true}}), progress).unwrap();
    assert!(send.send(Ok(ready)).is_ok());
    w.step();
    assert!(!w.state().wizard_working());
    assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"]);
}

/// The tests' rest waits for the file chooser of an organization chart's employee file: the window says it waits for it while the chooser is open,
/// and not before it opens or once it has answered.
#[test]
fn the_window_says_it_waits_for_the_employee_file_chooser_while_it_is_open() {
    let (answer, asked) = mpsc::channel::<()>();
    let asked = std::sync::Mutex::new(asked);
    let picker: crate::FilePicker = Arc::new(move || {
        let _ = asked.lock().unwrap().recv();
        Some(std::path::PathBuf::from("people.csv"))
    });
    let mut existing = diacraft_engine::Session::new();
    existing.execute("file.new", &json!({"template":"basic_flowchart"})).unwrap();
    let mut app = DiacraftApp::new(existing, None).with_employee_picker(picker);
    assert!(!app.choosing_employee_file(), "no setup is open");
    app.ui.new_page.wizard = Some(Setup::new(&app, "organization_chart_wizard", Units::Metric, None).unwrap());
    let mut w = egui_kittest::Harness::builder().with_size([800.0, 600.0]).build_eframe(|_| app);
    w.step();
    assert!(!w.state().choosing_employee_file(), "the setup has not asked for a file");
    w.get_by_label("Browse…").click();
    w.step();
    assert!(w.state().choosing_employee_file(), "the chooser is open");
    answer.send(()).unwrap();
    for _ in 0..4_000 {
        w.step();
        if !w.state().choosing_employee_file() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(!w.state().choosing_employee_file(), "the chooser has answered");
}

/// A drawing that was worked on is not the untouched start with one of its masters open in front of it, so Cancel asks for no new drawing.
#[test]
fn cancel_behind_a_master_window_leaves_the_worked_on_drawing() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"page": 1, "master": "rectangle", "x": 2.0, "y": 2.0})).unwrap();
    let mut app = DiacraftApp::new(session, None);
    let master = app.session().document().and_then(|doc| doc.masters.iter().next().map(|master| master.id)).expect("a master");
    app.execute("master.edit", &json!({"master": master})).unwrap();
    app.ui.new_page.initial_blank = Some(app.session.revision());
    let setup = Setup::new(&app, "organization_chart_wizard", Units::Metric, None).unwrap();
    app.wizard_cancel(setup);
    assert_eq!(app.notice(), None, "a new drawing was asked for, and refused");
}
