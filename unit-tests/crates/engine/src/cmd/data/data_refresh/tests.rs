use std::sync::Arc;

use diacraft_doc::data_sets::{Column, Conflict, ConflictKind, DataSet, DataSetParts, DataSets, Key, Row};
use diacraft_doc::{Document, Shape};
use serde_json::{Value, json};

use crate::Session;

/// A drawing as a file may hold one: a page of `shapes` shapes, and data set 1 with `rows` rows that all have the key `same` and with the conflicts `conflicts`, which nothing holds to
/// one for each shape.
fn drawing(shapes: u32, rows: u32, conflicts: Vec<Conflict>) -> Session {
    let mut doc = Document::new_blank();
    let page = crate::draw::page_mut(&mut doc, 1).unwrap();
    for id in 1..=shapes {
        page.push_shape(Arc::new(Shape::new(id)));
    }
    let set = DataSet::new(DataSetParts {
        id: 1,
        name: Arc::from("Data"),
        columns: vec![Column::new("ID", "_VisDM_ID")],
        rows: (1..=rows).map(|id| Row { id, values: vec![Some(Box::from("same"))].into_boxed_slice() }).collect(),
        key: Key::Columns(vec![Arc::from("ID")]),
        conflicts,
        ..DataSetParts::default()
    })
    .unwrap();
    doc.data_sets = Arc::new(DataSets::from_parts(vec![set], 2, Default::default()).unwrap());
    let mut session = Session::isolated();
    session.replace_document("file.open", doc).unwrap();
    session
}

fn repeated(shape: u32) -> Conflict {
    Conflict { row: 1, page: 1, shape, kind: ConflictKind::RowRepeated }
}

fn ask(session: &mut Session, command: &str, params: &Value) -> Value {
    session.execute(command, params).unwrap()
}

/// The answer does not grow with the conflicts of the file times the rows of their key: 4,000 conflicts over 16,383 rows of one key, a file of 88 KB, took 5 GB.
#[test]
fn the_list_of_conflicts_is_held_to_its_caps_and_says_what_it_leaves_out() {
    let mut session = drawing(1, 300, (1..=4_200).map(repeated).collect());
    let answer = ask(&mut session, "data.conflicts", &json!({}));
    let listed = answer["conflicts"].as_array().unwrap();
    assert_eq!(listed.len(), 4_096, "the conflicts listed");
    let most = listed.iter().map(|one| one["rows"].as_array().unwrap().len()).max();
    assert_eq!(most, Some(256), "the rows listed for one conflict");
    assert_eq!(listed[0]["rows_left_out"], json!(44));
    assert_eq!((&answer["conflict_count"], &answer["left_out"]), (&json!(4_200), &json!(104)));
    // A row that is not listed can be chosen all the same: it has the key of the shape's row.
    let resolved = ask(&mut session, "data.resolve", &json!({"set": 1, "shape": 1, "action": "row", "row": 300}));
    assert_eq!(resolved["resolved"], json!([{"page": 1, "shape": 1}]));
}

/// A list that is whole says so, and an entry that is whole names nothing left out.
#[test]
fn a_short_list_of_conflicts_leaves_nothing_out() {
    let mut session = drawing(2, 3, vec![repeated(1), repeated(2)]);
    let answer = ask(&mut session, "data.conflicts", &json!({}));
    assert_eq!((&answer["conflict_count"], &answer["left_out"]), (&json!(2), &json!(0)));
    assert_eq!(answer["conflicts"][1]["rows"], json!([1, 2, 3]));
    assert_eq!(answer["conflicts"][1].get("rows_left_out"), None);
}

/// The shape of a conflict is found without a read of its whole page for each.
#[test]
fn the_conflicts_of_a_page_are_listed_without_a_read_of_the_page_for_each() {
    const SHAPES: u32 = 500;
    let mut session = drawing(SHAPES, 2, (1..=SHAPES).map(repeated).collect());
    let before = crate::tally::draw::shapes_read();
    let answer = ask(&mut session, "data.conflicts", &json!({}));
    let read = crate::tally::draw::shapes_read() - before;
    assert_eq!(answer["conflicts"].as_array().unwrap().len(), 500);
    assert!(read <= 1_000, "{read} shapes were read to find 500");
}

/// Every conflict repeats the names of its set and its page, so a long one is cut.
#[test]
fn the_names_a_conflict_is_listed_with_are_cut() {
    let mut session = drawing(1, 2, vec![repeated(1)]);
    session
        .edit("Test", |doc| {
            crate::draw::page_mut(doc, 1).unwrap().name = Arc::from("p".repeat(5_000));
            Ok(())
        })
        .unwrap();
    let answer = ask(&mut session, "data.conflicts", &json!({}));
    let length = |key: &str| answer["conflicts"][0][key].as_str().unwrap().len();
    assert_eq!((length("set_name"), length("page_name")), (4, 1_024));
}

