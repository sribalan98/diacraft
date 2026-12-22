//! A change to a shape data set's definitions reaches the shapes the set was applied to, in the same undo step (vector), and the marker
//! `User.CPMSetList` that a shape keeps of its sets says them in its `Prompt` as well (vectors). The step
//! names of the Shape Data Sets window's commands are those.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::data::shapedata::{define, refused, set, shape, value_of};
use crate::draw::data::shapedata_sets::{
    PROTECTED, add_from, apply, asset_and_room, listed, marker, master_and_instance, rows, sets, shown, two_shapes, with_set,
};
use crate::draw::protect::protect::lock;
use crate::{blank_session, check_session, run, snapshot};

/// First part: the label of Asset's field Owner becomes Owner name. B, which Asset was applied to and whose Owner then became Bo, shows Owner name with Bo; A, which Asset was made from,
/// keeps Owner; one undo step, which one Undo takes back whole.
#[test]
fn a_change_to_a_set_reaches_the_shapes_it_was_applied_to_in_one_undo_step() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b]);
    set(&mut s, b, "Owner", "Bo");
    let steps = snapshot(&s).undo_steps;
    let answer = run(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Owner", "label": "Owner name"}]}));
    assert_eq!(answer["changed"], true);
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    assert_eq!(shown(&mut s, b), listed(&[("Owner", "Owner name", "Bo")]), "the label reaches B and B's own value stays");
    assert_eq!(shown(&mut s, a), listed(&[("Owner", "Owner", "Ann")]), "the shape the set was made from is not one of them");
    assert_eq!(marker(&s, b, "Prompt").as_deref(), Some("[CPM11]Owner name"), "the marker's prompt follows");
    assert_eq!(run(&mut s, "edit.undo", json!({}))["label"], "Define Shape Data");
    assert_eq!(shown(&mut s, b), listed(&[("Owner", "Owner", "Bo")]), "one Undo gives back the shape");
    assert_eq!(sets(&mut s)[0]["fields"][0]["label"], "Owner", "and the set");
    assert_eq!(marker(&s, b, "Prompt").as_deref(), Some("[CPM11]Owner"));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(shown(&mut s, b), listed(&[("Owner", "Owner name", "Bo")]));
    check_session(&s).unwrap();
}

