use super::plan::pages_moved;

#[test]
fn pages_are_moved_when_the_places_they_had_do_not_rise() {
    assert!(!pages_moved(&[]));
    assert!(!pages_moved(&[Some(0), Some(1), Some(2)]), "the order the file has");
    assert!(pages_moved(&[Some(1), Some(0)]), "two pages that changed places");
    assert!(pages_moved(&[Some(0), Some(2), Some(1)]), "one of three taken back");
    // A page that is new (`None`) or taken out (a place no page of the model has) says nothing of the order of the others.
    assert!(!pages_moved(&[None, Some(0), None, Some(2), Some(3)]));
    assert!(pages_moved(&[None, Some(3), None, Some(2)]));
    assert!(!pages_moved(&[None, None]));
}
