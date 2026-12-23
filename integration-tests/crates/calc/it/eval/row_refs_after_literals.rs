//! A degrees-minutes literal's minute mark is not the opening quote of a quoted name: row references after it are found and renumbered.

use diacraft_calc::row_refs::{CONNECTIONS, RowName, RowTarget, find, renumber};

fn found(text: &str) -> Vec<(Option<u32>, RowName, String)> {
    let mut budget = 10_000_000;
    let refs = find(text, CONNECTIONS, &mut budget).unwrap();
    refs.into_iter().map(|r| (r.sheet, r.row, r.cell)).collect()
}

fn renumbered(text: &str, of: RowTarget, map: &dyn Fn(&RowName) -> Option<RowName>) -> Option<String> {
    let mut budget = 10_000_000;
    renumber(text, CONNECTIONS, of, map, &mut budget).unwrap()
}

#[test]
fn a_row_reference_after_a_degrees_literal_is_found() {
    assert_eq!(found("10°15'+Sheet.5!Connections.X1"), [(Some(5), RowName::Number(1), "X".to_owned())]);
    assert_eq!(found("10.25°15'+Connections.DirY[7]"), [(None, RowName::Number(7), "DirY".to_owned())]);
    // The minute mark does not hide a quoted name that follows it either.
    assert_eq!(found("10°15'&'Connections.X9'+Connections.Row_3.X"), [(None, RowName::Name("Row_3".into()), "X".to_owned())]);
    assert_eq!(found("10°15'30\"+Sheet.5!Connections.X1"), [(Some(5), RowName::Number(1), "X".to_owned())]);
    assert_eq!(found("10.25°15'30\"+Connections.DirY[7]"), [(None, RowName::Number(7), "DirY".to_owned())]);
    assert_eq!(found("10°15'30\"&'Connections.X9'+Connections.Row_3.X"), [(None, RowName::Name("Row_3".into()), "X".to_owned())]);
}

#[test]
fn a_row_reference_after_a_degrees_literal_is_renumbered() {
    let up = |row: &RowName| match row {
        RowName::Number(n) => Some(RowName::Number(n + 1)),
        _ => None,
    };
    assert_eq!(renumbered("10°15'+Sheet.5!Connections.X1", RowTarget::of_sheet(5), &up).as_deref(), Some("10°15'+Sheet.5!Connections.X2"));
    assert_eq!(renumbered("10°15'30\"+Sheet.5!Connections.X1", RowTarget::of_sheet(5), &up).as_deref(), Some("10°15'30\"+Sheet.5!Connections.X2"));
}

#[test]
fn a_row_reference_after_a_degrees_literal_that_follows_a_word_operator_is_found_and_renumbered() {
    // `_GT_` needs no blank after it, so the minute and seconds marks of the literal that follows open no quoted name and no string.
    assert_eq!(found("IF(Angle _GT_10°15',1,2)+Sheet.5!Connections.X1"), [(Some(5), RowName::Number(1), "X".to_owned())]);
    assert_eq!(found("IF(Angle _ne_10°15'30\",1,2)+Connections.DirY[7]"), [(None, RowName::Number(7), "DirY".to_owned())]);
    let up = |row: &RowName| match row {
        RowName::Number(n) => Some(RowName::Number(n + 1)),
        _ => None,
    };
    assert_eq!(
        renumbered("IF(Angle _LE_10°15',1,2)+Sheet.5!Connections.X1", RowTarget::of_sheet(5), &up).as_deref(),
        Some("IF(Angle _LE_10°15',1,2)+Sheet.5!Connections.X2")
    );
}