/// Second part: a field added to the set is added to B with no value; one the set loses stays on B as B's own, and Delete of the set leaves it.
#[test]
fn a_field_added_to_a_set_is_added_to_the_shapes_and_a_field_taken_out_stays_theirs() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b]);
    let c = shape(&mut s);
    define(&mut s, c, json!([{"label": "Cost", "name": "Cost", "value": "9"}]));
    run(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Owner"}, {"label": "Cost", "name": "Cost", "type": "number"}]}));
    assert_eq!(shown(&mut s, b), listed(&[("Owner", "Owner", "Ann"), ("Cost", "Cost", "")]), "the new field has no value");
    assert_eq!(value_of(&s, b, "Cost", "Type").as_deref(), Some("2"), "and the set's type");
    assert_eq!(marker(&s, b, "Prompt").as_deref(), Some("[CPM11]Owner,Cost"));
    assert_eq!(shown(&mut s, c), listed(&[("Cost", "Cost", "9")]), "a shape the set was not applied to is not one of them");
    // A field the set has a value for goes with it, as Apply gives it.
    run(
        &mut s,
        "shapedata.set_define",
        json!({"name": "Asset", "fields": [{"row": "Owner"}, {"row": "Cost"}, {"label": "Room", "name": "Room", "value": "R1"}]}),
    );
    assert_eq!(value_of(&s, b, "Room", "Value").as_deref(), Some("R1"));
    // Taking Owner out leaves it on B, as a field of B's own that Delete of the set leaves.
    run(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Cost"}, {"row": "Room"}]}));
    assert_eq!(rows(&mut s, b), ["Owner", "Cost", "Room"]);
    assert_eq!(marker(&s, b, "Prompt").as_deref(), Some("[CPM11]Cost,Room"));
    run(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert_eq!(shown(&mut s, b), listed(&[("Owner", "Owner", "Ann")]));
    check_session(&s).unwrap();
}

/// Every cell the set's change touched is written to the shape, the value apart; a cell the change left alone stays as the shape has it.
#[test]
fn every_changed_cell_but_the_value_is_written_and_a_cell_the_set_did_not_change_stays() {
    let mut s = blank_session();
    let (a, b) = (shape(&mut s), shape(&mut s));
    define(&mut s, a, json!([{"label": "Cost", "name": "Cost", "type": "number", "prompt": "From the set", "value": "5"}]));
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b]);
    define(&mut s, b, json!([{"row": "Cost", "prompt": "Mine"}]));
    set(&mut s, b, "Cost", "7");
    run(
        &mut s,
        "shapedata.set_define",
        json!({"name": "Asset", "fields": [{
            "row": "Cost", "label": "Price", "sort_key": "2", "invisible": true, "ask": true, "lang_id": "en-US", "format": "0.00", "value": "8"
        }]}),
    );
    for (cell_name, want) in [
        ("Label", "Price"),
        ("SortKey", "2"),
        ("Invisible", "1"),
        ("Verify", "1"),
        ("LangID", "en-US"),
        ("Format", "0.00"),
        ("Type", "2"),
        ("Prompt", "Mine"),
    ] {
        assert_eq!(value_of(&s, b, "Cost", cell_name).as_deref(), Some(want), "{cell_name}");
    }
    assert_eq!(value_of(&s, b, "Cost", "Value").as_deref(), Some("7"), "B's own value stays");
    check_session(&s).unwrap();
}

/// A shape's own value stays; a field with no value takes the set's.
#[test]
fn a_shape_with_no_value_takes_the_sets_and_a_shape_with_one_keeps_it() {
    let (mut s, a, b) = two_shapes();
    let c = shape(&mut s);
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b, c]);
    set(&mut s, b, "Owner", "Bo");
    set(&mut s, c, "Owner", "");
    run(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Owner", "value": "Zed"}]}));
    assert_eq!(value_of(&s, b, "Owner", "Value").as_deref(), Some("Bo"));
    assert_eq!(value_of(&s, c, "Owner", "Value").as_deref(), Some("Zed"));
}

/// A type that changes reads the shape's value again, and keeps one that does not read as the new type, with a note.
#[test]
fn a_type_change_reads_the_shapes_value_again_and_keeps_one_it_cannot_read() {
    let mut s = blank_session();
    let (b, c) = (shape(&mut s), shape(&mut s));
    with_set(&mut s, "Qty", &[("Qty", &[("Label", "Qty"), ("Type", "")])]);
    apply(&mut s, &["Qty"], &[b, c]);
    set(&mut s, b, "Qty", "12");
    set(&mut s, c, "Qty", "many");
    let answer = run(&mut s, "shapedata.set_define", json!({"name": "Qty", "fields": [{"row": "Qty", "type": "number"}]}));
    for id in [b, c] {
        assert_eq!(value_of(&s, id, "Qty", "Type").as_deref(), Some("2"), "the type reaches the shape");
    }
    assert_eq!(value_of(&s, b, "Qty", "Value").as_deref(), Some("12"));
    assert_eq!(value_of(&s, c, "Qty", "Value").as_deref(), Some("many"), "kept as it was");
    let notes: Vec<&str> = answer["notes"].as_array().unwrap().iter().filter_map(|n| n.as_str()).collect();
    assert!(notes.iter().any(|n| n.contains("many") && n.contains("does not read as a number")), "{notes:?}");
}

