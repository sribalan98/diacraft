//! Line feeds in a label (S-R26): in an HTML label each one breaks the line, as a `br` does, unless the style has `nl2Br=0`.

use diacraft_mxfile::html::LINE_BREAK;

use crate::model::mapping_vectors::shapes_model::{only, read_cells, vtx, warning};
use crate::model::text_vectors::text;

/// The lines that the label `value`, as the attribute holds it, opens with in a cell of `style`; no key of the style is one that the open ignored.
fn lines(value: &str, style: &str) -> Vec<String> {
    let cells = vtx("s", "1", style, 0.0, 0.0, 140.0, 80.0).replace("value=\"\"", &format!("value=\"{value}\""));
    let read = read_cells(&cells);
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, vec![]), "{style}");
    text(&only(&read)).split([LINE_BREAK, '\n']).map(str::to_owned).collect()
}

#[test]
fn a_line_feed_breaks_the_line_of_an_html_label_unless_the_style_says_it_does_not() {
    let three = "one&#xa;two&#xa;three";
    let mixed = "&lt;b&gt;one&lt;/b&gt;&#xa;two&lt;div&gt;three&#xa;four&lt;/div&gt;";
    for (value, style, want) in [
        (three, "rounded=0;html=1;", vec!["one", "two", "three"]),
        (three, "rounded=0;html=1;whiteSpace=wrap;", vec!["one", "two", "three"]),
        (mixed, "rounded=0;html=1;whiteSpace=wrap;", vec!["one", "two", "three", "four"]),
        (three, "rounded=0;html=1;nl2Br=0;", vec!["one two three"]),
        (three, "rounded=0;", vec!["one", "two", "three"]),
    ] {
        assert_eq!(lines(value, style), want, "{style}: {value}");
    }
}

#[test]
fn a_line_feed_beside_a_block_or_a_br_is_a_break_as_a_br_there_is() {
    for (value, want) in [
        ("&lt;div&gt;a&lt;/div&gt;&#xa;&lt;div&gt;b&lt;/div&gt;", vec!["a", "", "b"]),
        ("a&lt;br&gt;&#xa;b", vec!["a", "", "b"]),
        ("&lt;p&gt;a&#xa;&lt;/p&gt;", vec!["a"]),
        ("a&#xd;&#xa;b", vec!["a", "b"]),
        ("a&lt;span&#xa;title=''&gt;b&lt;/span&gt;", vec!["ab"]),
    ] {
        assert_eq!(lines(value, "html=1;"), want, "{value}");
    }
}
