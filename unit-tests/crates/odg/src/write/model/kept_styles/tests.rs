use std::sync::Arc;

use diacraft_doc::{KeptStyle, OdfDoc, RawAttrs, RawElement};

use super::KeptStyles;
use crate::write::markup::scan::PartKind;

/// Kept styles of the families and names given; the element of each is named by its place.
fn styles(of: &[(&str, &str)]) -> Vec<KeptStyle> {
    let element = |at: usize| Arc::new(RawElement { name: Arc::from(format!("e{at}")), attrs: RawAttrs::new(), children: Vec::new() });
    of.iter().enumerate().map(|(at, (family, name))| KeptStyle { family: Arc::from(*family), name: Arc::from(*name), element: element(at) }).collect()
}

fn places(kept: KeptStyles<'_>, kind: &str) -> Vec<usize> {
    kept.every_automatic().filter(|(_, of, _)| *of == kind).map(|(at, _, _)| at).collect()
}

#[test]
fn the_names_of_a_part_find_the_styles_of_that_part_first() {
    let held = styles(&[
        ("auto:graphic", "gr1"),
        ("auto-styles:graphic", "gr1"),
        ("auto:text", "gr1"),
        ("unused:graphic", "gr2"),
        ("auto-styles:graphic", "gr3"),
    ]);
    let [content, of_styles] = [PartKind::Content, PartKind::Styles].map(|part| KeptStyles::of(&held, part, false));
    assert_eq!(places(content, "graphic"), [0]);
    assert_eq!(places(of_styles, "graphic"), [1, 4, 0], "what an older file holds of a master page is under the other word");
    assert_eq!(content.graphic("gr1").map(|s| &*s.element.name), Some("e0"));
    assert_eq!(of_styles.graphic("gr1").map(|s| &*s.element.name), Some("e1"));
    assert_eq!(content.graphic("gr2").map(|s| &*s.element.name), Some("e3"), "a style nothing the reader knows names");
    assert!(content.graphic("gr3").is_none(), "a style of the other part");
}

#[test]
fn the_names_of_a_flat_drawing_find_the_styles_of_both_parts() {
    let held = styles(&[("auto-styles:paragraph", "MP1"), ("auto:paragraph", "P1")]);
    let kept = KeptStyles::of(&held, PartKind::Content, true);
    assert_eq!(places(kept, "paragraph"), [1, 0]);
    assert_eq!(kept.steps(), 5, "a look through both containers");
}

#[test]
fn the_prefixes_of_a_style_are_bound_by_the_root_of_its_part() {
    let mut odf = OdfDoc::default();
    for (key, uri) in [("content.xml", "urn:a"), ("styles.xml", "urn:b"), ("styles.xml/office:automatic-styles", "urn:c")] {
        odf.roots.push((Arc::from(key), RawAttrs::from_pairs([("xmlns:ex", uri)])));
    }
    let uris = |part| KeptStyles::roots(part, &odf).filter_map(|attrs| attrs.get("xmlns:ex")).collect::<Vec<_>>();
    assert_eq!(uris(PartKind::Content), ["urn:a"]);
    assert_eq!(uris(PartKind::Styles), ["urn:b", "urn:c"]);
}
