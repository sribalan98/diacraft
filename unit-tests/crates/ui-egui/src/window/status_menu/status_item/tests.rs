use super::*;

#[test]
fn the_items_are_fifteen_with_unique_keys_and_names() {
    assert_eq!(StatusItem::ALL.len(), 15);
    for (i, a) in StatusItem::ALL.iter().enumerate() {
        for b in StatusItem::ALL.iter().skip(i + 1) {
            assert_ne!(a.key(), b.key());
            assert_ne!(a.label(), b.label());
        }
        assert_eq!(StatusItem::find(a.key()), Some(*a));
        assert_eq!(StatusItem::find(a.label()), Some(*a));
        assert_eq!(StatusItem::find(&a.label().to_uppercase()), Some(*a));
    }
    assert_eq!(StatusItem::find(""), None);
    assert_eq!(StatusItem::find("ruler"), None);
}
