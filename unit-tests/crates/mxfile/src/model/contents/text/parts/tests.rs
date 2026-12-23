use super::*;

#[test]
fn the_parts_keep_a_line_feed_in_the_characters_before_it_and_a_marker_closes_them() {
    let mut parts = Parts::default();
    parts.chars("A");
    parts.chars("\n");
    parts.marker(TextPart::Cp(1));
    parts.chars("B");
    parts.chars("\n");
    parts.chars("\n");
    parts.marker(TextPart::Pp(2));
    parts.chars("\n");
    let list = parts.finish();
    let shown: Vec<String> = list.iter().map(|p| format!("{p:?}")).collect();
    assert_eq!(shown, ["Chars(\"A\\n\")", "Cp(1)", "Chars(\"B\\n\\n\")", "Pp(2)", "Chars(\"\\n\")"]);
}