/// A shape that a file names in many conflicts is resolved once, and all of them end.
#[test]
fn a_shape_with_many_conflicts_is_resolved_once() {
    for action in ["keep", "ignore_all"] {
        let kind = if action == "keep" { ConflictKind::RowDeleted } else { ConflictKind::RowRepeated };
        let many = [1, 2, 1, 1, 2].map(|shape| Conflict { row: 1, page: 1, shape, kind }).to_vec();
        let mut session = drawing(2, 2, many);
        let answer = ask(&mut session, "data.resolve", &json!({"set": 1, "action": action}));
        assert_eq!(answer["resolved"], json!([{"page": 1, "shape": 1}, {"page": 1, "shape": 2}]), "{action}");
        assert_eq!(answer["conflicts"], json!(0), "{action}");
    }
}

fn deleted(shape: u32) -> Conflict {
    Conflict { row: 9, page: 1, shape, kind: ConflictKind::RowDeleted }
}

fn shapes_on(session: &Session) -> Vec<u32> {
    session.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// Delete and keep act on the shapes a call lists and on no other, however often it names one.
#[test]
fn delete_and_keep_act_on_the_listed_shapes_only() {
    for action in ["delete", "keep"] {
        let mut session = drawing(3, 1, vec![deleted(1), deleted(2), deleted(3)]);
        let listed = json!([{"page": 1, "shape": 3}, {"page": 1, "shape": 1}, {"page": 1, "shape": 1}]);
        let answer = ask(&mut session, "data.resolve", &json!({"set": 1, "action": action, "shapes": listed}));
        assert_eq!(answer["resolved"], json!([{"page": 1, "shape": 1}, {"page": 1, "shape": 3}]), "{action}");
        assert_eq!(answer["conflicts"], json!(1), "{action}");
        let left = if action == "delete" { vec![2] } else { vec![1, 2, 3] };
        assert_eq!(shapes_on(&session), left, "{action}");
    }
}

#[test]
fn a_list_left_out_null_or_empty_means_every_shape_whose_row_is_gone() {
    for list in [None, Some(Value::Null), Some(json!([]))] {
        let mut session = drawing(3, 1, vec![deleted(1), deleted(2), deleted(3)]);
        let mut params = json!({"set": 1, "action": "keep"});
        if let Some(list) = list.clone() {
            params["shapes"] = list;
        }
        let answer = ask(&mut session, "data.resolve", &params);
        assert_eq!(answer["conflicts"], json!(0), "{list:?}");
    }
}

/// A listed shape that has no conflict the action resolves, gone by an earlier call for another set, say, is passed over: the answer says which were resolved.
#[test]
fn a_listed_shape_with_no_such_conflict_is_passed_over() {
    let mut session = drawing(3, 2, vec![deleted(1), repeated(2)]);
    let listed = json!([{"page": 1, "shape": 1}, {"page": 1, "shape": 2}, {"page": 1, "shape": 3}, {"page": 7, "shape": 1}]);
    let answer = ask(&mut session, "data.resolve", &json!({"set": 1, "action": "delete", "shapes": listed}));
    assert_eq!(answer["resolved"], json!([{"page": 1, "shape": 1}]));
    assert_eq!((answer["conflicts"].clone(), shapes_on(&session)), (json!(1), vec![2, 3]));
    let none = session.execute("data.resolve", &json!({"set": 1, "action": "delete", "shapes": [{"page": 1, "shape": 3}]}));
    assert!(none.unwrap_err().to_string().contains("no conflict that this resolves"));
}

#[test]
fn a_list_that_cannot_be_read_or_does_not_go_with_the_call_is_refused() {
    let one = json!([{"page": 1, "shape": 1}]);
    let too_many = Value::Array((1..=4_097).map(|shape| json!({"page": 1, "shape": shape})).collect());
    for (params, words) in [
        (json!({"action": "delete", "shapes": 1}), "`shapes` must be an array"),
        (json!({"action": "delete", "shapes": [1]}), "each entry of `shapes` needs `page` and `shape`"),
        (json!({"action": "delete", "shapes": [{"page": 1}]}), "each entry of `shapes` needs `page` and `shape`"),
        (json!({"action": "delete", "shapes": [{"page": -1, "shape": 1}]}), "`page` must be a whole number"),
        (json!({"action": "delete", "shapes": too_many}), "at most 4096"),
        (json!({"action": "keep", "shapes": one, "shape": 1}), "takes the place of `shape` and `page`"),
        (json!({"action": "keep", "shapes": one, "page": 1}), "takes the place of `shape` and `page`"),
        (json!({"action": "ignore_all", "shapes": one}), "`shapes` goes with `action` delete or keep"),
        (json!({"action": "row", "shapes": one, "shape": 1, "row": 1}), "`shapes` goes with `action` delete or keep"),
    ] {
        let mut session = drawing(2, 2, vec![deleted(1), repeated(2)]);
        let mut call = params.clone();
        call["set"] = json!(1);
        let said = session.execute("data.resolve", &call).unwrap_err().to_string();
        assert!(said.contains(words), "{said:?} does not say {words:?} for {call}");
        assert_eq!(shapes_on(&session), vec![1, 2]);
        assert_eq!(ask(&mut session, "data.conflicts", &json!({}))["conflict_count"], json!(2));
    }
}
