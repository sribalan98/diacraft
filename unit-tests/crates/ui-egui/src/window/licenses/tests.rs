use super::*;

#[test]
fn a_short_line_is_one_row_and_an_empty_line_is_an_empty_row() {
    assert_eq!(wrap_rows("one\n\ntwo", 100), ["one", "", "two"]);
    assert!(wrap_rows("", 100).is_empty());
}

#[test]
fn a_long_line_is_broken_at_the_last_space_that_fits_and_the_pieces_keep_the_indent() {
    let rows = wrap_rows("    aaaa bbbb cccc dddd eeee", 16);
    assert_eq!(rows, ["    aaaa bbbb", "    cccc dddd", "    eeee"]);
    assert!(rows.iter().all(|r| r.chars().count() <= 16));
}

#[test]
fn a_word_longer_than_the_width_is_cut_where_the_width_ends_and_nothing_is_lost() {
    let rows = wrap_rows(&"x".repeat(30), 10);
    assert_eq!(rows, ["xxxxxxxxxx"; 3]);
    // Characters outside ASCII are cut between characters, not between their bytes.
    let rows = wrap_rows(&"é".repeat(25), 10);
    assert_eq!(rows.iter().map(|r| r.chars().count()).collect::<Vec<_>>(), [10, 10, 5]);
}

#[test]
fn tabs_become_spaces_and_other_control_characters_go() {
    assert_eq!(wrap_rows("a\tb\u{7}c\u{1b}[0m", 100), ["a    bc[0m"]);
}

#[test]
fn the_width_is_kept_inside_what_the_function_can_use_and_a_huge_text_is_cut() {
    assert_eq!(wrap_rows("abcdefghijklmnopq", 0), ["abcdefgh", "ijklmnop", "q"], "a width under 8 is 8");
    let big = "line\n".repeat(MOST_ROWS + 10);
    let rows = wrap_rows(&big, 100);
    assert_eq!(rows.len(), MOST_ROWS + 1);
    assert_eq!(rows.last().map(String::as_str), Some("(the rest of the text is not shown)"));
}

#[test]
fn the_words_for_a_list_that_could_not_be_had_start_with_a_capital_and_say_what_to_do() {
    let said = failed_words("the list of third-party licences could not be fetched (the server answered 404)");
    assert_eq!(
        said,
        "The list of third-party licences could not be fetched (the server answered 404). Reload the page to try again; the same text is the file the website links beside the app."
    );
    assert!(failed_words("\u{e9}lan").starts_with("\u{c9}lan"), "a capital that is not ASCII");
    assert!(failed_words("").starts_with("The list of third-party licences could not be had."), "a reason with nothing in it is still a sentence");
    assert!(failed_words("  \n ").starts_with("The list of third-party licences"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_rows_of_the_file_say_its_title_and_its_end_and_no_row_is_wider_than_the_columns() {
    let rows = crate::test_support::window::rows();
    assert_eq!(rows.first().map(String::as_str), Some("DiaCraft: third-party licences"));
    assert_eq!(rows.last().map(String::as_str), Some("End of the third-party licences."));
    assert!(rows.len() > TEXT.lines().count() / 2, "{} rows", rows.len());
    assert!(rows.iter().all(|r| r.chars().count() <= COLUMNS), "a row is wider than {COLUMNS}");
}
