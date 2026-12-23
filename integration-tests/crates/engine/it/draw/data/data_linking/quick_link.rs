//! The link of Quick Import, `data.import` with `quick_link`: the import, the links, the fields and the
//! graphics are one undo step, Quick Link, when a shape was linked, and the import keeps its own step when none was. Through `Session::execute` as the control channel, the CLI and MCP call it.
//! All values are invented.

use base64::Engine as _;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{linked_to, rect, steps, undo_name, value};
use crate::draw::data::shapedata::refused;
use crate::{blank_session, run};

/// Items: the key Label and the people Owner and Count.
const ITEMS: &str = "Label,Owner,Count\nA-1,Ann,21\nA-2,Bo,42\nA-3,Cy,63\n";

/// Rectangles in a line, each with the text given.
fn shapes_saying(s: &mut Session, texts: &[&str]) -> Vec<u32> {
    let mut ids = Vec::new();
    for (n, text) in texts.iter().enumerate() {
        let id = rect(s, 1.5 + f64::from(u32::try_from(n).unwrap()) * 2.5);
        run(s, "shape.set_text", json!({"id": id, "text": text}));
        ids.push(id);
    }
    ids
}

/// The call that imports `csv` as Items.csv and links by quick link, with `more` added.
fn quick(csv: &str, more: Json) -> Json {
    let mut params = json!({"kind": "csv", "bytes": base64::engine::general_purpose::STANDARD.encode(csv), "path": "Items.csv", "quick_link": true});
    for (key, value) in more.as_object().into_iter().flatten() {
        params[key] = value.clone();
    }
    params
}

fn sorted(list: &Json) -> Vec<u64> {
    let mut found: Vec<u64> = list.as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    found.sort_unstable();
    found
}

fn data_sets(s: &mut Session) -> usize {
    run(s, "data.sets", json!({}))["sets"].as_array().unwrap().len()
}

fn definitions(s: &mut Session) -> Vec<Json> {
    run(s, "data_graphic.list", json!({"page": 1}))["definitions"].as_array().unwrap().clone()
}

/// The name of the data graphic of the drawing that shape `shape` has.
fn definition_of(s: &mut Session, shape: u32) -> Option<String> {
    let listed = run(s, "data_graphic.list", json!({"page": 1}));
    listed["shapes"].as_array().unwrap().iter().find(|h| h["shape"] == json!(shape)).and_then(|h| h["definition"].as_str().map(str::to_owned))
}

/// Items over the rectangles A-1, A-2 and B-9.
#[test]
fn a_quick_import_links_what_it_can_in_one_step_called_quick_link() {
    let mut s = blank_session();
    let ids = shapes_saying(&mut s, &["A-1", "A-2", "B-9"]);
    let before = steps(&s);
    let answer = run(&mut s, "data.import", quick(ITEMS, json!({})));
    let set = u32::try_from(answer["set"].as_u64().unwrap()).unwrap();
    let said = &answer["quick"];
    assert_eq!(said["column"], json!("Label"), "{answer}");
    assert_eq!(said["linked"], json!([{"shape": ids[0], "row": 1}, {"shape": ids[1], "row": 2}]), "{answer}");
    assert_eq!(sorted(&said["graphics"]), [u64::from(ids[0]), u64::from(ids[1])], "{answer}");
    assert_eq!(
        (steps(&s), undo_name(&s).as_deref()),
        (before + 1, Some("Quick Link")),
        "one step for the import, the links, the fields and the graphics"
    );

    // The fields Label, Owner and Count on A and B; row 3 and C are untouched.
    assert_eq!(value(&s, ids[0], "_VisDM_Owner").as_deref(), Some("Ann"));
    assert_eq!(value(&s, ids[1], "_VisDM_Count").as_deref(), Some("42"));
    assert_eq!(value(&s, ids[2], "_VisDM_Owner"), None, "C is as it was");
    assert!(linked_to(&mut s, set, 3).is_empty(), "row 3 is nobody's");
    // One data graphic, Data - Items, of Flags on Owner (Ann, Bo and Cy) and a Progress bar on Count from 0 to 63.
    let made = definitions(&mut s);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["name"], json!("Data - Items"));
    let items = made[0]["items"].as_array().unwrap();
    let said: Vec<[&str; 3]> = items.iter().map(|i| ["type", "style", "field"].map(|key| i[key].as_str().unwrap())).collect();
    assert_eq!(said, [["icon_set", "Flags", "{Owner}"], ["data_bar", "Progress bar", "{Count}"]], "{made:?}");
    for (rule, owner) in items[0]["rules"].as_array().unwrap().iter().zip(["Ann", "Bo", "Cy"]) {
        assert!(rule["operands"][0].to_string().contains(owner), "{rule} is for {owner}");
    }
    assert_eq!((items[1]["details"]["Minimum Value"].as_str(), items[1]["details"]["Maximum Value"].as_str()), (Some("0"), Some("63")));
    assert_eq!(
        (definition_of(&mut s, ids[0]).as_deref(), definition_of(&mut s, ids[1]).as_deref(), definition_of(&mut s, ids[2])),
        (Some("Data - Items"), Some("Data - Items"), None)
    );

    // Undo takes the data set, the links, the fields and the graphics away; Redo gives them back.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((data_sets(&mut s), definitions(&mut s).len(), value(&s, ids[0], "_VisDM_Owner")), (0, 0, None));
    assert_eq!(steps(&s), before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!((data_sets(&mut s), definitions(&mut s).len(), linked_to(&mut s, set, 1)), (1, 1, vec![ids[0]]));
}

