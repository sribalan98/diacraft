use super::*;

#[test]
fn every_class_has_a_bit_an_id_that_is_its_own_and_words() {
    let mut seen = 0u32;
    let mut ids = std::collections::HashSet::new();
    for class in ALL {
        assert_eq!(seen & class.bit(), 0, "{class:?} has a bit of its own");
        seen |= class.bit();
        assert!(ids.insert(class.id()), "{class:?}: the id is its own");
        assert_eq!(Class::of_id(class.id()), Some(class));
        assert!(class.id().bytes().all(|b| b.is_ascii_lowercase() || b == b'-'), "{}", class.id());
        assert!(!class.label().is_empty() && class.words(2).starts_with("2 "));
    }
    assert_eq!(ALL.len(), 26);
    assert_eq!(Class::of_id("no such class"), None);
}

#[test]
fn the_words_follow_the_number() {
    assert_eq!(Class::Formulas.words(1), "1 formula is lost");
    assert_eq!(Class::Formulas.words(5), "5 formulas are lost");
    assert_eq!(Class::Pictures.words(1), "1 picture is missing or differs");
    assert_eq!(Class::Pages.words(1), "1 page differs");
    assert_eq!(Class::ShapeNumbers.words(1), "1 shape has another number");
    assert_eq!(Class::ShapeNumbers.words(2), "2 shapes have another number");
}
