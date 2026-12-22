use super::super::tests::media;
use super::*;

#[test]
fn a_stand_in_is_found_by_its_own_picture_and_is_no_content() {
    let (a, b) = (media("image/svg+xml", b"<svg/>"), media("image/svg+xml", b"<svg/>"));
    let png = media("image/png", b"png");
    let mut held = StandIns::default();
    assert!(held.is_empty());
    held.insert(Arc::clone(&a), Arc::clone(&png), true);
    assert_eq!(held.png(&a).map(|m| &m.bytes), Some(&png.bytes));
    assert!(held.from_file(&a));
    assert_eq!(held.png(&b), None, "another allocation of the same bytes is another picture");
    assert_eq!(held, StandIns::default(), "a cache is not content");
    assert_eq!((held.bytes(), StandIns::default().bytes(), StandIns::default().address()), (3, 0, None));
    assert_eq!(held.clone().address(), held.address());
    // A replaced PNG counts once, and one past the bytes or the entries is not kept.
    held.insert_within(Arc::clone(&a), media("image/png", b"pngs"), false, (1, 4));
    assert_eq!((held.bytes(), held.from_file(&a)), (4, false));
    held.insert_within(Arc::clone(&b), media("image/png", b""), false, (1, 4));
    assert_eq!(held.png(&b), None, "no room for another entry");
    held.insert_within(Arc::clone(&a), media("image/png", b"pngs!"), false, (1, 4));
    assert_eq!(held.png(&a).map(|m| m.bytes.len()), Some(4), "no room for more bytes");
}
