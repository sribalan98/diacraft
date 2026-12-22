use super::super::super::fingerprint::{name_fp, text_fp};
use super::super::*;
use crate::ext::fingerprint::OutlineFp;
use crate::ext::tier3::tests::*;
use std::collections::HashMap;

/// A removal is judged by its key like the item it removes: a removed text is stale when the text's outputs changed.
#[test]
fn a_removal_is_stale_with_the_outputs_it_removed_and_goes_with_it() {
    let mut t = Tier2 {
        gone: vec![Gone::Text, Gone::Name, Gone::Cell("EndArrow".to_owned()), Gone::Section(SectionKey::new("Geometry", Some(1)))],
        ..Tier2::default()
    };
    let natives = Natives {
        outline: Some(whole(9)),
        text: Some(text_fp("x")),
        format: None,
        foreign: None,
        name: Some(name_fp(None)),
        cells: HashMap::from([("EndArrow".to_owned(), fp(3))]),
    };
    with(&mut t, &Key::Text, fp(7));
    with(&mut t, &Key::Name, name_fp(None));
    with(&mut t, &Key::Cell("EndArrow".to_owned()), fp(3));
    with(&mut t, &outline_key(Some(1)), fp(8));
    let v = judge(&mut t, &natives, &Sheet::default());
    let stale: HashSet<Key> = v.stale.into_iter().collect();
    assert_eq!(stale, HashSet::from([Key::Text, outline_key(Some(1))]));
    assert_eq!(t.gone, vec![Gone::Name, Gone::Cell("EndArrow".to_owned())]);
}

/// Natives are "the name alone" when the fingerprint of `draw:name` is all they hold.
#[test]
fn natives_that_hold_no_more_than_the_name_are_the_name_alone() {
    let name = Some(fp(1));
    assert!(Natives { name, ..Natives::default() }.is_name_only());
    assert!(Natives::default().is_name_only(), "none at all is no more than the name");
    assert!(!Natives { name, outline: Some(whole(1)), ..Natives::default() }.is_name_only());
    assert!(!Natives { name, text: Some(fp(2)), ..Natives::default() }.is_name_only());
    assert!(!Natives { name, cells: HashMap::from([("EndArrow".to_owned(), fp(3))]), ..Natives::default() }.is_name_only());
}

/// A save that writes a custom shape's path and nothing else of the outline makes the outline's fingerprint again from the new path and the file's other parts
/// (the probe: an outline edit in DiaCraft, then the path edited in LibreOffice); any other write of the outline, or another kind of element,
/// takes it out.
#[test]
fn a_path_written_gives_the_outline_again_from_the_new_path_and_the_parts_left() {
    use super::super::super::fingerprint::{join_outline, path_part};
    let (was, natives) = full();
    let new_path = path_part("M 0 0 L 9 9 Z N");
    let parts = natives.outline.unwrap();
    let wanted = join_outline(OutlineKind::Custom, new_path, parts.modifiers, parts.rest).text();
    assert_ne!(wanted, parts.whole.text());
    let mut t = was.clone();
    restamp(&mut t, &was, Some(&natives), OutlineNow::Path(new_path));
    assert_eq!(t.fps.get("fp-master"), Some(&wanted));
    assert_eq!(t.fps.get("fp-s-Geometry-0"), Some(&wanted));
    // Not when the element is not a custom shape's, or when there are no natives.
    let other = Natives { outline: Some(OutlineFp { kind: OutlineKind::Path, ..parts }), ..natives.clone() };
    for (natives, what) in [(Some(&other), "a path element"), (None, "no natives")] {
        let mut t = was.clone();
        restamp(&mut t, &was, natives, OutlineNow::Path(new_path));
        assert!(!t.fps.contains_key("fp-master") && !t.fps.contains_key("fp-s-Geometry-0"), "{what}");
    }
    // The file's outline when the save does not write it, and none when it writes it in a way not known.
    let mut t = was.clone();
    restamp(&mut t, &was, Some(&natives), OutlineNow::File);
    assert_eq!(t.fps.get("fp-master"), Some(&parts.whole.text()));
    restamp(&mut t, &was, Some(&natives), OutlineNow::Unknown);
    assert!(!t.fps.contains_key("fp-master"));
}
