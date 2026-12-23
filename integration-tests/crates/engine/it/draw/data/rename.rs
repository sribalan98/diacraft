//! `shape.rename` and `style.rename`, through `Session::execute`.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Owner, Style};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// The words shape `id` of page 1 shows.
fn words(s: &Session, id: u32) -> String {
    shown_text_view(doc(s), 1, id).map(|v| v.chars).unwrap_or_default()
}

/// The text each field of shape `id` of page 1 shows.
fn field_texts(s: &Session, id: u32) -> Vec<String> {
    shown_text_view(doc(s), 1, id).map(|v| v.fields.into_iter().map(|f| f.text).collect()).unwrap_or_default()
}

/// The drawing: ten rectangles of the Rectangle tool (`ID` 1 to 10), the last two grouped as `ID` 11, and a Basic Shapes Rectangle (`ID` 12).
fn ten_and_one() -> Session {
    let mut s = blank_session();
    for i in 0..10u32 {
        let x = 1.0 + f64::from(i % 5) * 1.5;
        let y = 2.0 + f64::from(i / 5) * 2.0;
        run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + 1.0, y + 0.5]]}));
    }
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [9, 10], "page": 1})));
    assert_eq!(group, 11);
    assert_eq!(drop_shape(&mut s, "rectangle", 8.0, 6.0), 12);
    s
}

/// The formula of a cell of shape `id` of page `page`, as `sheet.cell` answers it.
fn formula(s: &mut Session, page: u32, id: u32, cell: &str) -> Value {
    run(s, "sheet.cell", json!({"page": page, "id": id, "cell": cell}))["formula"].clone()
}

fn value(s: &mut Session, page: u32, id: u32, cell: &str) -> f64 {
    run(s, "sheet.cell", json!({"page": page, "id": id, "cell": cell}))["value"].as_f64().unwrap()
}

fn set(s: &mut Session, page: u32, id: u32, cell: &str, text: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": text}));
}

fn rename(s: &mut Session, id: u32, name: &str) -> Value {
    run(s, "shape.rename", json!({"id": id, "name": name}))
}

/// The `Name`, `NameU` and custom flags of a shape of page 1.
fn names_of(s: &Session, id: u32) -> (Option<String>, Option<String>, Option<String>, Option<String>) {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    (
        shape.name.as_deref().map(str::to_owned),
        shape.name_u.as_deref().map(str::to_owned),
        shape.raw.get("IsCustomName").map(str::to_owned),
        shape.raw.get("IsCustomNameU").map(str::to_owned),
    )
}

/// Catches a rename that changes a value, that rewrites a reference by `ID`, that leaves a formula naming the old name, or that is more than one undo step.
#[test]
fn a_renamed_shape_is_still_read_by_every_formula() {
    let mut s = ten_and_one();
    set(&mut s, 1, 2, "Width", "Sheet.1!Width");
    set(&mut s, 1, 3, "Width", "Rectangle!Width");
    let (two, three) = (value(&mut s, 1, 2, "Width"), value(&mut s, 1, 3, "Width"));
    rename(&mut s, 1, "Box");
    let before = snapshot(&s);
    let answer = rename(&mut s, 12, "Door");
    assert_eq!(answer["name"], "Door");
    assert_eq!(answer["was"], "Rectangle");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Special Properties"));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    assert_eq!(value(&mut s, 1, 2, "Width"), two);
    assert_eq!(value(&mut s, 1, 3, "Width"), three);
    assert_eq!(formula(&mut s, 1, 2, "Width"), "Sheet.1!Width");
    assert_eq!(formula(&mut s, 1, 3, "Width"), "Sheet.12!Width");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(formula(&mut s, 1, 3, "Width"), "Rectangle!Width");
    assert_eq!(names_of(&s, 12).0.as_deref(), Some("Rectangle"));
    check_session(&s).unwrap();
}

/// Catches a name written into `Name` alone, a name not marked as the person's own, a changed `ID` or text, and an unchanged name that makes a step.
#[test]
fn a_rename_writes_name_and_name_u_and_marks_the_name_custom() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "shape.set_text", json!({"page": 1, "id": id, "text": "words"}));
    rename(&mut s, id, "  Front Door  ");
    let custom = Some("1".to_owned());
    assert_eq!(names_of(&s, id), (Some("Front Door".into()), Some("Front Door".into()), custom.clone(), custom));
    assert_eq!(words(&s, id), "words");
    let before = snapshot(&s);
    rename(&mut s, id, "Front Door");
    let after = snapshot(&s);
    assert_eq!(after.document, before.document, "the same name again changes nothing");
    assert_eq!(after.undo_steps, before.undo_steps, "and makes no step");
}

