//! What an import of employees costs, **counted** (`diacraft_calc::work`) and never timed: the chart is settled for the import, and not for each person in it.

use crate::support::native_common::Dir;
use diacraft_engine::Session;
use serde_json::json;

/// Forty employees, five to a manager, are one edit of the page. A page is worked out a few times for an edit; a few times for each person is the work of the chart times its people.
#[test]
fn an_import_of_employees_settles_the_chart_for_the_command_and_not_for_each_person() {
    let dir = Dir::new();
    let mut table = String::from("Identifier,Reports To,Name,Title\n");
    for n in 0..40 {
        let manager = if n == 0 { String::new() } else { format!("P{}", (n - 1) / 5) };
        table.push_str(&format!("P{n},{manager},Person {n},Analyst\n"));
    }
    let path = dir.write("people.csv", table.as_bytes());
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"template": "organization_chart"})).unwrap();
    diacraft_calc::work::reset();
    let mapping = json!({"identifier": 0, "reports_to": 1, "name": 2, "title": 3, "properties": [0, 2, 3]});
    let answer = s.execute("orgchart.import", &json!({"path": path, "mapping": mapping})).unwrap();
    let commits = diacraft_calc::work::commits();
    assert_eq!((&answer["positions"], &answer["links"]), (&json!(40), &json!(39)));
    assert!(commits <= 20, "the page was settled {commits} times for 40 employees");
}
