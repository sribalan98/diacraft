use serde_json::json;

use super::*;

#[test]
fn a_name_two_sheets_keep_is_told_apart_by_its_sheet() {
    let answer = json!({"choices": [
        {"kind": "worksheet", "name": "A", "sheet": "A", "scope": null},
        {"kind": "named_range", "name": "Total", "sheet": "A", "scope": "A"},
        {"kind": "named_range", "name": "total", "sheet": "B", "scope": "B"},
        {"kind": "named_range", "name": "Prices", "sheet": "A", "scope": null},
    ]});
    let selections: Vec<String> = Preview::of(&answer).choices.into_iter().map(|c| c.selection).collect();
    assert_eq!(selections, ["A", "A!Total", "B!total", "Prices"]);
}
