use super::*;

#[test]
fn the_places_of_a_section_are_its_header_its_flags_its_titles_its_rows_and_its_note() {
    let mut section = SectionInfo {
        name: "Geometry1".into(),
        label: "Geometry 1".into(),
        ix: Some(0),
        display: None,
        key: Some(SectionKey::new("Geometry", Some(0))),
        cells: Vec::new(),
        rows: vec![RowKey::Ix(1), RowKey::Ix(2)],
        rows_total: 5,
        unlisted: 3,
        columns: Vec::new(),
        flags: vec!["NoFill", "NoLine"],
        first_line: 0,
        lines: 2 + 2 + 2 + 1,
        can_add_rows: true,
        can_delete: true,
    };
    let slots: Vec<Option<Slot>> = (0..8).map(|o| section.at(o)).collect();
    assert_eq!(
        slots,
        [
            Some(Slot::Header),
            Some(Slot::Flag(0)),
            Some(Slot::Flag(1)),
            Some(Slot::Titles),
            Some(Slot::Row(0)),
            Some(Slot::Row(1)),
            Some(Slot::Note),
            None
        ]
    );
    section.key = None;
    section.cells = vec!["A".into(), "B".into()];
    section.lines = 3;
    assert_eq!((section.at(0), section.at(1), section.at(2), section.at(3)), (Some(Slot::Header), Some(Slot::Cell(0)), Some(Slot::Cell(1)), None));
}