/// The refusals. Catches an empty name, a name past 255 characters, a control character, another shape's name at the same level in any letter case, and a
/// `Sheet.<number>` that names another shape; each refusal leaves the drawing as it was.
#[test]
fn a_name_that_cannot_be_given_is_refused_in_words() {
    let mut s = ten_and_one();
    rename(&mut s, 1, "Box");
    let before = snapshot(&s);
    for (id, name, words) in [
        (4, "", "1 to 255"),
        (4, "   ", "1 to 255"),
        (4, &"x".repeat(256) as &str, "1 to 255"),
        (4, "a\nb", "control"),
        (4, "Box", "Box"),
        (4, "BOX", "BOX"),
        (4, "Rectangle", "Rectangle"),
        (4, "Sheet.9", "Sheet."),
        (4, "sheet.9", "sheet."),
    ] {
        let e = s.execute("shape.rename", &json!({"id": id, "name": name})).unwrap_err();
        assert!(bad_params_msg(&e).contains(words), "{name:?}: {e}");
        assert_eq!(snapshot(&s), before, "{name:?} must change nothing");
    }
    let e = s.execute("shape.rename", &json!({"id": 999, "name": "Gone"})).unwrap_err();
    assert!(bad_params_msg(&e).contains("999"), "{e}");
    assert!(s.execute("shape.rename", &json!({"id": 4, "name": 7})).is_err());
    assert!(s.execute("shape.rename", &json!({})).is_err());
    // Its own `Sheet.<ID>` is a name it may take, 255 characters are allowed, and a member may hold a top-level shape's name (the level is what counts).
    rename(&mut s, 4, "Sheet.4");
    rename(&mut s, 4, &"y".repeat(255));
    rename(&mut s, 9, "Box");
    assert_eq!(names_of(&s, 9).0.as_deref(), Some("Box"));
    check_session(&s).unwrap();
}

/// Catches a formula of another page, or of a member of a group, left naming the old name.
#[test]
fn formulas_of_other_pages_and_of_members_follow_the_rename() {
    let mut s = blank_session();
    let door = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "page.add", json!({"name": "Two"}));
    let away = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 2, "x": 3.0, "y": 3.0})));
    set(&mut s, 2, away, "Height", "Pages[Page-1]!Rectangle!Width");
    let (a, b) = (drop_shape(&mut s, "ellipse", 6.0, 2.0), drop_shape(&mut s, "ellipse", 8.0, 2.0));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b], "page": 1})));
    rename(&mut s, a, "Left");
    set(&mut s, 1, b, "Height", "Left!Width");
    let (height, far) = (value(&mut s, 1, b, "Height"), value(&mut s, 2, away, "Height"));
    rename(&mut s, a, "Port");
    rename(&mut s, door, "Door");
    assert_eq!(formula(&mut s, 1, b, "Height"), format!("Sheet.{a}!Width"));
    assert_eq!(formula(&mut s, 2, away, "Height"), format!("Pages[Page-1]!Sheet.{door}!Width"));
    assert_eq!(value(&mut s, 1, b, "Height"), height);
    assert_eq!(value(&mut s, 2, away, "Height"), far);
    assert!(group > 0);
    check_session(&s).unwrap();
}

/// R67 step 3 and the capture of another shape's `<name>.<ID>`. Catches a formula that read a nameless instance by its master's stem lost when the shape is named, and a
/// formula that read another shape by name and `ID` taken over by the new name.
#[test]
fn a_formula_that_read_by_stem_or_by_name_and_id_keeps_its_shape() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let second = drop_shape(&mut s, "rectangle", 6.0, 2.0);
    let reader = drop_shape(&mut s, "diamond", 4.0, 6.0);
    s.edit("test: no name", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == second).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        shape.name = None;
        shape.name_u = None;
        Ok(())
    })
    .unwrap();
    set(&mut s, 1, second, "Width", "3");
    set(&mut s, 1, reader, "Width", &format!("Rectangle.{second}!Width"));
    rename(&mut s, second, "Box");
    assert_eq!(formula(&mut s, 1, reader, "Width"), format!("Sheet.{second}!Width"));
    assert_eq!(value(&mut s, 1, reader, "Width"), 3.0);
    // `Rectangle.<first>!` reads `first` by name and `ID`; `second` takes that whole name.
    set(&mut s, 1, reader, "Height", &format!("Rectangle.{first}!Height"));
    let height = value(&mut s, 1, reader, "Height");
    set(&mut s, 1, second, "Height", "9");
    rename(&mut s, second, &format!("Rectangle.{first}"));
    assert_eq!(formula(&mut s, 1, reader, "Height"), format!("Sheet.{first}!Height"));
    assert_eq!(value(&mut s, 1, reader, "Height"), height);
}

