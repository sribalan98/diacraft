use super::super::tests::{RULE, RULES, S, doc};
use super::*;
use crate::canon::QName;
use crate::canon::names::{Slot, resolve};
use crate::work::Work;

#[test]
fn the_signatures_are_interned_and_matched_by_what_they_say_without_the_name() {
    let (a, b) = (doc(&["x", "y"], "1"), doc(&["p", "q"], "1"));
    let (na, nb) = resolve(&RULES, &a, &b, &mut Work::default()).unwrap().unwrap();
    // Two definitions of one content are one class, whichever names they have: the four are read as the class.
    let class = |n: &Naming<'_>, name: &str| n.classes.iter().find(|(k, _)| k.3 == name).map(|(_, c)| *c);
    assert_eq!([class(&na, "x"), class(&na, "y"), class(&nb, "p"), class(&nb, "q")], [Some(0); 4]);
    assert_eq!(class(&na, "z"), None);
    // A different content has no match: it keeps its name, and no reference reads as its class.
    let c = doc(&["x"], "2");
    let (na, nc) = resolve(&RULES, &a, &c, &mut Work::default()).unwrap().unwrap();
    assert_eq!((class(&na, "x"), class(&nc, "x")), (None, None));
}

#[test]
fn copies_of_a_class_on_one_side_count_as_one() {
    let (a, b) = (doc(&["x", "y", "z"], "1"), doc(&["p"], "1"));
    let (mut na, mut nb) = resolve(&RULES, &a, &b, &mut Work::default()).unwrap().unwrap();
    let rules = [RULE];
    let parent = QName { ns: S, local: "autos" };
    let kinds = |n: &mut Naming<'_>| (0..3).map(|_| n.next_child(&rules, parent).map(|s| matches!(s, Slot::Built(_)))).collect::<Vec<_>>();
    assert_eq!(kinds(&mut na), [Some(true), Some(false), Some(false)], "the first stays, the other two are left out");
    assert_eq!(kinds(&mut nb), [Some(true), None, None]);
    // Unmatched copies are one as well.
    let c = doc(&["x", "y"], "9");
    let (mut nc, _) = resolve(&RULES, &c, &b, &mut Work::default()).unwrap().unwrap();
    assert_eq!(kinds(&mut nc)[..2], [Some(true), Some(false)]);
}
