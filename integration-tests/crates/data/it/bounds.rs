use diacraft_data::{Cell, Error, Format, MAX_CELLS, MAX_COLUMNS, MAX_FIELD_CHARS, MAX_INPUT_BYTES, MAX_ROWS, Source};

#[test]
fn delimited_bounds_include_headers_and_blank_cells() {
    let tall = "a\n".repeat(MAX_ROWS);
    assert_eq!(Source::open(Format::Tsv, tall.as_bytes()).unwrap().table(0, false).unwrap().rows.len(), MAX_ROWS);
    assert!(matches!(Source::open(Format::Tsv, (tall + "b").as_bytes()), Err(Error::TooMany { found, unit: "rows", .. }) if found == MAX_ROWS + 1));
    let wide = "\t".repeat(MAX_COLUMNS - 1);
    let widest = Source::open(Format::Tsv, wide.as_bytes()).unwrap().table(0, false).unwrap();
    assert_eq!(widest.headers.len(), MAX_COLUMNS);
    assert!(
        matches!(Source::open(Format::Tsv, (wide.clone() + "\t").as_bytes()), Err(Error::TooMany { found, unit: "columns", .. }) if found == MAX_COLUMNS + 1)
    );
    let grid = (wide + "\n").repeat(MAX_CELLS / MAX_COLUMNS + 1);
    assert!(
        matches!(Source::open(Format::Tsv, grid.as_bytes()), Err(Error::TooMany { found, unit: "cells", .. }) if found == (MAX_CELLS / MAX_COLUMNS + 1) * MAX_COLUMNS)
    );
    let long = "x".repeat(4 * MAX_FIELD_CHARS + 64);
    assert!(Source::open(Format::Csv, long.as_bytes()).is_ok());
    assert!(matches!(Source::open(Format::Csv, (long + "x").as_bytes()), Err(Error::Limit("cell text bytes"))));
    let too_many = vec![0; MAX_INPUT_BYTES + 1];
    for format in [Format::Xlsx, Format::Csv, Format::Tsv] {
        assert!(matches!(Source::open(format, &too_many), Err(Error::Limit("input bytes"))));
    }
}

#[test]
fn malformed_and_empty_tables_are_errors() {
    for data in [b"".as_slice(), b"\n\r\n", b"a,b\n1,2,3", b"a,\0", b"\"a", b"\"a\"b", b"a\"b"] {
        assert!(Source::open(Format::Csv, data).is_err(), "{data:?}");
    }
    assert!(Source::open(Format::Xlsx, b"arbitrary").is_err());
    let header_only = Source::open(Format::Csv, b"Identifier,Team").unwrap();
    assert!(matches!(header_only.table(0, true), Err(Error::Empty)));
    assert!(matches!(header_only.table(1, false), Err(Error::Selection)));
}

#[test]
fn exact_field_text_and_row_endings() {
    let source = Source::open(Format::Tsv, b" H \tB\tC\ra\t\"\"\t\r\"one\t\"\"two\"\"\"\tb\tc").unwrap();
    let table = source.table(0, true).unwrap();
    assert_eq!(table.field("H").unwrap(), 0, "spaces at a heading's ends are dropped");
    assert_eq!(table.rows[0], [Cell::Text("a".into()), Cell::Text("".into()), Cell::Blank]);
    assert_eq!(table.rows[1][0].display(), "one\t\"two\"");
}

#[test]
fn unicode_tabbed_files_are_read_in_either_byte_order() {
    for little in [false, true] {
        let data: Vec<_> =
            "\u{feff}ID\tName\r\n01\tZoë🪴".encode_utf16().flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() }).collect();
        let table = Source::open(Format::Tsv, &data).unwrap().table(0, true).unwrap();
        assert_eq!(table.rows[0][1].display(), "Zoë🪴");
    }
    for malformed in [&[0xff, 0xfe, 1][..], &[0xfe, 0xff, 0xd8, 0]] {
        assert!(Source::open(Format::Tsv, malformed).is_err());
    }
}

/// A table past a size cap is refused with the cap and with the size that was found, so that a person can tell how much to take out.
#[test]
fn a_delimited_table_past_a_size_cap_says_what_was_found_and_the_cap() {
    let words = |text: String| Source::open(Format::Csv, text.as_bytes()).err().map(|error| error.to_string());
    let rows = |found: usize| format!("the table has {found} rows; DiaCraft reads at most {MAX_ROWS}");
    assert_eq!(words("a,b\n".repeat(50_000)), Some(rows(50_000)));
    assert_eq!(words("a\n".repeat(MAX_ROWS + 1)), Some(rows(MAX_ROWS + 1)));
    let columns = |found: usize| format!("the table has {found} columns; DiaCraft reads at most {MAX_COLUMNS}");
    assert_eq!(words(",".repeat(299)), Some(columns(300)));
    assert_eq!(words(format!("a\n{}\n", ",".repeat(299))), Some(columns(300)));
    // 2,000 rows of 256 cells: each row and column is inside its cap, the cells are not. A short record counts with the blanks it is filled with.
    let cells = |found: usize| format!("the table has {found} cells; DiaCraft reads at most {MAX_CELLS}");
    let wide = format!("{}\n", ",".repeat(MAX_COLUMNS - 1));
    assert_eq!(words(wide.repeat(2_000)), Some(cells(2_000 * MAX_COLUMNS)));
    assert_eq!(words(format!("{wide}{}", "a\n".repeat(1_999))), Some(cells(2_000 * MAX_COLUMNS)));
}
