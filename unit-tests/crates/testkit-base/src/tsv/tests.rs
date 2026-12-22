use super::*;

#[test]
fn the_header_names_the_columns_and_comments_and_blank_lines_are_skipped() {
    let text = "\u{feff}# a comment\n\nname\tvalue\tflag\tnote\n# between rows\nfirst\t1.5\ttrue\thello\nsecond\t-2\tfalse\t\n";
    let table = rows(text);
    assert_eq!(table.len(), 2);
    assert_eq!(table[0].get("name"), "first");
    assert_eq!(table[0].get("value"), "1.5");
    assert_eq!(table[1].get("flag"), "false");
    assert_eq!(table[1].get("note"), "");
}

#[test]
fn escapes_in_a_cell_are_decoded_as_tab_newline_and_backslash() {
    let table = rows("id\ttext\n1\tline\\nnext\\ttab\\\\end\n");
    assert_eq!(table[0].get("text"), "line\nnext\ttab\\end");
}

#[test]
fn a_zero_escape_decodes_to_a_nul_byte() {
    let table = rows("text\nx\\0y\n");
    assert_eq!(table[0].get("text"), "x\0y");
}

#[test]
fn typed_helpers_read_numbers_and_flags_and_option_reads_an_empty_cell_as_none() {
    let table = rows("n\ti\tok\tnote\n1.25\t-7\ttrue\t\n-3.5\t42\tfalse\tpresent\n");
    assert_eq!(table[0].f64("n"), 1.25);
    assert_eq!(table[1].f64("n"), -3.5);
    assert_eq!(table[0].i64("i"), -7);
    assert_eq!(table[1].i64("i"), 42);
    assert!(table[0].bool("ok"));
    assert!(!table[1].bool("ok"));
    assert_eq!(table[0].option("note"), None);
    assert_eq!(table[1].option("note"), Some("present"));
}

#[test]
fn a_row_is_named_by_its_id_column_and_by_nothing_where_the_table_has_none() {
    let named = rows("id\tname\nrow-a\tfirst\n\tsecond\n");
    assert_eq!(named[0].id(), "row-a");
    assert_eq!(named[1].id(), "");
    let unnamed = rows("name\nfirst\n");
    assert_eq!(unnamed[0].id(), "");
}

#[test]
#[should_panic(expected = "line 3")]
fn a_row_with_too_few_cells_panics_naming_its_line() {
    let _ = rows("# comment\nname\tvalue\nonly-one\n");
}

#[test]
#[should_panic(expected = "line 2")]
fn a_row_with_too_many_cells_panics_naming_its_line() {
    let _ = rows("name\tvalue\none\ttwo\tthree\n");
}

#[test]
#[should_panic(expected = "line 3")]
fn an_unknown_escape_panics_naming_its_line() {
    let _ = rows("name\n# comment\nbad\\x\n");
}

#[test]
#[should_panic(expected = "line 2")]
fn a_typed_helper_on_a_bad_number_panics_naming_the_row_line() {
    let table = rows("n\nnot-a-number\n");
    let _ = table[0].f64("n");
}

#[test]
#[should_panic(expected = "line 2")]
fn a_typed_helper_on_a_bad_flag_panics_naming_the_row_line() {
    let table = rows("flag\nmaybe\n");
    let _ = table[0].bool("flag");
}

#[test]
#[should_panic(expected = "line 2")]
fn a_column_missing_from_the_header_panics_naming_the_row_line() {
    let table = rows("name\nvalue\n");
    let _ = table[0].get("missing");
}

#[test]
#[should_panic(expected = "line 2")]
fn a_header_with_a_repeated_column_panics_naming_its_line() {
    let _ = rows("# comment\nname\tname\n");
}

#[test]
#[should_panic(expected = "no header row")]
fn a_file_with_no_header_panics() {
    let _ = rows("# only a comment\n\n");
}
