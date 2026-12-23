use diacraft_data::{Cell, Error, Format, MAX_CELLS, MAX_COLUMNS, MAX_ROWS, Source, SourceKind};
use diacraft_opc::PackageWriter;

// Generated locally from independent XML parts. Relative paths and names differ from common defaults.
const RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const CELLS: &str = r#"<row r="2"><c r="B2" t="s"><v>0</v></c><c r="C2" t="inlineStr"><is><t>Amount</t></is></c></row>
<row r="3"><c r="B3" t="inlineStr"><is><r><t>No</t></r><rPh><t>skip</t></rPh><r><t>rth</t></r></is></c><c r="C3"><v>2</v></c></row>
<row r="4"><c r="B4" t="str"><v>North</v></c><c r="C4"><f>2+1</f><v>3</v></c></row>
<row r="5"><c r="B5" t="str"><v>South</v></c><c r="C5"><v>7</v></c></row>"#;

fn workbook(rows: &str, names: &str) -> Vec<u8> {
    workbook_with(rows, names, "", "", "<sst><si><t>Category</t></si></sst>")
}

fn workbook_with(rows: &str, names: &str, more_sheets: &str, more_rels: &str, strings: &str) -> Vec<u8> {
    let mut zip = PackageWriter::new(br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#).unwrap();
    let root = format!(r#"<Relationships xmlns="{RELS}"><Relationship Id="rW" Type="{DOC}/officeDocument" Target="book/main.xml"/></Relationships>"#);
    let wb = format!(
        r#"<workbook xmlns="{SHEET}" xmlns:r="{DOC}"><sheets><sheet name="Year's data" sheetId="1" r:id="s9"/><sheet name="Notes" sheetId="2" r:id="s8"/>{more_sheets}</sheets><definedNames>{names}</definedNames></workbook>"#
    );
    let rels = format!(
        r#"<Relationships xmlns="{RELS}"><Relationship Id="s9" Type="{DOC}/worksheet" Target="grids/first.xml"/><Relationship Id="s8" Type="{DOC}/worksheet" Target="grids/second.xml"/><Relationship Id="st" Type="{DOC}/sharedStrings" Target="strings.xml"/>{more_rels}</Relationships>"#
    );
    let data = format!(r#"<worksheet xmlns="{SHEET}"><sheetData>{rows}</sheetData></worksheet>"#);
    for (part, xml) in [
        ("_rels/.rels", root.as_str()),
        ("book/main.xml", &wb),
        ("book/_rels/main.xml.rels", &rels),
        ("book/grids/first.xml", &data),
        ("book/grids/second.xml", "<worksheet><sheetData/></worksheet>"),
        ("book/strings.xml", strings),
    ] {
        zip.add_with(&format!("/{part}"), xml.as_bytes(), Some(false)).unwrap();
    }
    zip.finish().unwrap()
}

#[test]
fn choose_named_rectangle_or_whole_sheet() {
    let bytes = workbook(
        CELLS,
        r#"<definedName name="Data">'Year''s data'!$B$2:$C$5</definedName><definedName name="Two">'Year''s data'!$B$2:$C$3</definedName>"#,
    );
    let source = Source::open(Format::Xlsx, &bytes).unwrap();
    let index = |name, kind| source.choices().iter().position(|c| c.name == name && c.kind == kind).unwrap();
    assert_eq!(source.choices().len(), 4);
    let table = source.table(index("Data", SourceKind::NamedRange), true).unwrap();
    assert_eq!(table.headers, ["Category", "Amount"]);
    assert_eq!(
        table.rows,
        vec![
            vec![Cell::Text("North".into()), Cell::Number(2.)],
            vec![Cell::Text("North".into()), Cell::Number(3.)],
            vec![Cell::Text("South".into()), Cell::Number(7.)],
        ]
    );
    assert_eq!(source.table(index("Year's data", SourceKind::Worksheet), true).unwrap(), table);
    let short = source.table(index("Two", SourceKind::NamedRange), false).unwrap();
    assert_eq!(short.headers, ["Column 1", "Column 2"]);
    assert_eq!(short.rows.len(), 2);
    assert!(source.table(index("Notes", SourceKind::Worksheet), true).is_err());
}

#[test]
fn workbook_cell_types_and_sparse_holes_survive_selection() {
    let bytes = workbook(r#"<row><c t="b"><v>0</v></c><c r="C1" t="e"><v>#N/A</v></c><c t="d"><v>2026-01-14</v></c></row>"#, "");
    let table = Source::open(Format::Xlsx, &bytes).unwrap().table(0, false).unwrap();
    assert_eq!(table.rows[0], [Cell::Boolean(false), Cell::Blank, Cell::Error("#N/A".into()), Cell::Date("2026-01-14".into())]);
}

#[test]
fn whole_sheet_bounds_ignore_formatted_blanks_but_named_range_keeps_its_rectangle() {
    let rows = r#"<row r="1"><c r="A1" s="1"/></row>
        <row r="2"><c r="B2" t="str"><v>Category</v></c><c r="C2" t="str"><v>Amount</v></c></row>
        <row r="3"><c r="B3" t="str"><v>North</v></c><c r="C3"><v>2</v></c></row>
        <row r="4"><c r="D4" s="1"/></row>"#;
    let names = r#"<definedName name="Data">'Year''s data'!$A$1:$D$4</definedName>"#;
    let bytes = workbook(rows, names);
    let source = Source::open(Format::Xlsx, &bytes).unwrap();
    let sheet = source.table(0, true).unwrap();
    assert_eq!(sheet.headers, ["Category", "Amount"]);
    assert_eq!(sheet.rows, [vec![Cell::Text("North".into()), Cell::Number(2.0)]]);

    let named = source.table(2, false).unwrap();
    assert_eq!(named.rows.len(), 4);
    assert_eq!(named.rows[0], vec![Cell::Blank; 4]);
    assert_eq!(named.rows[3], vec![Cell::Blank; 4]);
    assert_eq!(named.rows[2][2], Cell::Number(2.0));
}

#[test]
fn a_formatted_blank_in_the_last_cell_of_the_sheet_widens_nothing_and_formatted_blanks_alone_are_no_data() {
    let data = r#"<row r="1"><c r="A1" t="str"><v>Part</v></c></row><row r="2"><c r="A2" t="str"><v>Bolt</v></c></row>"#;
    let far = r#"<row r="1048576"><c r="XFD1048576" s="1"/></row>"#;
    let table = Source::open(Format::Xlsx, &workbook(&format!("{data}{far}"), "")).unwrap().table(0, true).unwrap();
    assert_eq!((table.headers, table.rows), (vec!["Part".to_owned()], vec![vec![Cell::Text("Bolt".into())]]));

    let blanks = r#"<row r="2"><c r="B2" s="1"/><c r="C2" s="1"/></row>"#;
    let refused = Source::open(Format::Xlsx, &workbook(&format!("{blanks}{far}"), "")).unwrap().table(0, false);
    assert!(matches!(refused, Err(diacraft_data::Error::Empty)), "{refused:?}");
}

#[test]
fn a_formula_with_no_saved_result_keeps_its_place_in_the_whole_sheet_rectangle() {
    let rows = r#"<row r="1"><c r="A1" t="str"><v>Part</v></c><c r="B1" t="str"><v>Total</v></c></row>
        <row r="2"><c r="A2" t="str"><v>Bolt</v></c><c r="B2" t="str"><f>"x"</f><v></v></c></row>
        <row r="3"><c r="A3" s="1"/><c r="C3"><f>B2</f></c></row>
        <row r="9"><c r="F9" s="1"/></row>"#;
    let source = Source::open(Format::Xlsx, &workbook(rows, "")).unwrap();
    let table = source.table(0, false).unwrap();
    // The formula in C3 is the last cell of the data; the formatted blanks A3 and F9 are not data.
    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.rows[2], [Cell::Blank, Cell::Blank, Cell::Blank]);
    assert_eq!(table.rows[1], [Cell::Text("Bolt".into()), Cell::Text("".into()), Cell::Blank]);
    assert_eq!(table.blank_formulas, 1, "the empty text result of B2 is a text, the formula in C3 has no result");
}

#[test]
fn rejects_invalid_values_coordinates_and_oversized_sparse_grid() {
    for rows in [
        r#"<row><c t="s"><v>4</v></c></row>"#,
        r#"<row><c><v>NaN</v></c></row>"#,
        r#"<row><c t="b"><v>9</v></c></row>"#,
        r#"<row><c r="A1"/><c r="A1"/></row>"#,
        r#"<row><c r="A7"/></row>"#,
        r#"<row><c r="A1"><v>1</v></c></row><row r="1048576"><c r="XFD1048576"><v>2</v></c></row>"#,
    ] {
        let source = Source::open(Format::Xlsx, &workbook(rows, "")).unwrap();
        assert!(source.table(0, false).is_err(), "{rows}");
    }
}

#[test]
fn external_and_calculated_names_never_become_sources() {
    let names = r#"<definedName name="Outside">'[other.xlsx]Notes'!A1</definedName>
        <definedName name="Computed">SUM(1,2)</definedName>
        <definedName name="Here" localSheetId="1">'Year''s data'!$B$2:$C$5</definedName>"#;
    let source = Source::open(Format::Xlsx, &workbook(CELLS, names)).unwrap();
    assert_eq!(source.choices().len(), 3);
    assert_eq!(source.choices()[2].scope.as_deref(), Some("Notes"));
    assert_eq!(source.choices()[2].sheet.as_deref(), Some("Year's data"));
    let external = workbook_with(
        "",
        "",
        r#"<sheet name="Elsewhere" r:id="e"/>"#,
        &format!(r#"<Relationship Id="e" Type="{DOC}/worksheet" Target="elsewhere.xml" TargetMode="External"/>"#),
        "<sst/>",
    );
    assert!(Source::open(Format::Xlsx, &external).is_err());
}

#[test]
fn workbook_rejects_excess_sheets_names_and_expanded_text() {
    use diacraft_data::{Error, MAX_CELL_BYTES, MAX_DEFINED_NAMES, MAX_SHEETS};
    let sheets: String = (0..MAX_SHEETS).map(|i| format!(r#"<sheet name="s{i}" r:id="s8"/>"#)).collect();
    assert!(matches!(Source::open(Format::Xlsx, &workbook_with("", "", &sheets, "", "<sst/>")), Err(Error::Limit("sheets"))));
    let many = r#"<definedName name="N">Notes!A1</definedName>"#.repeat(MAX_DEFINED_NAMES + 1);
    assert!(matches!(Source::open(Format::Xlsx, &workbook("", &many)), Err(Error::Limit("defined names"))));
    let strings = format!("<sst><si><t>{}</t></si></sst>", "x".repeat(MAX_CELL_BYTES));
    let rows = "<row><c t=\"s\"><v>0</v></c></row>".repeat(257);
    let source = Source::open(Format::Xlsx, &workbook_with(&rows, "", "", "", &strings)).unwrap();
    assert!(matches!(source.table(0, false), Err(Error::Limit("selected cell text bytes"))));
}

#[test]
fn a_range_of_a_sheet_whose_name_needs_quotes_is_written_with_them() {
    let source = Source::open(Format::Xlsx, &workbook(CELLS, "")).unwrap();
    for typed in ["B2:C3", "'Year''s data'!B2:C3", "Year's data!B2:C3"] {
        let (written, table) = source.range_table(typed).unwrap();
        assert_eq!(written, "'Year''s data'!B2:C3", "{typed}");
        assert_eq!(table.rows.len(), 2, "{typed}");
    }
}

/// `count` rows of `width` cells that each hold a number, which is the count of its row.
fn numbered_rows(count: usize, width: usize) -> String {
    (1..=count).map(|row| format!("<row>{}</row>", format!("<c><v>{row}</v></c>").repeat(width))).collect()
}

/// The cell that each cell of row `row` of [`numbered_rows`] is.
fn number(row: usize) -> Cell {
    Cell::Number(f64::from(u32::try_from(row).unwrap()))
}

/// The rows a table may have are those of the range, and not those of the sheet round it.
#[test]
fn a_named_range_of_a_few_rows_opens_in_a_sheet_of_more_rows_than_a_table_may_have() {
    let count = MAX_ROWS + 20;
    let names = format!(
        r#"<definedName name="Top">'Year''s data'!$A$1:$A$3</definedName><definedName name="End">'Year''s data'!$A${}:$A${count}</definedName>"#,
        count - 2
    );
    let source = Source::open(Format::Xlsx, &workbook(&numbered_rows(count, 1), &names)).unwrap();
    for (index, first) in [(2, 1), (3, count - 2)] {
        let table = source.table(index, false).unwrap();
        let want: Vec<Vec<Cell>> = (first..first + 3).map(|row| vec![number(row)]).collect();
        assert_eq!(table.rows, want, "{}", source.choices()[index].name);
    }
}

/// The cells a table may have are those of the range, and not those of the sheet round it.
#[test]
fn a_typed_range_of_a_few_cells_opens_in_a_sheet_of_more_cells_than_a_table_may_have() {
    let count = MAX_CELLS / MAX_COLUMNS + 1;
    let source = Source::open(Format::Xlsx, &workbook(&numbered_rows(count, MAX_COLUMNS), "")).unwrap();
    for (typed, first) in [("A1:B3".to_owned(), 1), (format!("IU{}:IV{count}", count - 2), count - 2)] {
        let (_, table) = source.range_table(&typed).unwrap();
        let want: Vec<Vec<Cell>> = (first..first + 3).map(|row| vec![number(row); 2]).collect();
        assert_eq!(table.rows, want, "{typed}");
    }
}

/// The rows and cells of a whole sheet are those of its data: a cell that only has a format is none of the table's.
#[test]
fn a_whole_sheet_opens_whose_rows_past_the_data_hold_only_formats() {
    let data = numbered_rows(3, 2);
    for (rows, width) in [(MAX_ROWS, 1), (MAX_CELLS / MAX_COLUMNS, MAX_COLUMNS)] {
        let formats = format!("<row>{}</row>", r#"<c s="1"/>"#.repeat(width)).repeat(rows);
        let table = Source::open(Format::Xlsx, &workbook(&format!("{data}{formats}"), "")).unwrap().table(0, false).unwrap();
        let want: Vec<Vec<Cell>> = (1..=3).map(|row| vec![number(row); 2]).collect();
        assert_eq!(table.rows, want, "{rows} rows of {width}");
    }
}

/// A table past a cap is refused by what it is, wherever it is asked for: a whole sheet by its data, and a range by its corners.
#[test]
fn a_table_of_more_rows_columns_or_cells_than_the_caps_is_refused() {
    #[track_caller]
    fn refused(found: Result<diacraft_data::Table, Error>, want: (usize, &str, usize)) {
        match found {
            Err(Error::TooMany { found, unit, most }) => assert_eq!((found, unit, most), want),
            other => panic!("{:?}", other.map(|table| table.rows.len())),
        }
    }
    let full = MAX_CELLS / MAX_COLUMNS;
    let tall = (MAX_ROWS + 1, "rows", MAX_ROWS);
    let wide = (MAX_COLUMNS + 1, "columns", MAX_COLUMNS);
    let large = ((full + 1) * MAX_COLUMNS, "cells", MAX_CELLS);
    for (rows, width, want) in [(MAX_ROWS + 1, 1, tall), (1, MAX_COLUMNS + 1, wide), (full + 1, MAX_COLUMNS, large)] {
        refused(Source::open(Format::Xlsx, &workbook(&numbered_rows(rows, width), "")).unwrap().table(0, false), want);
    }
    let names = format!(r#"<definedName name="Long">'Year''s data'!$A$1:$A${}</definedName>"#, MAX_ROWS + 1);
    let source = Source::open(Format::Xlsx, &workbook(CELLS, &names)).unwrap();
    refused(source.table(2, false), tall);
    for (typed, want) in [(format!("B2:B{}", MAX_ROWS + 2), tall), ("A1:IW1".to_owned(), wide), (format!("A1:IV{}", full + 1), large)] {
        refused(source.range_table(&typed).map(|(_, table)| table), want);
    }
    // And each opens at the cap.
    for (rows, width) in [(MAX_ROWS, 1), (1, MAX_COLUMNS), (full, MAX_COLUMNS)] {
        let table = Source::open(Format::Xlsx, &workbook(&numbered_rows(rows, width), "")).unwrap().table(0, false).unwrap();
        assert_eq!((table.rows.len(), table.rows[0].len()), (rows, width));
    }
}

/// The rows and cells round a range hold nothing of the table, and are still those of a sheet: in order, and each where it says it is.
#[test]
fn a_range_is_refused_when_the_rows_or_cells_round_it_are_out_of_order() {
    let rows = |more: &str| workbook(&format!("{}{more}", numbered_rows(3, 1)), "");
    let first_two = |more: &str| Source::open(Format::Xlsx, &rows(more)).unwrap().range_table("A1:A2").map(|(_, table)| table.rows.len());
    assert_eq!(first_two(r#"<row r="9"><c r="C9"/></row>"#).unwrap(), 2);
    for (more, words) in [
        (r#"<row r="3"/>"#, "invalid worksheet row order or number"),
        (r#"<row r="1048577"/>"#, "invalid worksheet row order or number"),
        (r#"<row r="9"><c r="C9"/><c r="B9"/></row>"#, "invalid cell address or order"),
        (r#"<row r="9"><c r="C8"/></row>"#, "invalid cell address or order"),
    ] {
        let refused = first_two(more).unwrap_err();
        assert!(matches!(refused, Error::Invalid(why) if why == words), "{more}: {refused}");
    }
}

/// What bounds a sheet that no table counts is the parser's cap of a part, 1,000,000 elements, attributes and texts.
#[test]
fn a_sheet_past_the_cap_of_the_parser_is_refused_whatever_is_asked_of_it() {
    let rows = format!("{}<row>{}</row>", numbered_rows(3, 1), "<c/>".repeat(1_000_000));
    let source = Source::open(Format::Xlsx, &workbook(&rows, "")).unwrap();
    for found in [source.table(0, false), source.range_table("A1:A2").map(|(_, table)| table)] {
        assert!(matches!(found, Err(Error::Xml(_))), "{:?}", found.map(|table| table.rows.len()));
    }
}

/// The texts of a workbook are those of all its sheets, and no table takes more of them than it has cells.
#[test]
fn a_range_opens_in_a_workbook_of_more_texts_than_a_table_may_have_cells() {
    let strings = format!("<sst>{}<si><t>Last</t></si></sst>", "<si><t>a</t></si>".repeat(MAX_CELLS));
    let rows = format!(r#"<row><c t="s"><v>{MAX_CELLS}</v></c></row>"#);
    let source = Source::open(Format::Xlsx, &workbook_with(&rows, "", "", "", &strings)).unwrap();
    assert_eq!(source.table(0, false).unwrap().rows, [[Cell::Text("Last".into())]]);
}

/// A sheet past a size cap is refused with the cap and with the size that was found, the whole sheet by all of its data.
#[test]
fn a_sheet_past_a_size_cap_says_what_was_found_and_the_cap() {
    let words = |found: Result<diacraft_data::Table, Error>| found.err().map(|error| error.to_string());
    let sheet = |rows: usize, width: usize| Source::open(Format::Xlsx, &workbook(&numbered_rows(rows, width), "")).unwrap().table(0, false);
    assert_eq!(words(sheet(20_000, 1)), Some(format!("the table has 20000 rows; DiaCraft reads at most {MAX_ROWS}")));
    assert_eq!(words(sheet(1, 300)), Some(format!("the table has 300 columns; DiaCraft reads at most {MAX_COLUMNS}")));
    assert_eq!(words(sheet(1_100, MAX_COLUMNS)), Some(format!("the table has 281600 cells; DiaCraft reads at most {MAX_CELLS}")));
}
