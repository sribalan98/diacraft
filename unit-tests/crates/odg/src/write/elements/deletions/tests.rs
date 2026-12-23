//! What a section that deletes rows draws, and that it says so.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Row, Section};

use super::{rows_left, says_a_deletion};

fn section(deleted: &[bool]) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    for (ix, del) in (1..).zip(deleted) {
        section.rows.push(Arc::new(Row { ix: Some(ix), del: *del, ..Row::default() }));
    }
    section
}

#[test]
fn a_section_without_a_deletion_is_drawn_as_it_is() {
    let whole = section(&[false, false]);
    assert!(!says_a_deletion(&whole));
    assert!(matches!(rows_left(&whole), Cow::Borrowed(same) if std::ptr::eq(same, &whole)));
    assert!(!says_a_deletion(&section(&[])));
}

#[test]
fn a_deleted_row_is_said_and_not_drawn() {
    let some = section(&[false, true, false, true]);
    assert!(says_a_deletion(&some));
    assert_eq!(rows_left(&some).rows.iter().map(|row| row.ix).collect::<Vec<_>>(), [Some(1), Some(3)]);
    assert!(rows_left(&section(&[true])).rows.is_empty());
}

#[test]
fn a_deleted_section_is_said() {
    let mut gone = section(&[]);
    gone.del = true;
    assert!(says_a_deletion(&gone));
}
