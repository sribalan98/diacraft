use super::*;

#[test]
fn a_name_without_a_type_gets_csv_and_another_type_is_refused() {
    assert_eq!(with_csv_type("report"), Ok("report.csv".to_owned()));
    assert_eq!(with_csv_type("report."), Ok("report.csv".to_owned()));
    assert_eq!(with_csv_type("a/b/Report.CSV"), Ok("a/b/Report.CSV".to_owned()));
    let refused = with_csv_type("report.txt").unwrap_err();
    assert!(refused.contains(".txt") && refused.contains(".csv"), "{refused}");
}

#[test]
fn the_file_name_of_a_path_is_its_last_part() {
    assert_eq!(file_part("/home/a/Asset report.csv"), "Asset report.csv");
    assert_eq!(file_part("  plain.csv "), "plain.csv");
    assert_eq!(file_part(""), "");
}

#[test]
fn the_step_says_what_it_holds() {
    let mut step = RunStep::new(&Choices::default(), "a.csv".to_owned());
    assert_eq!(step.state(), json!({"format": "table", "path": "a.csv", "separator": "comma", "pages": "this", "message": null}));
    step.csv = true;
    step.all_pages = true;
    step.separator = "tab";
    step.message = Some("words".to_owned());
    assert_eq!(step.state(), json!({"format": "csv", "path": "a.csv", "separator": "tab", "pages": "all", "message": "words"}));
    step.edited();
    assert!(step.message.is_none());
}

/// The report's file starts beside the drawing's file, and a name typed with no folder goes there, with one of the drawing's masters open in front of it.
#[test]
fn a_report_behind_a_master_window_goes_beside_the_drawing() {
    let folder = std::env::temp_dir().join(format!("diacraft-report-master-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"page": 1, "master": "rectangle", "x": 2.0, "y": 2.0})).unwrap();
    session.execute("file.save_as", &json!({"path": folder.join("plan.vsdx").to_str().unwrap()})).unwrap();
    let mut app = DiacraftApp::new(session, None);
    let master = app.session().document().and_then(|doc| doc.masters.iter().next().map(|master| master.id)).expect("a master");
    app.execute("master.edit", &json!({"master": master})).unwrap();
    let started = app.default_report_path("Shape list");
    let typed = app.report_target("r.csv", None);
    std::fs::remove_dir_all(&folder).ok();
    assert_eq!(Path::new(&started).parent(), Some(folder.as_path()), "the box starts in {started}");
    assert_eq!(typed, Ok(folder.join("r.csv").to_string_lossy().into_owned()));
}
