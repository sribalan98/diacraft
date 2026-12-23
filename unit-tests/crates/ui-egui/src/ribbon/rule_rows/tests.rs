use super::*;

#[test]
fn the_rows_are_the_sets_that_are_not_hidden_and_a_set_with_a_rule_that_is_not_run_says_so() {
    let list = vec![
        json!({"id": 1, "name": "Flowchart Rule Set", "name_u": "Flowchart", "enabled": true, "hidden": false, "rules": [{"runs": true}, {"runs": true}]}),
        json!({"id": 2, "name": "", "name_u": "BPMN", "enabled": false, "hidden": null, "rules": [{"runs": true}, {"runs": false}]}),
        json!({"id": 3, "name": "Secret", "enabled": true, "hidden": true, "rules": []}),
        json!({"name": "no id"}),
    ];
    let rows = rows_of(&list);
    assert_eq!(
        rows,
        vec![
            SetRow { id: 1, name: "Flowchart Rule Set".to_owned(), enabled: true, partial: false },
            SetRow { id: 2, name: "BPMN".to_owned(), enabled: false, partial: true },
        ]
    );
}

/// Hidden sets take no place in the list: a set that is not hidden is listed however many hidden ones the file has before it.
#[test]
fn a_set_after_many_hidden_ones_is_listed() {
    let hidden = (1..=MAX_ROWS).map(|id| json!({"id": id, "name": format!("Hidden {id}"), "enabled": false, "hidden": true, "rules": []}));
    let shown = json!({"id": MAX_ROWS + 1, "name": "Company rules", "enabled": true, "hidden": false, "rules": []});
    let list: Vec<Value> = hidden.chain([shown]).collect();
    let names: Vec<String> = rows_of(&list).into_iter().map(|row| row.name).collect();
    assert_eq!(names, ["Company rules"]);
}

/// A window on a new drawing with the DiaCraft Rule Set in it.
fn app_with_rules() -> DiacraftApp {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    app.execute("file.new", &json!({})).unwrap();
    app.execute("process.import_rules", &json!({"from": "diacraft"})).unwrap();
    app
}

/// How often the engine was asked for the sets while the rows were taken `frames` times.
fn read_over(app: &mut DiacraftApp, frames: usize) -> usize {
    crate::work::reset();
    for _ in 0..frames {
        kept(app);
    }
    crate::work::work().rule_sets_read
}

#[test]
fn a_list_held_open_asks_for_the_sets_once_while_the_drawing_is_unchanged() {
    let mut app = app_with_rules();
    assert_eq!(read_over(&mut app, 3), 1);
    assert_eq!(read_over(&mut app, 3), 0);
    let id = kept(&mut app)[0].id;
    app.execute("process.rule_set_enable", &json!({"rule_set": id, "enabled": false})).unwrap();
    assert_eq!(read_over(&mut app, 3), 1);
    assert!(!kept(&mut app)[0].enabled);
    app.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(read_over(&mut app, 3), 1);
    assert!(kept(&mut app)[0].enabled);
}

#[test]
fn another_drawing_at_the_same_revision_is_asked_for_its_own_sets() {
    let mut app = app_with_rules();
    let revision = app.session.revision();
    assert_eq!(kept(&mut app).len(), 1);
    // The other drawing takes the window's place as an opened file does.
    let mut other = diacraft_engine::Session::new();
    other.execute("file.new", &json!({})).unwrap();
    while other.revision() < revision {
        other.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    }
    assert_eq!(other.revision(), revision);
    app.session = other;
    app.drawing_replaced();
    assert_eq!(read_over(&mut app, 2), 1);
    assert!(kept(&mut app).is_empty());
}
