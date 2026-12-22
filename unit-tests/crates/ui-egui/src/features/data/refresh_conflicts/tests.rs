use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_doc::data_sets::{Column, Conflict, ConflictKind, DataSet, DataSetParts, DataSets, Key as DataKey, Row};
use diacraft_engine::Session;
use serde_json::{Value, json};

use super::*;

/// The shapes of page 1 in conflict and of page 2: together one more than the pane lists, so the last shape of page 2 is left out.
const ON_PAGE_1: u32 = 4_000;
const ON_PAGE_2: u32 = 97;

fn entry(shape: u32, kind: &str, rows: &[u32], rows_left_out: Option<u32>) -> Value {
    let mut entry = json!({
        "set": 1,
        "set_name": "costs",
        "page": 1,
        "page_name": "Page-1",
        "shape": shape,
        "shape_name": format!("Rectangle.{shape}"),
        "row": 1,
        "kind": kind,
        "rows": rows,
    });
    if let Some(more) = rows_left_out {
        entry["rows_left_out"] = json!(more);
    }
    entry
}

#[test]
fn an_answer_that_leaves_conflicts_out_gives_the_list_and_its_line() {
    let answer = Answer::of(&json!({
        "conflicts": [
            entry(1, "deleted_row", &[], None),
            entry(2, "repeated_row", &[1, 2], Some(298)),
        ],
        "conflict_count": 5,
        "left_out": 3,
    }));
    assert_eq!(answer.listed.len(), 2);
    assert_eq!((answer.conflict_count, answer.left_out), (5, 3));
    assert_eq!(answer.line.as_deref(), Some("Listed: 2 of 5. Resolve these, and the rest are listed."));
    assert_eq!(answer.listed[1].rows_left_out, 298);
}

#[test]
fn an_answer_that_lists_every_conflict_has_no_line() {
    let answer = Answer::of(&json!({
        "conflicts": [entry(1, "repeated_row", &[1, 2], None)],
        "conflict_count": 1,
        "left_out": 0,
    }));
    assert_eq!(answer.listed.len(), 1);
    assert_eq!((answer.conflict_count, answer.left_out), (1, 0));
    assert_eq!(answer.line, None);
    assert_eq!(answer.listed[0].rows_left_out, 0);
}

#[test]
fn a_matching_row_list_says_when_the_shape_could_have_more_rows() {
    assert_eq!(rows_line(64, 300).as_deref(), Some("Listed: 64 of 300 rows."));
    assert_eq!(rows_line(2, 2), None);
    assert_eq!(rows_line(64, 64), None);
}

/// A window on a drawing of two pages whose data set has a deleted-row conflict for every shape, page 1's before page 2's, with the pane's list read. Also the id of page 2.
fn window_with_more_conflicts_than_the_pane_lists() -> (DiacraftApp, u32) {
    let mut session = Session::isolated();
    session.execute("file.new", &json!({})).unwrap();
    let second = u32::try_from(session.execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap()).unwrap();
    let first = session.document().unwrap().pages.get(0).unwrap().id;
    session
        .edit("test: more conflicts than the pane lists", |doc| {
            let mut conflicts = Vec::new();
            for (at, (page, shapes)) in [(first, ON_PAGE_1), (second, ON_PAGE_2)].into_iter().enumerate() {
                let held = Arc::make_mut(doc.pages.get_mut(at).unwrap());
                for shape in 1..=shapes {
                    held.push_shape(Arc::new(Shape::new(shape)));
                    conflicts.push(Conflict { row: 9, page, shape, kind: ConflictKind::RowDeleted });
                }
            }
            let set = DataSet::new(DataSetParts {
                id: 1,
                name: Arc::from("Data"),
                columns: vec![Column::new("ID", "_VisDM_ID")],
                rows: vec![Row { id: 1, values: vec![Some(Box::from("one"))].into_boxed_slice() }],
                key: DataKey::Columns(vec![Arc::from("ID")]),
                conflicts,
                ..DataSetParts::default()
            })
            .unwrap();
            doc.data_sets = Arc::new(DataSets::from_parts(vec![set], 2, Default::default()).unwrap());
            Ok(())
        })
        .unwrap();
    let mut app = DiacraftApp::new(session, None);
    app.read_conflicts();
    assert_eq!(app.ui.refresh.conflicts.listed.len(), 4_096, "the pane lists all but one");
    (app, second)
}

fn shape_ids_of(app: &DiacraftApp, page: u32) -> Vec<u32> {
    app.session.document().unwrap().page(page).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn conflicts_of(app: &DiacraftApp) -> Vec<(u32, u32)> {
    app.session.document().unwrap().data_sets.get(1).unwrap().conflicts().iter().map(|c| (c.page, c.shape)).collect()
}

#[test]
fn delete_all_listed_shapes_leaves_the_shapes_the_pane_does_not_list() {
    let (mut app, second) = window_with_more_conflicts_than_the_pane_lists();
    let first = app.session.document().unwrap().pages.get(0).unwrap().id;
    app.conflict_press(Act::DeleteAll, None);
    assert_eq!(app.ui.refresh.conflicts.said, None);
    assert_eq!(shape_ids_of(&app, first), Vec::<u32>::new());
    assert_eq!(shape_ids_of(&app, second), vec![ON_PAGE_2], "the shape the pane did not list stays");
    assert_eq!(conflicts_of(&app), vec![(second, ON_PAGE_2)]);
}

#[test]
fn keep_all_listed_shapes_leaves_the_conflict_the_pane_does_not_list() {
    let (mut app, second) = window_with_more_conflicts_than_the_pane_lists();
    app.conflict_press(Act::KeepAll, None);
    assert_eq!(app.ui.refresh.conflicts.said, None);
    assert_eq!(conflicts_of(&app), vec![(second, ON_PAGE_2)], "the shape the pane did not list is still in conflict");
    assert_eq!(shape_ids_of(&app, second).len(), ON_PAGE_2 as usize);
}
