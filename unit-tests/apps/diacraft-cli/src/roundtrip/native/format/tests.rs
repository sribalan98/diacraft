use diacraft_container::canon::{Difference, Found, MAX_SHOWN};
use serde_json::Value;

use super::super::{content_json, is_template, names_a_type_of, not_compared, wrong_type_words};
use super::*;

#[test]
fn a_name_is_a_type_of_the_format_it_ends_in_whatever_its_case() {
    for name in ["a.vsdx", "a.VSDM", "a.vssx", "dir.d/a.Vssm", "a.vstx", "a.vstm"] {
        assert!(names_a_type_of(Format::Vsdx, false, name), "{name}");
        assert!(!names_a_type_of(Format::Odg, false, name), "{name}");
    }
    for name in ["a.odg", "a.ODG", "dir.d/a.Odg"] {
        assert!(names_a_type_of(Format::Odg, false, name), "{name}");
        assert!(!names_a_type_of(Format::Vsdx, false, name), "{name}");
    }
    // Not a type of either: another extension, none, a hidden name that is only an extension, a type that is a prefix of a name, and the other formats the trip is not to.
    for name in ["a", "a.", ".vsdx", "a.vsdxx", "a.diacraft", "a.fodg", "a.otg", "a.txt", "a.vsd", ""] {
        assert!(!names_a_type_of(Format::Vsdx, false, name) && !names_a_type_of(Format::Odg, false, name), "{name:?}");
    }
}

#[test]
fn a_template_is_saved_back_as_a_template_and_a_drawing_as_a_drawing() {
    // The kind the input came in is the kind the trip writes, so that the content check does not count the kind as a difference.
    for name in ["a.otg", "a.OTG", "dir.d/a.Otg"] {
        assert!(names_a_type_of(Format::Odg, true, name), "{name}");
        assert!(!names_a_type_of(Format::Odg, false, name), "{name}");
    }
    for name in ["a.odg", "a", "a.fotg", "a.fodg", "a.diacraft-template", "a.vstx", ""] {
        assert!(!names_a_type_of(Format::Odg, true, name), "{name:?}");
    }
    assert!(wrong_type_words(Format::Odg, true).contains(".otg") && wrong_type_words(Format::Odg, false).contains(".odg"));
    // The kind is the file's own media type: a package, and a flat file, by what each says.
    assert!(!is_template(Format::Vsdx, b"anything"));
    assert!(!is_template(Format::Odg, b"not a drawing"));
}

#[test]
fn a_part_is_named_by_its_structure_or_its_role_and_never_by_a_name_a_person_chose() {
    assert_eq!(part_word(Format::Vsdx, "/visio/pages/page1.xml"), "/visio/pages/page1.xml");
    assert_eq!(part_word(Format::Vsdx, CONTENT_TYPES_ITEM), CONTENT_TYPES_ITEM);
    assert_eq!(part_word(Format::Vsdx, "/foo/Secret name.dat"), "a part", "a space makes it a name a person typed");
    assert_eq!(part_word(Format::Odg, "content.xml"), "content.xml");
    assert_eq!(part_word(Format::Odg, "Pictures/Secret plan.png"), "picture");
    assert_eq!(part_word(Format::Odg, "Secret.xml"), "a part");
}

#[test]
fn the_content_of_a_check_is_the_count_exactly_and_the_first_two_hundred_differences() {
    let shown: Vec<Difference> = (0..MAX_SHOWN)
        .map(|n| Difference {
            part: "/visio/pages/page1.xml".to_owned(),
            path: format!("/PageContents[0]/Shapes[0]/Shape[{n}]"),
            found: Found::Value,
        })
        .collect();
    let diff = ContentDiff { shown, count: 5_000_000 };
    let told = content_json(Format::Vsdx, &diff);
    assert_eq!((told["compared"].clone(), told["same"].clone(), told["count"].clone()), (json!(true), json!(false), json!(5_000_000)));
    assert_eq!(told["differences"].as_array().unwrap().len(), MAX_SHOWN);
    assert_eq!(told["differences"][1], json!({ "part": "/visio/pages/page1.xml", "path": "/PageContents[0]/Shapes[0]/Shape[1]", "found": "value" }));
    assert_eq!(told["class"], Value::Null);
    // Every kind the check finds has a word of its own.
    let words: std::collections::BTreeSet<&str> = [
        Found::MissingPart,
        Found::ExtraPart,
        Found::Bytes,
        Found::Element,
        Found::Attribute,
        Found::Value,
        Found::Text,
        Found::Instruction,
        Found::Order,
    ]
    .into_iter()
    .map(Found::word)
    .collect();
    assert_eq!(words.len(), 9);
    // No difference is the same, and only then.
    assert_eq!(content_json(Format::Odg, &ContentDiff::default())["same"], json!(true));
    assert_eq!(content_json(Format::Odg, &ContentDiff { shown: Vec::new(), count: 1 })["same"], json!(false));
}

#[test]
fn a_check_that_was_not_made_never_says_same_and_says_why_when_the_check_refused() {
    for told in [not_compared(None), not_compared(Some("xml_too_complex"))] {
        assert_eq!(
            (told["compared"].clone(), told["same"].clone(), told["count"].clone(), told["differences"].clone()),
            (json!(false), Value::Null, Value::Null, json!([]))
        );
    }
    assert_eq!(not_compared(Some("xml_too_complex"))["class"], "xml_too_complex");
    assert_eq!(not_compared(None)["class"], Value::Null);
    // Two files that are not packages are not compared, and the class is the reader's.
    let told = content_of_a_trip(Format::Vsdx, b"nope", b"nope");
    assert_eq!((told["compared"].clone(), told["same"].clone()), (json!(false), Value::Null));
    assert!(told["class"].is_string(), "{told}");
    let told = content_of_a_trip(Format::Odg, b"nope", b"nope");
    assert_eq!((told["compared"].clone(), told["same"].clone()), (json!(false), Value::Null));
}
