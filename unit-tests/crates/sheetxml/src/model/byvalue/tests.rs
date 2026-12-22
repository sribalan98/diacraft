use diacraft_doc::{Cell, Value};

use super::*;

impl<'a> Classifier<'a> {
    fn colliding() -> Classifier<'a> {
        Classifier { collide: crate::fault::Collide(true), ..Classifier::new() }
    }
}

fn section(y: &str) -> Arc<Section> {
    let mut s = Section::new("Geometry", Some(0));
    let mut row = Row { ix: Some(1), ..Row::default() };
    row.cells.insert("Y".into(), Cell::constant(Value::from_text(y)));
    s.rows.push(Arc::new(row));
    Arc::new(s)
}

fn sheet_with(sections: Vec<Arc<Section>>) -> Arc<Sheet> {
    Arc::new(Sheet { sections, ..Sheet::default() })
}

#[test]
fn the_comparison_and_not_the_key_decides_when_every_key_agrees() {
    // Eight different sections and their repeats, all under one key: each repeat is in the class of its own twin and in no other's, as far as the key has room, and no
    // class ever holds two sections that differ.
    let originals: Vec<Arc<Section>> = (0..8).map(|i| section(&i.to_string())).collect();
    let twins: Vec<Arc<Section>> = (0..8).map(|i| section(&i.to_string())).collect();
    let mut classes = Classifier::colliding();
    let sheets: Vec<Arc<Sheet>> = originals.iter().chain(&twins).map(|s| sheet_with(vec![Arc::clone(s)])).collect();
    for s in &sheets {
        classes.place(s);
    }
    let by = |s: &Arc<Section>| {
        let addr = Arc::as_ptr(s).addr();
        classes.by_addr.get(&addr).copied().unwrap()
    };
    // Whatever the class of two sections, they are equal when the classes are.
    let all: Vec<&Arc<Section>> = originals.iter().chain(&twins).collect();
    for a in &all {
        for b in &all {
            if by(a) == by(b) {
                assert_eq!(***a, ***b, "one class, two different sections");
            }
        }
    }
    // The first four distinct units (the room of a key) are shared with their twins; the others are not entered and are each their own class.
    for i in 0..BUCKET_MAX {
        assert_eq!(by(&originals[i]), by(&twins[i]), "unit {i}");
    }
    for i in BUCKET_MAX..8 {
        assert_ne!(by(&originals[i]), by(&twins[i]), "unit {i} was past the key's room");
    }
}

#[test]
fn two_sheets_are_equal_only_when_their_raw_attributes_and_their_kept_nodes_are() {
    // The attributes a sheet's element had that the model has no field for, and the nodes it kept, are part of what it is. Each is a guard of its own:
    // two sheets that differ only in one of them are two sheets, though their keys (which do not hash them) agree.
    let plain = Sheet::default();
    let mut raw = Sheet::default();
    raw.raw.push("UniqueID", "{1}");
    let mut kept = Sheet::default();
    kept.passthrough.push(0, diacraft_doc::RawNode::Text(Arc::from("a node of a newer build")));
    let none: &[usize] = &[];
    assert!(equal_sheets(&plain, none, &Sheet::default(), none), "equal in everything");
    assert!(!equal_sheets(&plain, none, &raw, none), "a raw attribute tells them apart");
    assert!(!equal_sheets(&raw, none, &plain, none));
    assert!(!equal_sheets(&plain, none, &kept, none), "a kept node tells them apart");
    assert!(!equal_sheets(&kept, none, &plain, none));
    assert!(equal_sheets(&raw, none, &raw.clone(), none));
    assert!(equal_sheets(&kept, none, &kept.clone(), none));
    // And a different class of sections is another sheet.
    assert!(!equal_sheets(&plain, &[1], &Sheet::default(), &[2]));
    assert_eq!(sheet_key(&plain, none), sheet_key(&raw, none), "the key does not see them: the comparison does");
}

#[test]
fn sheets_are_told_apart_by_comparison_when_every_key_agrees() {
    let one = section("1");
    let two = section("2");
    let mut classes = Classifier::colliding();
    let (a, b, c) = (sheet_with(vec![Arc::clone(&one)]), sheet_with(vec![Arc::clone(&two)]), sheet_with(vec![section("1")]));
    for s in [&a, &b, &c] {
        classes.place(s);
    }
    let class = |s: &Arc<Sheet>| classes.by_addr[&Arc::as_ptr(s).addr()];
    assert_eq!(class(&a), class(&c), "equal sections, equal sheets");
    assert_ne!(class(&a), class(&b));
    let done = classes.finish();
    assert_eq!(done.held.values().copied().max(), Some(2));
}
