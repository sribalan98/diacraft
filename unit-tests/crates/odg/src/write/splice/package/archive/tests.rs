use super::super::super::package::archive::*;

const TWICE: &str = r#"<a x="1" x="2"/>"#;

fn why(r: Result<(), WriteError>) -> String {
    match r {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("expected a refusal of the check, got {other:?}"),
    }
}

/// Each XML part the save changes or adds is looked through, in the order of the names, and a part that is no XML by its name is not read as markup.
#[test]
fn the_xml_parts_a_save_changes_or_adds_are_looked_through_and_the_others_are_not() {
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let none = Changes::default();
    assert!(check_names(&none, &limits, &mut work).is_ok());
    // A replaced part of any case of `.xml`, and an added one, with a tag that names an attribute twice, is refused, and the words say which part.
    for name in ["content.xml", "META-INF/manifest.xml", "DiaCraft/document.xml", "styles.XML"] {
        let mut changes = Changes::default();
        changes.replace.insert(name.to_owned(), TWICE.as_bytes().to_vec());
        assert!(why(check_names(&changes, &limits, &mut WriteWork::default())).contains(name), "replaced {name}");
        let mut changes = Changes::default();
        changes.add.push((name.to_owned(), TWICE.as_bytes().to_vec(), Method::Deflated));
        assert!(why(check_names(&changes, &limits, &mut WriteWork::default())).contains(name), "added {name}");
    }
    // The names are looked at in order, so the part a refusal names does not depend on the map: `a.xml` before `b.xml`.
    let mut changes = Changes::default();
    for name in ["b.xml", "c.xml", "a.xml"] {
        changes.replace.insert(name.to_owned(), TWICE.as_bytes().to_vec());
    }
    assert!(why(check_names(&changes, &limits, &mut WriteWork::default())).contains("a.xml"));
    // What is no XML by its name is not read as markup: a picture, a thumbnail, a part with no extension, a stored media type.
    let mut changes = Changes::default();
    for name in ["Thumbnails/thumbnail.png", "Pictures/image1.png", "mimetype", "README", "x.xml.bak"] {
        changes.replace.insert(name.to_owned(), TWICE.as_bytes().to_vec());
        changes.add.push((name.to_owned(), TWICE.as_bytes().to_vec(), Method::Stored));
    }
    assert!(check_names(&changes, &limits, &mut work).is_ok());
    assert_eq!(work.checked_name_bytes, 0, "none of them was looked at");
}
