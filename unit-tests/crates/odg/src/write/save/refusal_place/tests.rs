use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Value};

use super::{HATCH, HIDDEN, NO_LINE, OUTLINE_ROWS, PICTURE_GROUP, PLACELESS, RUN_FORMULA, STYLE_FORMULA};
use crate::write::WriteError;

/// A sheet whose second `Geometry` section is not shown and has no line, and whose second `Character` row holds a formula with no value.
fn sheet() -> Sheet {
    let flag = |value: f64| Cell::constant(Value::from_number(value).unwrap());
    let drawn = Section::new("Geometry", Some(0));
    let mut hidden = Section::new("Geometry", Some(1));
    hidden.cells.insert(CellName::new("NoLine"), flag(1.0));
    let mut characters = Section::new("Character", None);
    characters.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    let mut row = Row { ix: Some(1), ..Row::default() };
    row.cells.insert(CellName::new("Color"), Cell::with_formula("THEMEVAL()", None));
    characters.rows.push(Arc::new(row));
    Sheet { sections: vec![Arc::new(drawn), Arc::new(hidden), Arc::new(characters)], ..Sheet::default() }
}

fn placed(what: &'static str) -> WriteError {
    WriteError::Unsupported(what).on_shape(1, 7, &sheet())
}

#[test]
fn each_refusal_that_names_no_place_gets_the_page_and_the_shape() {
    for what in PLACELESS {
        let said = placed(what).to_string();
        assert!(said.contains(what) && said.contains("; it is shape 7 on page 2"), "{said}");
        assert_eq!(placed(what).class(), WriteError::Unsupported(what).class());
    }
}

#[test]
fn a_refusal_names_the_cell_it_is_about_where_there_is_one() {
    for (what, cell) in [(NO_LINE, "Geometry2.NoLine"), (HIDDEN, "Geometry2.NoLine"), (HATCH, "FillPattern"), (RUN_FORMULA, "Char.Color[2]")] {
        let said = placed(what).to_string();
        assert!(said.ends_with(&format!("shape 7 on page 2, cell {cell}")), "{said}");
    }
    for what in [OUTLINE_ROWS, PICTURE_GROUP, STYLE_FORMULA] {
        let said = placed(what).to_string();
        assert!(said.ends_with("shape 7 on page 2"), "{said}");
    }
}

#[test]
fn any_other_error_stays_as_it_is() {
    let other = WriteError::Unsupported("a page with no height");
    assert_eq!(other.clone().on_shape(0, 1, &Sheet::default()), other);
    let limit = WriteError::Limit { what: "bytes copied", max: 1 };
    assert_eq!(limit.clone().on_shape(0, 1, &Sheet::default()), limit);
}
