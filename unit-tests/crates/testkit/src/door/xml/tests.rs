use super::*;

const SAMPLE: &str = r#"<?xml version="1.0"?><!-- <c/> --><Root a="1"><Shape ID="1" W="2cm"><Cell N="Width" V="2" F="Height"/><Cell N="Height" V="1.5"/></Shape><Shape ID="2" LineStyle="1"/><![CDATA[<z>]]></Root>"#;

const PROFILE: Profile = Profile {
    cell: Some(CellNames { element: "Cell", name: "N", value: "V", formula: "F" }),
    refs: &[("LineStyle", "ID")],
    nest_unit: Some(("<Shape ID=\"9\"><Shapes>", "</Shapes></Shape>")),
    nest_into: &["Root"],
    chain: Some(Chain { into: "Root", item: |k, n| format!("<Link ID=\"{k}\" To=\"{}\"/>", (k + 1) % n), modest: &[50, 300], heavy: &[5000] }),
    masters: None,
};

fn names(text: &str) -> Vec<String> {
    scan(text).iter().map(|t| format!("{:?}:{}", t.kind, name(text, t))).collect()
}

#[test]
fn the_scanner_finds_tags_and_passes_over_comments_cdata_and_declarations() {
    assert_eq!(names(SAMPLE), ["Open:Root", "Open:Shape", "Empty:Cell", "Empty:Cell", "Close:Shape", "Empty:Shape", "Close:Root"]);
    let text = "<!DOCTYPE r [<!ENTITY e \"<x>\">]><r a='>'/>";
    assert_eq!(names(text), ["Empty:r"], "an internal subset and a quoted `>` do not end a tag");
}

#[test]
fn attributes_are_read_with_their_values_and_a_value_is_found_by_name() {
    let tags = scan(SAMPLE);
    let cell = tags.get(2).copied().unwrap();
    let read: Vec<&str> = attrs(SAMPLE, &cell).iter().map(|a| &SAMPLE[a.value.0..a.value.1]).collect();
    assert_eq!(read, ["Width", "2", "Height"]);
    assert_eq!(attr_value(SAMPLE, &cell, "F"), Some("Height"));
    assert_eq!(attr_value(SAMPLE, &cell, "none"), None);
    assert_eq!(matching_close(SAMPLE, &tags, 1), Some(4));
    assert_eq!(matching_close(SAMPLE, &tags, 2), None, "an empty tag has no end tag");
}

#[test]
fn a_number_keeps_its_unit_and_text_that_is_no_number_is_left_alone() {
    assert_eq!(number_part("2cm"), Some(1));
    assert_eq!(number_part("-1.5e3pt"), Some(6));
    assert_eq!(number_part("50%"), Some(2));
    assert_eq!(number_part("e5"), None);
    assert_eq!(number_part("Width"), None);
    assert_eq!(number_part("."), None);
    let mut rng = Rng::new(1);
    let (out, _) = huge_number(SAMPLE, &PROFILE, &mut rng).unwrap();
    assert_ne!(out, SAMPLE);
    assert_eq!(scan(&out).len(), scan(SAMPLE).len(), "a number is replaced and no tag is made or lost");
}

#[test]
fn every_mutator_changes_the_text_and_says_what_it_did_and_a_part_with_nothing_to_change_gives_none() {
    for case in 0..40 {
        let mut rng = Rng::for_case(5, "xml", case);
        for (what, out) in [
            ("not a number", not_a_number(SAMPLE, &PROFILE, &mut rng)),
            ("nest", nest(SAMPLE, &PROFILE, &mut rng)),
            ("flood", flood(SAMPLE, &mut rng)),
            ("wide", wide(SAMPLE, &mut rng)),
            ("entities", entities(SAMPLE, &mut rng)),
            ("formula", formula(SAMPLE, &PROFILE, &mut rng)),
            ("loop", reference_loop(SAMPLE, &PROFILE, &mut rng)),
            ("chain", chain(SAMPLE, &PROFILE, &mut rng)),
        ] {
            let (text, line) = out.unwrap_or_else(|| panic!("{what} found nothing to change in case {case}"));
            assert_ne!(text, SAMPLE, "{what}: {line}");
            assert!(!line.is_empty());
        }
    }
    let none = Profile::default();
    let mut rng = Rng::new(2);
    assert!(
        formula(SAMPLE, &none, &mut rng).is_none() && chain(SAMPLE, &none, &mut rng).is_none() && reference_loop(SAMPLE, &none, &mut rng).is_none()
    );
    assert!(huge_number("<a b=\"c\"/>", &none, &mut rng).is_none(), "no number in the part");
}

#[test]
fn a_nest_is_balanced_and_as_deep_as_it_says() {
    let mut rng = Rng::new(9);
    let (text, _) = nest(SAMPLE, &PROFILE, &mut rng).unwrap();
    let tags = scan(&text);
    let (opens, closes) = (tags.iter().filter(|t| t.kind == Kind::Open).count(), tags.iter().filter(|t| t.kind == Kind::Close).count());
    assert_eq!(opens, closes, "balanced");
    assert!(opens >= 2 * 64);
}

#[test]
fn a_loop_ring_closes_on_itself_and_a_chain_links_each_item_to_the_next() {
    let mut rng = Rng::new(4);
    let (text, _) = reference_loop(SAMPLE, &PROFILE, &mut rng).unwrap();
    let tags = scan(&text);
    let looped: Vec<&str> = tags.iter().filter_map(|t| attr_value(&text, t, "LineStyle")).collect();
    assert!(!looped.is_empty() && looped.iter().all(|v| *v == "1" || *v == "2"));
    let (text, line) = chain(SAMPLE, &PROFILE, &mut rng).unwrap();
    assert!(line.starts_with("a chain of "));
    assert!(text.contains("<Link ID=\"0\" To=\"1\"/>"));
}

#[test]
fn edits_that_fall_off_the_text_or_inside_a_character_are_not_made() {
    assert_eq!(apply("héllo", vec![Edit { start: 2, end: 3, with: "x".into() }]), "héllo");
    assert_eq!(apply("abc", vec![Edit { start: 9, end: 10, with: "x".into() }]), "abc");
    assert_eq!(apply("abc", vec![Edit { start: 1, end: 2, with: "XY".into() }, Edit { start: 0, end: 0, with: ">".into() }]), ">aXYc");
}
