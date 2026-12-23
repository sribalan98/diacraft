use super::*;

fn cover(from: usize, to: usize, held: bool) -> Cover {
    Cover { from, to, tags: Tags { open: format!("<a{from}>"), close: format!("</a{from}>") }, raw: false, held, inside: Default::default() }
}

fn places(covers: &[Cover]) -> Vec<(usize, usize)> {
    covers.iter().map(|c| (c.from, c.to)).collect()
}

#[test]
fn the_stretches_a_span_overlaps_are_found_by_two_searches() {
    // (start, end, row): 0..2, 2..5, 5..6, 6..10, tiling the paragraph.
    let stretches = [(0usize, 2usize, 0u32), (2, 5, 1), (5, 6, 2), (6, 10, 3)];
    assert_eq!(overlapping(&stretches, 0, 10), 0..4);
    assert_eq!(overlapping(&stretches, 2, 5), 1..2, "a span that is a stretch is that stretch alone");
    assert_eq!(overlapping(&stretches, 1, 3), 0..2, "a span over two stretches' edge");
    assert_eq!(overlapping(&stretches, 5, 6), 2..3);
    assert_eq!(overlapping(&stretches, 4, 7), 1..4);
    assert_eq!(overlapping(&stretches, 10, 12), 4..4, "past the last stretch: none");
    assert_eq!(overlapping(&stretches, 3, 3), 0..0, "a span of no character overlaps nothing");
    assert_eq!(overlapping(&[], 0, 5), 0..0);
    // Nothing past the stretches, whatever the numbers.
    let all = overlapping(&stretches, 0, usize::MAX);
    assert_eq!(all, 0..4);
    assert!(overlapping(&stretches, usize::MAX, usize::MAX).end <= stretches.len());
}

#[test]
fn covers_that_nest_or_follow_one_another_are_all_kept() {
    let mut covers = vec![cover(0, 10, true), cover(2, 4, true), cover(2, 4, false), cover(10, 12, true), cover(5, 5, true)];
    assert_eq!(drop_crossing(&mut covers, 1000), 0);
    assert_eq!(places(&covers), [(0, 10), (2, 4), (2, 4), (5, 5), (10, 12)]);
}

#[test]
fn a_held_cover_that_crosses_another_is_left_out_and_counted_and_a_run_of_the_rows_is_never() {
    // Two held ones cross: the later goes. A held one that crosses a run of the model's own rows goes, whichever of the two starts first.
    let mut covers = vec![cover(0, 5, true), cover(3, 8, true)];
    assert_eq!(drop_crossing(&mut covers, 1000), 1);
    assert_eq!(places(&covers), [(0, 5)]);
    let mut covers = vec![cover(0, 5, true), cover(3, 8, false)];
    assert_eq!(drop_crossing(&mut covers, 1000), 1);
    assert_eq!(places(&covers), [(3, 8)]);
    let mut covers = vec![cover(0, 5, false), cover(3, 8, true)];
    assert_eq!(drop_crossing(&mut covers, 1000), 1);
    assert_eq!(places(&covers), [(0, 5)]);
    // Many held covers that each cross the next: one of every run of them stays, and the work is one sweep.
    let mut covers: Vec<Cover> = (0..1000).map(|i| cover(i, i + 500, true)).collect();
    assert_eq!(drop_crossing(&mut covers, 1000), 998);
    assert_eq!(places(&covers), [(0, 500), (500, 1000)]);
}

#[test]
fn a_held_cover_nested_deeper_than_the_depth_the_part_may_have_is_left_out() {
    // Ten covers nested, one inside the next: a depth of 4 keeps the four outermost and leaves out the other six; a model run (not held) inside them is kept.
    let mut covers: Vec<Cover> = (0..10).map(|i| cover(i, 20 - i, true)).collect();
    covers.push(cover(9, 11, false));
    assert_eq!(drop_crossing(&mut covers, 4), 6);
    assert_eq!(places(&covers), [(0, 20), (1, 19), (2, 18), (3, 17), (9, 11)]);
    // At the depth exactly, none is left out.
    let mut covers: Vec<Cover> = (0..4).map(|i| cover(i, 20 - i, true)).collect();
    assert_eq!(drop_crossing(&mut covers, 4), 0);
}

