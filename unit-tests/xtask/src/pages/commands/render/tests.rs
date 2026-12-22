//! A cell shows the text of the source as it was written.

use super::{cell, code_span};

#[test]
fn a_cell_reads_nothing_in_the_text_as_markdown_or_html() {
    assert_eq!(cell("Sheet.<id>, {<211>} and a </end>"), "Sheet.&lt;id>, {<211>} and a &lt;/end>");
    assert_eq!(cell("x | y, Width*0.5, [0](1) and [x, y]"), "x \\| y, Width\\*0.5, [0\\](1) and [x, y]");
    assert_eq!(cell("Size & Position, &amp; and &#5;"), "Size & Position, &amp;amp; and &amp;#5;");
    assert_eq!(cell("two\nlines"), "two lines");
}

#[test]
fn a_cell_leaves_inline_code_as_written_and_reads_an_unclosed_backtick_as_text() {
    assert_eq!(cell("the `<id> & *x*` here"), "the `<id> & *x*` here");
    assert_eq!(cell("a `x|y` pipe"), "a `x\\|y` pipe");
    assert_eq!(cell("``a ` b`` <c>"), "``a ` b`` &lt;c>");
    assert_eq!(cell("unclosed ` <x>"), "unclosed ` &lt;x>");
}

#[test]
fn a_key_that_holds_a_backtick_is_still_one_code_span() {
    assert_eq!(code_span("Cmd+K"), "`Cmd+K`");
    assert_eq!(code_span("Cmd+`"), "`` Cmd+` ``");
}
