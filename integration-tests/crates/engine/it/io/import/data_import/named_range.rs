//! A named range that has the name of a worksheet is read as the named range when it is asked for as one, at import and at refresh,
//! through `Session::execute` as the control channel, the CLI and MCP call it. All values are invented.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{BOOK_ROWS, imported, with, workbook_with_names};
use crate::draw::data::shapedata::refused;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The named range `Costs`, which is `Data!A1:B3`, beside the worksheet `Costs`.
const COSTS_NAME: &str = r#"<definedName name="Costs">Data!$A$1:$B$3</definedName>"#;

/// The workbook `book.xlsx` of the sheets `Data` and `Costs` and the named range `Costs`, and the params that read it.
fn book(dir: &Dir) -> Value {
    json!({"kind": "xlsx", "path": dir.write("book.xlsx", &workbook_with_names(BOOK_ROWS, COSTS_NAME))})
}

fn rows(s: &mut Session, set: u32) -> Value {
    run(s, "data.rows", json!({"set": set}))
}

#[test]
fn a_name_that_a_worksheet_has_too_is_the_worksheet_unless_it_is_asked_for_as_a_named_range() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let sheet = imported(&mut s, with(&params, json!({"selection": "Costs"})));
    assert_eq!((&sheet["source"]["named_range"], &sheet["rows"], &sheet["columns"].as_array().map(Vec::len)), (&json!(false), &json!(1), &Some(1)));
    let named = imported(&mut s, with(&params, json!({"selection": "Costs", "named_range": true})));
    assert_eq!(
        (&named["source"]["selection"], &named["source"]["named_range"], &named["rows"], &named["columns"].as_array().map(Vec::len)),
        (&json!("Costs"), &json!(true), &json!(2), &Some(2))
    );
    assert_eq!(named["name"], json!("book Costs"));
}

#[test]
fn a_preview_says_which_of_the_two_it_read() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let sheet = run(&mut s, "data.preview", with(&params, json!({"selection": "Costs"})));
    assert_eq!((&sheet["named_range"], &sheet["row_count"]), (&json!(false), &json!(1)));
    let named = run(&mut s, "data.preview", with(&params, json!({"selection": "Costs", "named_range": true})));
    assert_eq!((&named["named_range"], &named["row_count"]), (&json!(true), &json!(2)));
}

#[test]
fn a_named_range_is_asked_for_by_its_name_and_never_stands_for_a_worksheet() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let no_name = refused(&mut s, "data.import", with(&params, json!({"selection": "Data", "named_range": true})));
    assert!(no_name.contains("no named range called \"Data\""), "{no_name}");
    let typed = refused(&mut s, "data.import", with(&params, json!({"selection": "Data!A1:B3", "named_range": true})));
    assert!(typed.contains("no named range"), "{typed}");
    let alone = refused(&mut s, "data.import", with(&params, json!({"named_range": true})));
    assert!(alone.contains("named_range"), "{alone}");
    let text = json!({"kind": "csv", "path": dir.write("a.csv", b"ID,Name\n1,Ann\n"), "selection": "a", "named_range": true});
    assert!(refused(&mut s, "data.import", text).contains("named_range"));
}

#[test]
fn a_refresh_reads_the_named_range_and_not_the_worksheet_of_the_same_name() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let set = imported(&mut s, with(&params, json!({"selection": "Costs", "named_range": true, "key": ["ID"]})));
    let id = u32::try_from(set["id"].as_u64().unwrap()).unwrap();
    let changed = BOOK_ROWS.replace("<v>Bo</v>", "<v>Bob</v>");
    dir.write("book.xlsx", &workbook_with_names(&changed, COSTS_NAME));
    let answer = run(&mut s, "data.refresh", json!({}));
    assert_eq!(answer["results"][0]["status"], json!("completed"), "{answer}");
    assert_eq!(rows(&mut s, id)["rows"][1]["values"], json!(["2", "Bob"]));
}

#[test]
fn change_data_source_takes_a_named_range_with_the_name_of_a_worksheet() {
    let dir = Dir::new();
    let mut s = blank_session();
    let params = book(&dir);
    let set = imported(&mut s, with(&params, json!({"selection": "Data", "columns": ["ID", "Name"], "key": ["ID"]})));
    let id = u32::try_from(set["id"].as_u64().unwrap()).unwrap();
    let source = with(&params, json!({"selection": "Costs", "named_range": true}));
    let answer = run(&mut s, "data.configure_refresh", json!({"set": id, "source": source}));
    assert_eq!((&answer["sets"][0]["source"]["selection"], &answer["sets"][0]["source"]["named_range"]), (&json!("Costs"), &json!(true)));
    let refreshed = run(&mut s, "data.refresh", json!({}));
    assert_eq!(refreshed["results"][0]["status"], json!("completed"), "{refreshed}");
    assert_eq!(rows(&mut s, id)["total"], json!(2), "the named range holds two data rows, the worksheet of the same name one");
}
