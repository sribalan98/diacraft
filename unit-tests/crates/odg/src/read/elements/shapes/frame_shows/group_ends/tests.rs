use diacraft_doc::{Cell, CellName, Cells, Sheet};

use super::{put, take};
use crate::ext::docfile::GroupEntry;
use crate::ext::payload::Glue;
use crate::limits::Limits;
use crate::read::Reader;
use crate::write::elements::groups::{KeptEnds, KeptFrame};

fn cell(formula: Option<&str>, value: f64) -> Cell {
    Cell::read(formula, Some(&value.to_string()), Some("IN"), None, &mut 1_000)
}

/// The sheet of a group `size` large whose pin is its middle and is at `pin` on the page.
fn group(pin: (f64, f64), size: (f64, f64)) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, v) in [("PinX", pin.0), ("PinY", pin.1), ("Width", size.0), ("Height", size.1), ("LocPinX", size.0 / 2.0), ("LocPinY", size.1 / 2.0)] {
        sheet.cells.insert(CellName::new(name), cell(None, v));
    }
    sheet
}

/// The entry of a line from (1, 1) to (3, 1) that is a group 2 by 1, its middle at (2, 1): the begin and the end are formulas, and the end is glued to shape 7.
fn entry() -> GroupEntry {
    let mut cells = Cells::default();
    for (name, formula, v) in [
        ("BeginX", None, 1.0),
        ("BeginY", None, 1.0),
        ("EndX", Some("PAR(PNT(Sheet.7!Connections.X1,Sheet.7!Connections.Y1))"), 3.0),
        ("EndY", Some("PAR(PNT(Sheet.7!Connections.X1,Sheet.7!Connections.Y1))"), 1.0),
    ] {
        cells.insert(CellName::new(name), cell(formula, v));
    }
    GroupEntry {
        id: None,
        given: None,
        master: None,
        master_shape: None,
        no_words: false,
        cells,
        sections: Vec::new(),
        gone: Vec::new(),
        item: None,
        entry: true,
        frame: Some(KeptFrame { members: (0.0, 0.0, 2.0, 1.0), size: (2.0, 1.0), pin: (1.0, 0.5), turn: None, own_turn: None }),
        sides: None,
        ends: Some(KeptEnds { begin: (0.0, 0.5), end: (2.0, 0.5) }),
        connects: vec![Glue {
            begin: false,
            to_sheet: 7,
            to_part: Some(100),
            from_part: Some(12),
            to_cell: "Connections.X1".to_owned(),
            at: (3_000_000, 1_000_000),
        }],
        markers: Vec::new(),
    }
}

/// The values of the four cells of the ends, and whether each has a formula.
fn ends(sheet: &Sheet) -> [(f64, bool); 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|name| {
        let cell = sheet.cell(name).unwrap_or_else(|| panic!("a cell {name}"));
        (cell.value.as_ref().and_then(diacraft_doc::Value::number).unwrap(), cell.formula.text().is_some())
    })
}

/// A group that stands where it was written has the cells of its ends as the entry holds them, each formula with them, and its glue; nothing is warned of.
#[test]
fn a_group_where_it_was_written_has_its_ends_and_its_glue_as_the_entry_holds_them() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let (mut entry, mut sheet) = (entry(), group((2.0, 1.0), (2.0, 1.0)));
    let (cells, glue) = take(&mut entry, &sheet).expect("the entry holds ends");
    assert_eq!(glue.len(), 1);
    assert!(entry.cells.get("EndX").is_none(), "the cells are the ends' now, and are put once");
    put(&mut r, &mut sheet, cells).unwrap();
    assert_eq!(ends(&sheet), [(1.0, false), (1.0, false), (3.0, true), (1.0, true)]);
    assert_eq!(r.report.warned("diacraft_group_ends_moved"), 0);
    assert_eq!(r.report.carry.stale, 0);
}

/// Another program moved the group: the ends go with it, the end that was glued is glued no more and has no formula, and the read says so once for the group.
#[test]
fn a_group_another_program_moved_takes_its_ends_along_without_glue_or_formulas() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let (mut entry, mut sheet) = (entry(), group((7.0, 2.0), (2.0, 1.0)));
    let (cells, glue) = take(&mut entry, &sheet).expect("the entry holds ends");
    assert!(glue.is_empty(), "{glue:?}");
    put(&mut r, &mut sheet, cells).unwrap();
    assert_eq!(ends(&sheet), [(6.0, false), (2.0, false), (8.0, false), (2.0, false)]);
    assert_eq!(r.report.warned("diacraft_group_ends_moved"), 1);
    assert_eq!(r.report.carry.stale, 1);
}

/// Another program moved a member of the group away, so that the group is read as the box of its members: the ends are as far from the middle of that box as they were from the middle of the members.
#[test]
fn a_group_whose_members_another_program_moved_apart_keeps_its_ends_beside_their_middle() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let (mut entry, mut sheet) = (entry(), group((3.0, 1.0), (4.0, 1.0)));
    let (cells, glue) = take(&mut entry, &sheet).expect("the entry holds ends");
    assert!(glue.is_empty(), "{glue:?}");
    put(&mut r, &mut sheet, cells).unwrap();
    assert_eq!(ends(&sheet), [(2.0, false), (1.0, false), (4.0, false), (1.0, false)]);
    assert_eq!(r.report.warned("diacraft_group_ends_moved"), 1);
}

/// An entry that does not say where its ends are in the group's frame (another program or a person took the attribute out) gives its cells as they are, and glues nothing. One that holds no
/// cell of an end gives none.
#[test]
fn an_entry_without_the_places_of_its_ends_gives_its_cells_and_no_glue() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let (mut bare, mut sheet) = (GroupEntry { ends: None, ..entry() }, group((2.0, 1.0), (2.0, 1.0)));
    let (cells, glue) = take(&mut bare, &sheet).expect("the entry holds ends");
    assert!(glue.is_empty(), "{glue:?}");
    put(&mut r, &mut sheet, cells).unwrap();
    assert_eq!(ends(&sheet), [(1.0, false), (1.0, false), (3.0, false), (1.0, false)]);
    let mut none = GroupEntry { cells: Cells::default(), ..entry() };
    assert!(take(&mut none, &sheet).is_none());
}