fn field_row(ix: u32, formula: &str, shown: &str, others: &[(&str, &str)]) -> Row {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    row.cells.insert(diacraft_doc::CellName::new("Value"), diacraft_doc::Cell::read(Some(formula), Some(shown), None, None, &mut 1_000));
    for (name, value) in others {
        row.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(value)));
    }
    row
}

#[test]
fn a_field_finds_its_row_by_the_index_and_is_whole_only_when_the_row_says_what_the_paragraph_shows() {
    let row = field_row(3, "PAGENUMBER()", "7", &[]);
    let mut rows: HashMap<u32, &Row> = HashMap::new();
    rows.insert(3, &row);
    assert_eq!(field_kind(&rows, 3, "7"), Some(FieldKind { local: "page-number", whole: true }));
    // Another shown text is the same field, and the file does not say the whole row.
    assert_eq!(field_kind(&rows, 3, "8"), Some(FieldKind { local: "page-number", whole: false }), "another shown text");
    assert_eq!(field_kind(&rows, 4, "7"), None, "no such row");
}

/// The rows of a VSDX file hold a `Type` and a `Format`, and are fields all the same.
#[test]
fn a_row_that_holds_a_type_and_a_format_is_the_element_of_its_formula_and_not_whole() {
    let rows_of = |rows: &[Row]| -> Vec<Option<FieldKind>> {
        let by_ix: HashMap<u32, &Row> = rows.iter().filter_map(|r| r.ix.map(|ix| (ix, r))).collect();
        (0..).take(rows.len()).map(|ix| field_kind(&by_ix, ix, "5")).collect()
    };
    let got = rows_of(&[
        field_row(0, "PAGENUMBER()", "5", &[("Type", "2"), ("Format", "esc(0)")]),
        field_row(1, "PAGECOUNT()", "5", &[("Format", "esc(0)")]),
        field_row(2, "FILENAME()", "5", &[("Type", "0")]),
        field_row(3, "NOW()", "5", &[("Type", "5"), ("Format", "{<211>}")]),
        field_row(4, "now()", "5", &[("Type", "5"), ("Format", "h:mm tt")]),
        field_row(5, "PAGENAME()", "5", &[("Type", "0"), ("Format", "@")]),
        field_row(6, "Prop.Row_1", "5", &[]),
    ]);
    let kind = |local, whole| Some(FieldKind { local, whole });
    assert_eq!(
        got,
        [kind("page-number", false), kind("page-count", false), kind("file-name", false), kind("date", false), kind("time", false), None, None]
    );
}

#[test]
fn a_picture_with_a_clock_and_no_date_is_a_time() {
    for time in ["h:mm", "h:mm tt", "HH:mm", "HH:mm:ss", "h:mm AM/PM", "h:mm am/pm", "h:mm A/P", "hh 'o''clock'", "h \\d"] {
        assert!(picture_is_clock(time), "{time}");
    }
    // (`h \d` holds a day only as literal text; `'h'` holds an hour only as literal text.)
    for other in ["{<211>}", "M/d/yyyy h:mm am/pm", "yyyy-MM-dd", "dddd, MMMM dd, yyyy", "esc(0)", "@", "", "m", "'h'"] {
        assert!(!picture_is_clock(other), "{other}");
    }
}

