use super::*;
use crate::door::xml::{CellNames, Profile};

fn seed() -> Seed {
    let page = r#"<Shapes><Shape ID="1" LineStyle="2" W="3cm"><Cell N="Width" V="2" F="Height"/><Cell N="Height" V="1"/></Shape><Shape ID="2" LineStyle="1"/></Shapes>"#;
    let archive = Archive {
        entries: vec![
            Entry::new("mimetype", b"application/test".to_vec(), false),
            Entry::new("page.xml", page.as_bytes().to_vec(), true),
            Entry::new("other.xml", b"<o a=\"1\"/>".to_vec(), true),
            Entry::new("pic.png", vec![1, 2, 3, 4], false),
        ],
    };
    Seed {
        name: "unit",
        extension: "zip",
        bytes: archive.honest(),
        archive: Some(archive),
        profile: Profile {
            cell: Some(CellNames { element: "Cell", name: "N", value: "V", formula: "F" }),
            refs: &[("LineStyle", "ID")],
            nest_unit: Some(("<Shape>", "</Shape>")),
            nest_into: &["Shapes"],
            chain: Some(xml::Chain { into: "Shapes", item: |k, _| format!("<Shape ID=\"{}\"/>", 100 + k), modest: &[10, 40], heavy: &[500] }),
            masters: None,
        },
    }
}

#[test]
fn every_class_makes_a_different_file_of_a_seed_that_fits_it_and_says_what_it_did() {
    let seed = seed();
    for class in Class::ALL {
        assert!(class.applies(&seed), "{}", class.name());
        let mut made = 0;
        for case in 0..60 {
            let mut rng = Rng::for_case(11, class.name(), case);
            if let Some(m) = mutate(&seed, class, &mut rng) {
                assert_eq!(m.class, class);
                assert!(!m.detail.is_empty(), "{}", class.name());
                if m.bytes != seed.bytes {
                    made += 1;
                }
            }
        }
        assert!(made >= 30, "{}: only {made} of 60 cases changed the file", class.name());
    }
}

#[test]
fn the_same_stream_makes_the_same_mutant_and_a_class_the_seed_cannot_have_is_not_applied() {
    let seed = seed();
    let one = |case| mutate(&seed, Class::Lie, &mut Rng::for_case(3, "lie", case)).map(|m| (m.bytes, m.detail));
    assert_eq!(one(4), one(4));
    assert_ne!(one(4), one(5));
    let flat = Seed { archive: None, profile: Profile::default(), ..seed.clone() };
    for class in [Class::Duplicate, Class::Remove, Class::Reorder, Class::Rename, Class::Bomb, Class::Lie, Class::Formula, Class::Loop, Class::Chain]
    {
        assert!(!class.applies(&flat), "{}", class.name());
    }
    assert!(mutate(&flat, Class::Lie, &mut Rng::new(1)).is_none());
}

#[test]
fn a_lie_is_read_back_as_a_refusal_or_a_different_archive_and_never_as_the_honest_one() {
    let seed = seed();
    let honest = seed.bytes.clone();
    let mut different = 0;
    for case in 0..80 {
        let m = mutate(&seed, Class::Lie, &mut Rng::for_case(8, "lie", case)).unwrap();
        if m.bytes != honest {
            different += 1;
        }
    }
    assert_eq!(different, 80);
}

#[test]
fn an_xml_mutant_of_a_package_is_a_package_with_true_checksums() {
    let seed = seed();
    for case in 0..30 {
        let m = mutate(&seed, Class::HugeNumber, &mut Rng::for_case(2, "x", case)).unwrap();
        let archive = Archive::parse(&m.bytes).expect("an honest archive of changed entries");
        assert_eq!(archive.entries.len(), 4);
        assert_eq!(archive.entries.first(), seed.archive.as_ref().and_then(|a| a.entries.first()), "the mimetype entry is as it was");
    }
}
