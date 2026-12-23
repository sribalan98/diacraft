//! The check after a save and the data sets of a drawing: it compares their names, columns, rows and the links of rows to shapes, and tells what does not come back.

use std::sync::Arc;

use base64::Engine as _;
use diacraft_doc::Document;
use diacraft_doc::data_sets::{DataSet, DataSetParts, DataSets, Row};
use diacraft_engine::Session;
use diacraft_engine::check;
use serde_json::json;

use crate::io::check::save_check_misses::named;
use crate::support::native_common::opened;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// A drawing with two data sets, one of them linked to shapes, saved in each format that holds them: the check of the save finds no difference.
#[test]
fn a_save_of_two_data_sets_and_their_links_is_saved_with_no_difference_counted() {
    for name in ["a.diacraft", "a.vsdx", "a.vsdm", "a.odg", "a.otg"] {
        let dir = Dir::new();
        let mut s = drawing_for(name, &dir);
        let saved = run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert_eq!(saved["checked"]["done"], true, "{name}: {}", saved["checked"]);
        assert_eq!(named(&saved), Vec::<String>::new(), "{name}: {}", saved["checked"]);
    }
}

/// A column that the file read back does not hold is told, in the class of the data sets.
#[test]
fn a_column_of_a_data_set_that_does_not_come_back_is_told() {
    for name in ["a.diacraft", "a.vsdx", "a.odg"] {
        let dir = Dir::new();
        let mut s = drawing_for(name, &dir);
        let saved = check::seams::with_tamper(without_a_column, || run(&mut s, "file.save_as", json!({ "path": dir.path(name) })));
        assert_eq!(named(&saved), vec!["data-sets".to_owned()], "{name}: {}", saved["checked"]);
    }
}

/// The drawing to save as `name`. A `.diacraft` is checked for a drawing of another format, so for one the drawing comes by way of a `.vsdx`.
fn drawing_for(name: &str, dir: &Dir) -> Session {
    let mut s = with_data_sets();
    if name.ends_with(".diacraft") {
        run(&mut s, "file.save_as", json!({ "path": dir.path("from.vsdx") }));
        return opened(&dir.path("from.vsdx"));
    }
    s
}

/// Three rectangles, a data set of items linked to two of them, and a data set of people that is linked to none.
fn with_data_sets() -> Session {
    let mut s = blank_session();
    for (n, text) in ["A-1", "A-2", "B-9"].iter().enumerate() {
        let x = 1.0 + f64::from(u32::try_from(n).unwrap()) * 2.0;
        let drawn = run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[x, 3.0], [x + 1.5, 4.0]] }));
        run(&mut s, "shape.set_text", json!({ "id": drawn["id"], "text": text }));
    }
    let import = |s: &mut Session, csv: &str, path: &str, quick: bool| {
        let bytes = base64::engine::general_purpose::STANDARD.encode(csv);
        run(s, "data.import", json!({ "kind": "csv", "bytes": bytes, "path": path, "quick_link": quick }));
    };
    import(&mut s, "Label,Owner,Count\nA-1,Ann,21\nA-2,Bo,42\nA-3,Cy,63\n", "Items.csv", true);
    import(&mut s, "ID,Name\n1,Ann\n2,Bo\n", "People.csv", false);
    s
}

/// The drawing read back without the last column of its first data set, and without the values under it.
fn without_a_column(doc: &mut Document) {
    let sets = &doc.data_sets;
    let rebuilt = sets
        .iter()
        .enumerate()
        .map(|(at, set)| {
            let mut columns = set.columns().to_vec();
            let mut rows: Vec<Row> = set.rows().iter().map(|row| (**row).clone()).collect();
            if at == 0 {
                columns.pop();
                for row in &mut rows {
                    let mut values = std::mem::take(&mut row.values).into_vec();
                    values.pop();
                    row.values = values.into_boxed_slice();
                }
            }
            DataSet::new(DataSetParts {
                id: set.id(),
                name: Arc::from(set.name()),
                source: set.source().cloned(),
                columns,
                rows,
                next_row_id: set.next_row_id(),
                key: set.key().clone(),
                links: set.links().collect(),
                conflicts: set.conflicts().to_vec(),
                settings: set.settings().clone(),
                read_only: set.read_only(),
                file: set.file_record().cloned(),
            })
            .unwrap()
        })
        .collect();
    doc.data_sets = Arc::new(DataSets::from_parts(rebuilt, sets.next_id(), sets.window().clone()).unwrap());
}
