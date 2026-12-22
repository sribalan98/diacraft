use super::*;
use crate::draw::shapedata::Kind;

fn field(row: &str, kind: Kind, value: &str) -> Field {
    Field {
        row: row.to_owned(),
        label: row.to_owned(),
        kind,
        known: true,
        type_code: Some(i64::from(kind.code())),
        format: String::new(),
        value: value.to_owned(),
        unit: None,
        formula: None,
        shown: String::new(),
        prompt: String::new(),
        sort_key: String::new(),
        invisible: false,
        ask: false,
        lang_id: None,
        calendar: None,
        items: Vec::new(),
    }
}

#[test]
fn the_notes_of_a_change_are_the_same_in_each_run() {
    const FIELDS: usize = 30;
    let rows: Vec<String> = (1..=FIELDS).map(|n| format!("Property{n}")).collect();
    let current: Vec<Field> = rows.iter().map(|row| field(row, Kind::String, "")).collect();
    let change = Change {
        pairs: Vec::new(),
        gained: rows
            .iter()
            .map(|row| Given {
                set: "Set".to_owned(),
                row: row.clone(),
                name: row.clone(),
                label: row.clone(),
                field: field(row, Kind::Number, "not a number"),
            })
            .collect(),
    };
    let mut first: Option<Vec<String>> = None;
    for run in 0..10 {
        let mut over = HashMap::new();
        for (place, row) in rows.iter().enumerate() {
            over.insert(row.clone(), place);
        }
        let added = Places { of: vec![None; FIELDS], over };
        let mut notes = Vec::new();
        let specs = specs_for(&change, &current, &[], &added, Vec::new(), &mut notes);
        assert_eq!(specs.len(), FIELDS, "run {run}");
        assert_eq!(notes.len(), 20, "run {run}");
        match &first {
            Some(first) => assert_eq!(&notes, first, "run {run}"),
            None => first = Some(notes),
        }
    }
}
