use super::*;

/// The drawing the window holds goes on the list of recent drawings with one of its masters open in front of it, as it is the drawing that has the file.
#[test]
fn the_drawing_behind_a_master_window_goes_on_the_list_of_recent_drawings() {
    let folder = std::env::temp_dir().join(format!("diacraft-recent-master-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("plan.vsdx");
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"page": 1, "master": "rectangle", "x": 2.0, "y": 2.0})).unwrap();
    session.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut app = DiacraftApp::new(session, None).with_recent(RecentStore::in_memory());
    let master = app.session().document().and_then(|doc| doc.masters.iter().next().map(|master| master.id)).expect("a master");
    app.execute("master.edit", &json!({"master": master})).unwrap();
    app.record_recent(&path);
    let listed = app.recent.recent().count();
    std::fs::remove_dir_all(&folder).ok();
    assert_eq!(listed, 1, "the drawing's row is not on the list");
}