/// The marker's `Prompt` is `[CPM11]` and the labels of the fields of the sets it names, in their order, apart at commas; Rename, Define, Delete and Apply keep it so.
#[test]
fn the_markers_prompt_is_cpm11_and_the_labels_of_the_sets_fields() {
    let mut s = blank_session();
    let b = shape(&mut s);
    run(&mut s, "shapedata.set_add", json!({"name": "One"}));
    run(&mut s, "shapedata.set_define", json!({"name": "One", "fields": [{"row": "Property1", "label": "Alpha"}]}));
    run(&mut s, "shapedata.set_add", json!({"name": "Two"}));
    run(&mut s, "shapedata.set_define", json!({"name": "Two", "fields": [{"label": "Beta", "name": "Beta"}, {"label": "Gamma", "name": "Gamma"}]}));
    let prompt = |s: &Session| (marker(s, b, "Value"), marker(s, b, "Prompt"));
    let said = |value: &str, prompt: &str| (Some(value.to_owned()), Some(prompt.to_owned()));
    apply(&mut s, &["One"], &[b]);
    assert_eq!(prompt(&s), said("One", "[CPM11]Alpha"), "DATA");
    apply(&mut s, &["Two"], &[b]);
    assert_eq!(prompt(&s), said("One;Two", "[CPM11]Alpha,Beta,Gamma"), "both sets' labels, in the order the names are");
    run(&mut s, "shapedata.set_define", json!({"name": "Two", "fields": [{"row": "Beta"}, {"row": "Gamma", "label": "Delta"}]}));
    assert_eq!(prompt(&s), said("One;Two", "[CPM11]Alpha,Beta,Delta"), "Define rewrites it");
    run(&mut s, "shapedata.set_rename", json!({"name": "One", "to": "Uno"}));
    assert_eq!(prompt(&s), said("Uno;Two", "[CPM11]Alpha,Beta,Delta"), "Rename keeps the labels");
    run(&mut s, "shapedata.set_delete", json!({"name": "Uno"}));
    assert_eq!(prompt(&s), said("Two", "[CPM11]Beta,Delta"), "Delete of one set leaves the other's labels");
    run(&mut s, "shapedata.set_delete", json!({"name": "Two"}));
    assert_eq!(prompt(&s), said("", ""), "the row stays, with an empty value and prompt");
    assert!(rows(&mut s, b).is_empty());
    // Remove existing data sets replaces the names and the labels with the new set's.
    run(&mut s, "shapedata.set_add", json!({"name": "Three"}));
    run(&mut s, "shapedata.set_add", json!({"name": "Four"}));
    apply(&mut s, &["Three"], &[b]);
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Four"], "ids": [b], "remove_existing": true}));
    assert_eq!(prompt(&s), said("Four", "[CPM11]Property1"));
    check_session(&s).unwrap();
}

/// After Delete the marker row stays with an empty value, and a reader takes that as no set: Define, Rename and Delete of other sets leave the shape alone, and an Apply writes the
/// row again.
#[test]
fn an_empty_marker_is_no_set() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b]);
    run(&mut s, "shapedata.set_delete", json!({"name": "Asset"}));
    assert_eq!(marker(&s, b, "Value").as_deref(), Some(""));
    add_from(&mut s, "Other", a);
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shapedata.set_define", json!({"name": "Other", "fields": [{"row": "Owner", "label": "Keeper"}]}));
    run(&mut s, "shapedata.set_rename", json!({"name": "Other", "to": "Else"}));
    run(&mut s, "shapedata.set_delete", json!({"name": "Else"}));
    assert_eq!(snapshot(&s).undo_steps, steps + 3);
    assert_eq!((marker(&s, b, "Value").as_deref(), marker(&s, b, "Prompt").as_deref()), (Some(""), Some("")));
    assert!(rows(&mut s, b).is_empty());
    add_from(&mut s, "Asset", a);
    apply(&mut s, &["Asset"], &[b]);
    assert_eq!((marker(&s, b, "Value").as_deref(), marker(&s, b, "Prompt").as_deref()), (Some("Asset"), Some("[CPM11]Owner")));
    assert_eq!(rows(&mut s, b), ["Owner"]);
    check_session(&s).unwrap();
}

