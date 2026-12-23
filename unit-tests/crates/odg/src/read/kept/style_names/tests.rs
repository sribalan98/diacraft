use super::*;

const NOTES: &str = r#"<draw:frame xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" draw:style-name="gr2" draw:text-style-name="P1"><draw:text-box><text:list text:style-name="L1"><text:list-item><text:p text:style-name="P2">A<text:span text:style-name="T1">b</text:span></text:p></text:list-item></text:list></draw:text-box></draw:frame>"#;

/// The styles that `xml`, markup kept as it is, names, with the namespaces of its root.
fn named(xml: &str) -> StyleNames {
    let tree = diacraft_container::xml::parse(xml.as_bytes()).unwrap_or_else(|e| panic!("{xml}: {e}"));
    let mut names = Names::default();
    let mark = names.enter(&tree);
    let mut styles = StyleNames::default();
    styles.note(&names, &tree);
    names.leave(mark);
    styles
}

#[test]
fn an_element_names_the_styles_of_its_attributes_and_those_of_what_is_in_it_each_of_its_family() {
    let styles = named(NOTES);
    for (family, name) in [(Family::Graphic, "gr2"), (Family::Paragraph, "P1"), (Family::Paragraph, "P2"), (Family::Text, "T1")] {
        assert_eq!(styles.names(family, name), (true, false), "{family:?} {name}");
    }
    for (family, name) in [(Family::Paragraph, "gr2"), (Family::Graphic, "P1"), (Family::Text, "P2"), (Family::Graphic, "gr1")] {
        assert_eq!(styles.names(family, name), (false, false), "{family:?} {name}");
    }
}

#[test]
fn the_styles_of_the_master_pages_of_a_flat_drawing_are_told_from_those_of_its_pages() {
    let mut styles = named(NOTES);
    styles.masters_read();
    assert_eq!(styles.names(Family::Graphic, "gr2"), (false, true));
    styles.clear();
    assert_eq!(styles.names(Family::Graphic, "gr2"), (false, false), "the next part has names of its own");
}