/// A date that a `NOW()` row states is a field whatever the paragraph shows.
#[test]
fn a_date_row_is_a_field_of_what_it_states_and_not_of_what_it_shows() {
    let row = |formula: &str, value: &str, unit: &str| {
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(diacraft_doc::CellName::new("Value"), diacraft_doc::Cell::read(Some(formula), Some(value), Some(unit), None, &mut 1_000));
        row
    };
    let dated = row("NOW()", "2026-03-04T00:00:00", "DATE");
    assert_eq!(stated_date(&dated), Some("2026-03-04T00:00:00"));
    let rows = HashMap::from([(0, &dated)]);
    assert_eq!(field_kind(&rows, 0, "4 March 2026"), Some(FieldKind { local: "date", whole: true }));
    // Another formula, another unit, or a value that is not the form a date cell holds: no date is stated.
    for (other, local) in [
        (row("PAGENUMBER()", "2026-03-04T00:00:00", "DATE"), "page-number"),
        (row("NOW()", "2026-03-04T00:00:00", "STR"), "date"),
        (row("NOW()", "2026-03-04", "DATE"), "date"),
    ] {
        assert_eq!(stated_date(&other), None);
        assert_eq!(field_kind(&HashMap::from([(0, &other)]), 0, "4 March 2026"), Some(FieldKind { local, whole: false }));
    }
}

/// The file's element of a date or a time field states the row's date: as the file had it when it says that date, else with the date written.
#[test]
fn a_held_element_states_the_rows_date() {
    let held = |name: &str, attrs: &[(&str, &str)]| RawElement {
        name: Arc::from(name),
        attrs: RawAttrs::from_pairs(attrs.iter().copied()),
        children: Vec::new(),
    };
    let scopes = Scopes::default();
    let same = held("text:date", &[("xmlns:text", TEXT_URI), ("text:date-value", "2026-03-04+01:00"), ("style:data-style-name", "N1")]);
    assert!(matches!(stating(&same, "2026-03-04T00:00:00", "text", &scopes), Cow::Borrowed(_)));
    let other = held("t:date", &[("xmlns:t", TEXT_URI), ("t:date-value", "2025-01-01"), ("style:data-style-name", "N1")]);
    let made = stating(&other, "2026-03-04T00:00:00", "text", &scopes);
    assert_eq!(
        made.attrs.iter().collect::<Vec<_>>(),
        [("xmlns:t", TEXT_URI), ("t:date-value", "2026-03-04T00:00:00"), ("style:data-style-name", "N1")]
    );
    for (field, name, old, date, wanted) in [
        ("date", "dt:date-value", "2025-01-01", "2026-03-04T00:00:00", "2026-03-04T00:00:00"),
        ("time", "dt:time-value", "10:11:12", "1899-12-30T15:28:00", "15:28:00"),
    ] {
        let foreign = format!("ext:{field}-value");
        let other = held(&format!("text:{field}"), &[(&foreign, "metadata"), (name, old), ("xmlns:dt", TEXT_URI), ("style:data-style-name", "N1")]);
        let made = stating(&other, date, "text", &scopes);
        assert_eq!(
            made.attrs.iter().collect::<Vec<_>>(),
            [(foreign.as_str(), "metadata"), (name, wanted), ("xmlns:dt", TEXT_URI), ("style:data-style-name", "N1")]
        );
    }
    let time = held("text:time", &[]);
    assert_eq!(stating(&time, "1899-12-30T15:28:00", "text", &scopes).attrs.get("text:time-value"), Some("15:28:00"));
    assert_eq!(stating(&time, "2026-03-04T15:28:00", "text", &scopes).attrs.get("text:time-value"), Some("2026-03-04T15:28:00"));
    // A name with no prefix takes the text namespace's.
    assert_eq!(stating(&held("date", &[]), "2026-03-04T00:00:00", "t", &scopes).attrs.get("t:date-value"), Some("2026-03-04T00:00:00"));
    let default_date = held("date", &[("xmlns", TEXT_URI), ("xmlns:text", "urn:example"), ("text:date-value", "metadata")]);
    let made = stating(&default_date, "2026-03-04T00:00:00", "text", &scopes);
    assert_eq!(made.attrs.get("text:date-value"), Some("metadata"));
    assert_eq!(made.attrs.get("xmlns:text1"), Some(TEXT_URI));
    assert_eq!(made.attrs.get("text1:date-value"), Some("2026-03-04T00:00:00"));
}