/// Last part: a shape the set was applied to with `LockCustProp` on refuses the whole change: the set and every other shape stay as they were and there is no undo step.
#[test]
fn a_protected_shape_refuses_the_whole_change() {
    let (mut s, a, b) = two_shapes();
    add_from(&mut s, "Asset", a);
    let c = shape(&mut s);
    apply(&mut s, &["Asset"], &[b, c]);
    lock(&mut s, c, "LockCustProp", "1");
    let said = refused(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Owner", "label": "Owner name"}]}));
    assert!(said.contains(PROTECTED) && said.contains("LockCustProp"), "{said}");
    assert_eq!(sets(&mut s)[0]["fields"][0]["label"], "Owner", "the set is as it was");
    assert_eq!(shown(&mut s, b), listed(&[("Owner", "Owner", "Ann")]), "so is the free shape");
    lock(&mut s, c, "LockCustProp", "0");
    run(&mut s, "shapedata.set_define", json!({"name": "Asset", "fields": [{"row": "Owner", "label": "Owner name"}]}));
    assert_eq!(shown(&mut s, b), listed(&[("Owner", "Owner name", "Ann")]));
    assert_eq!(shown(&mut s, c), listed(&[("Owner", "Owner name", "Ann")]));
}

/// A set applied to a master reaches the master, and its instances follow it.
#[test]
fn a_master_and_its_instances_follow_a_change_to_a_set() {
    let mut s = blank_session();
    asset_and_room(&mut s);
    let instance = master_and_instance(&mut s);
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Asset2"], "masters": [90]}));
    assert_eq!(shown(&mut s, instance), listed(&[("Row_1", "Owner name", "")]));
    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shapedata.set_define", json!({"name": "Asset2", "fields": [{"row": "Row_1", "label": "Keeper"}]}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(shown(&mut s, instance), listed(&[("Row_1", "Keeper", "")]), "the instance follows its master");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&mut s, instance), listed(&[("Row_1", "Owner name", "")]));
    check_session(&s).unwrap();
}

/// A set added by any of the three ways is the step Define Shape Data, a Delete is Data Set Delete; Rename, Define and Apply keep their names.
#[test]
fn the_steps_of_the_window_are_named_as_the_reference_names_them() {
    let (mut s, a, b) = two_shapes();
    let undo_label = |s: &mut Session| {
        let label = run(s, "edit.undo", json!({}))["label"].clone();
        run(s, "edit.redo", json!({}));
        label
    };
    run(&mut s, "shapedata.set_add", json!({"name": "New"}));
    assert_eq!(undo_label(&mut s), "Define Shape Data", "a new set");
    run(&mut s, "shapedata.set_add", json!({"name": "FromShape", "source": "shape", "shape": a}));
    assert_eq!(undo_label(&mut s), "Define Shape Data", "a set made from a shape");
    run(&mut s, "shapedata.set_add", json!({"name": "FromSet", "source": "set", "from": "New"}));
    assert_eq!(undo_label(&mut s), "Define Shape Data", "a set made from a set");
    apply(&mut s, &["FromShape"], &[b]);
    assert_eq!(undo_label(&mut s), "Apply set");
    run(&mut s, "shapedata.set_rename", json!({"name": "New", "to": "Renamed"}));
    assert_eq!(undo_label(&mut s), "Rename Shape Data Set");
    run(&mut s, "shapedata.set_define", json!({"name": "FromShape", "fields": [{"row": "Owner", "label": "Keeper"}]}));
    assert_eq!(undo_label(&mut s), "Define Shape Data");
    run(&mut s, "shapedata.set_delete", json!({"name": "FromShape"}));
    assert_eq!(undo_label(&mut s), "Data Set Delete");
}