/// Links to a shape on a page are treated as formulas are. Catches a link left pointing at a name that is gone, on the same page and on another, and a web link
/// whose fragment is rewritten.
#[test]
fn a_link_to_a_renamed_shape_reads_its_id() {
    let mut s = blank_session();
    let target = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let holder = drop_shape(&mut s, "ellipse", 6.0, 2.0);
    run(&mut s, "page.add", json!({"name": "Two"}));
    let away = id_of(&run(&mut s, "shape.drop", json!({"master": "ellipse", "page": 2, "x": 3.0, "y": 3.0})));
    run(
        &mut s,
        "hyperlink.set",
        json!({"page": 1, "id": holder, "links": [{"sub_address": "Page-1/Rectangle"}, {"address": "https://example.org/", "sub_address": "Page-1/Rectangle"}]}),
    );
    run(&mut s, "hyperlink.set", json!({"page": 2, "id": away, "links": [{"sub_address": "Page-1/Rectangle"}]}));
    rename(&mut s, target, "Door");
    let near = run(&mut s, "hyperlink.list", json!({"page": 1, "id": holder}));
    let far = run(&mut s, "hyperlink.list", json!({"page": 2, "id": away}));
    let subs = |v: &Value| v["links"].as_array().unwrap().iter().map(|l| l["sub_address"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(subs(&near), [format!("Page-1/Sheet.{target}"), "Page-1/Rectangle".to_owned()], "{near}");
    assert_eq!(subs(&far), [format!("Page-1/Sheet.{target}")], "{far}");
    assert_eq!(near["links"][0]["kind"], "shape", "{near}");
    run(&mut s, "page.rename", json!({"id": 1, "name": "First"}));
    let after = run(&mut s, "hyperlink.list", json!({"page": 1, "id": holder}));
    assert_eq!(subs(&after)[0], format!("First/Sheet.{target}"), "the link still follows the page's name");
}

/// Catches a value or a field that reads the shape's own name left showing the old one.
#[test]
fn a_formula_and_a_field_that_read_the_name_show_the_new_one() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    set(&mut s, 1, id, "Height", "10-LEN(NAME())");
    assert_eq!(value(&mut s, 1, id, "Height"), 1.0);
    run(&mut s, "text.insert_field", json!({"page": 1, "id": id, "category": "object", "field": "name"}));
    rename(&mut s, id, "Door");
    assert_eq!(value(&mut s, 1, id, "Height"), 6.0);
    assert_eq!(field_texts(&s, id), ["Door"]);
}

/// Catches a rename of a shape on a locked layer.
#[test]
fn a_shape_on_a_locked_layer_keeps_its_name() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Held"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [id], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Held", "lock": true}));
    let before = snapshot(&s);
    let e = s.execute("shape.rename", &json!({"id": id, "name": "Door"})).unwrap_err();
    assert!(bad_params_msg(&e).contains("Held"), "{e}");
    assert_eq!(snapshot(&s), before);
}

/// A drawing with the style sheets `Normal` (`ID` 1) and `Mine` (`ID` 2).
fn styled() -> Session {
    let mut s = blank_session();
    s.edit("test: styles", |d| {
        for (id, name) in [(1u32, "Normal"), (2, "Mine")] {
            let style = Style { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), ..Style::default() };
            d.styles.push(Arc::new(style));
        }
        Ok(())
    })
    .unwrap();
    s
}

fn style_names(s: &Session, id: u32) -> (Option<String>, Option<String>) {
    let style = doc(s).styles.iter().find(|st| st.id == id).unwrap();
    (style.name.as_deref().map(str::to_owned), style.name_u.as_deref().map(str::to_owned))
}

/// `style.rename`. Catches a built-in style renamed, a name another style holds in any case, a `Name` written without `NameU`, and more than one step.
#[test]
fn a_persons_style_is_renamed_and_the_built_in_ones_are_not() {
    let mut s = styled();
    let steps = snapshot(&s).undo_steps;
    let answer = run(&mut s, "style.rename", json!({"id": 2, "name": " Heavy lines "}));
    assert_eq!(answer["name"], "Heavy lines");
    assert_eq!(answer["was"], "Mine");
    assert_eq!(style_names(&s, 2), (Some("Heavy lines".into()), Some("Heavy lines".into())));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Rename Style"));
    let before = snapshot(&s);
    for (id, name, words) in [
        (1, "Other", "built-in"),
        (0, "Other", "built-in"),
        (2, "normal", "normal"),
        (2, "No Style", "No Style"),
        (2, "", "1 to 255"),
        (2, "a\u{7}", "control"),
        (99, "Other", "99"),
    ] {
        let e = s.execute("style.rename", &json!({"id": id, "name": name})).unwrap_err();
        assert!(bad_params_msg(&e).contains(words), "{id} {name:?}: {e}");
        assert_eq!(snapshot(&s), before, "{id} {name:?} must change nothing");
    }
    run(&mut s, "style.rename", json!({"id": 2, "name": "Heavy lines"}));
    let after = snapshot(&s);
    assert_eq!(after.document, before.document, "the same name again changes nothing");
    assert_eq!(after.undo_steps, before.undo_steps, "and makes no step");
}

/// A formula that names a style reads it by its `NameU`: the rename leaves that name where a formula reads the style by it.
#[test]
fn a_style_a_formula_names_keeps_its_universal_name() {
    let mut s = styled();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    set(&mut s, 1, id, "Height", "Styles!Mine!LineWeight*0+2");
    run(&mut s, "style.rename", json!({"id": 2, "name": "Heavy"}));
    assert_eq!(style_names(&s, 2), (Some("Heavy".into()), Some("Mine".into())));
    assert_eq!(value(&mut s, 1, id, "Height"), 2.0);
}