/// An import that links nothing keeps the import's own step.
#[test]
fn a_quick_import_that_links_nothing_keeps_the_imports_own_step() {
    let mut s = blank_session();
    shapes_saying(&mut s, &["Nobody", "B-9"]);
    let before = steps(&s);
    let answer = run(&mut s, "data.import", quick(ITEMS, json!({})));
    assert_eq!(answer["quick"], json!({"page": 1, "column": null, "linked": [], "graphics": []}), "{answer}");
    assert_eq!((steps(&s), undo_name(&s).as_deref()), (before + 1, Some("Link Data to Shapes")));
    assert!(definitions(&mut s).is_empty());

    // The same on a page with no shape at all, and with no `quick_link`: no `quick` in the answer.
    let mut s = blank_session();
    let answer = run(&mut s, "data.import", quick(ITEMS, json!({})));
    assert_eq!(answer["quick"]["column"], json!(null), "{answer}");
    let answer = run(&mut s, "data.import", json!({"kind": "csv", "bytes": base64::engine::general_purpose::STANDARD.encode(ITEMS)}));
    assert!(answer.get("quick").is_none(), "{answer}");
}

/// The texts are compared without letter case and without blanks at the end, and the first column from the left in which a value is a shape's text links.
#[test]
fn the_first_column_from_the_left_with_a_shapes_text_links_without_regard_to_case_or_end_blanks() {
    let mut s = blank_session();
    let ids = shapes_saying(&mut s, &["a-1 ", "A-2"]);
    let answer = run(&mut s, "data.import", quick(ITEMS, json!({})));
    assert_eq!(answer["quick"]["linked"], json!([{"shape": ids[0], "row": 1}, {"shape": ids[1], "row": 2}]), "{answer}");

    let mut s = blank_session();
    let ids = shapes_saying(&mut s, &["2", "bo"]);
    let answer = run(&mut s, "data.import", quick("ID,Name\n1,Ann\n2,Bo\n", json!({})));
    assert_eq!(answer["quick"]["column"], json!("ID"), "the column on the left wins: {answer}");
    assert_eq!(answer["quick"]["linked"], json!([{"shape": ids[0], "row": 2}]), "{answer}");
}

/// `page` names the page quick_link looks at, and goes with it only.
#[test]
fn page_goes_with_quick_link_and_names_a_page_of_the_drawing() {
    let mut s = blank_session();
    for (more, words) in [(json!({"quick_link": false, "page": 1}), "goes with `quick_link`"), (json!({"page": 9}), "no page 9")] {
        let why = refused(&mut s, "data.import", quick(ITEMS, more.clone()));
        assert!(why.contains(words), "{more}: {why}");
    }
    assert_eq!(data_sets(&mut s), 0, "a refusal imports nothing");
    let answer = run(&mut s, "data.import", quick(ITEMS, json!({"page": 1})));
    assert_eq!(answer["quick"]["page"], json!(1), "{answer}");
}
