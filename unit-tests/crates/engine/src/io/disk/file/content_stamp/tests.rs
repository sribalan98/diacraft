use super::*;

/// The content stamp that is pending keeps the document the drawing was read as, makes the stamp from it once, and lets go of it: the clones of a file share the cell.
#[test]
fn a_pending_stamp_keeps_the_document_makes_the_stamp_from_it_once_and_lets_go_of_it() {
    let doc = Arc::new(Document::new_blank());
    let pending = ContentStamp::pending();
    let clone = pending.clone();
    assert!(pending.is_pending() && pending.read_model().is_none(), "nothing is kept until the session gives the document");
    pending.keep(Arc::clone(&doc));
    pending.keep(Arc::new(Document::new_blank()));
    assert!(Arc::ptr_eq(&clone.read_model().expect("kept"), &doc), "the first document kept is kept, and a clone sees it");
    assert_eq!(Arc::strong_count(&doc), 2, "the document and the one the cell keeps");
    let mut made = 0;
    let stamp = Stamp(7);
    assert_eq!(
        pending.resolve(|read| {
            made += 1;
            assert!(std::ptr::eq(read, &*doc), "made from the document that was kept");
            Some(stamp)
        }),
        Some(stamp)
    );
    assert_eq!(made, 1);
    assert!(!pending.is_pending() && !clone.is_pending(), "made for every clone");
    assert!(pending.read_model().is_none(), "the document is let go of");
    assert_eq!(Arc::strong_count(&doc), 1, "and nothing holds it any more");
    assert_eq!(clone.resolve(|_| unreachable_stamp()), Some(stamp), "asked again: the answer, and no second pass");
    assert_eq!((pending.value(), clone.value()), (Some(stamp), Some(stamp)));
}

fn unreachable_stamp() -> Option<Stamp> {
    panic!("a stamp that is made is not made again")
}

/// A stamp pending that was given no document is none for good, one that cannot be made is none and lets go of the document, and a stamp that is known or none keeps nothing.
#[test]
fn a_pending_stamp_with_no_document_or_that_cannot_be_made_is_none_and_a_known_one_keeps_nothing() {
    let bare = ContentStamp::pending();
    assert_eq!(bare.resolve(|_| unreachable_stamp()), None);
    assert!(!bare.is_pending());
    let doc = Arc::new(Document::new_blank());
    let failing = ContentStamp::pending();
    failing.keep(Arc::clone(&doc));
    assert_eq!(failing.resolve(|_| None), None);
    assert!(!failing.is_pending() && failing.read_model().is_none());
    assert_eq!(Arc::strong_count(&doc), 1, "the document is let go of when the pass could not be made");
    let known = ContentStamp::known(Some(Stamp(9)));
    known.keep(Arc::clone(&doc));
    assert!(known.read_model().is_none() && !known.is_pending());
    assert_eq!(Arc::strong_count(&doc), 1, "a stamp that is known keeps nothing");
    let none = ContentStamp::none();
    none.keep(Arc::clone(&doc));
    assert!(none.read_model().is_none() && !none.is_pending() && none.value().is_none());
    assert_eq!(
        format!("{:?} {:?} {:?}", none, ContentStamp::pending(), known),
        "ContentStamp(none) ContentStamp(pending) ContentStamp(Some(Stamp(9)))"
    );
}
