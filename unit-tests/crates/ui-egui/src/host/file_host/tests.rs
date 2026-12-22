use super::*;

#[test]
fn a_name_is_one_file_name_and_never_a_path() {
    assert_eq!(safe_name("plan.vsdx"), "plan.vsdx");
    assert_eq!(safe_name("../../etc/passwd"), ".._.._etc_passwd");
    assert_eq!(safe_name("a\\b/c.odg"), "a_b_c.odg");
    assert_eq!(safe_name("tab\there\u{0}.diacraft"), "tab_here_.diacraft");
    assert_eq!(safe_name(""), "file");
    assert_eq!(safe_name("..."), "file");
    assert_eq!(safe_name("   "), "file");
    assert_eq!(safe_name("  x.png  "), "x.png");
}

#[test]
fn a_long_name_is_cut_in_its_stem_and_keeps_its_extension() {
    let long = format!("{}.vsdx", "é".repeat(400));
    let name = safe_name(&long);
    assert!(name.len() <= NAME_BYTES, "{}", name.len());
    assert!(name.ends_with(".vsdx"), "{name}");
    assert!(name.starts_with('é'));
    let no_extension = safe_name(&"x".repeat(1000));
    assert_eq!(no_extension.len(), NAME_BYTES);
    let odd_dot = safe_name(&format!("{}.{}", "y".repeat(300), "z".repeat(100)));
    assert!(odd_dot.len() <= NAME_BYTES, "a long 'extension' is no extension: {}", odd_dot.len());
}

#[test]
fn two_places_for_one_name_are_two_paths() {
    let (a, b) = (place("plan.vsdx"), place("plan.vsdx"));
    assert_ne!(a, b);
    assert_eq!(a.file_name().and_then(|n| n.to_str()), Some("plan.vsdx"));
    assert_eq!(b.extension().and_then(|n| n.to_str()), Some("vsdx"));
    assert!(a.starts_with("/web/"));
    assert_eq!(a.components().count(), 4, "the root, `web`, a number and the name: {a:?}");
}

fn request() -> SaveRequest {
    SaveRequest {
        name: "Drawing1.diacraft".to_owned(),
        kinds: vec![
            SaveKind { label: "DiaCraft drawing (.diacraft)", extension: "diacraft" },
            SaveKind { label: "OpenDocument drawing (.odg)", extension: "odg" },
            crate::files::save_kinds::kind_of("vsdx").unwrap(),
        ],
        directory: None,
    }
}

#[test]
fn the_card_starts_on_the_kind_the_name_has_and_a_kind_chosen_changes_the_extension() {
    let mut card = NameCard::new(Purpose::Save, request());
    assert_eq!((card.kind, card.name.as_str()), (0, "Drawing1.diacraft"));
    card.choose_kind(2);
    assert_eq!((card.kind, card.name.as_str()), (2, "Drawing1.vsdx"));
    card.choose_kind(1);
    assert_eq!(card.name, "Drawing1.odg");
    // A name with an extension that is none of the kinds' gets the kind's added.
    card.name = "my.plan".to_owned();
    assert_eq!(card.kind_named(), None);
    card.choose_kind(2);
    assert_eq!(card.name, "my.plan.vsdx");
    let named_odg = NameCard::new(Purpose::Save, SaveRequest { name: "x.ODG".to_owned(), ..request() });
    assert_eq!(named_odg.kind, 1, "in any case");
}

#[test]
fn the_name_the_card_gives_has_a_type_of_the_kinds() {
    let mut card = NameCard::new(Purpose::Save, request());
    assert_eq!(card.answer().as_deref(), Some("Drawing1.diacraft"));
    card.name = "plan".to_owned();
    card.kind = 2;
    assert_eq!(card.answer().as_deref(), Some("plan.vsdx"), "no type: the chosen kind's");
    card.name = "plan.".to_owned();
    assert_eq!(card.answer().as_deref(), Some("plan.vsdx"));
    card.name = "plan.odg".to_owned();
    assert_eq!(card.answer().as_deref(), Some("plan.odg"), "a type of the kinds: as typed");
    for empty in ["", "   ", ".", "..."] {
        card.name = empty.to_owned();
        assert_eq!(card.answer(), None, "{empty:?}");
    }
}
