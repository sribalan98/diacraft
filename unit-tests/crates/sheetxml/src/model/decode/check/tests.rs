use diacraft_container::xml::El;

use super::Check;

use crate::model::cost::element_bytes;
use crate::model::decode::tests::{HUGE, document_of, part, part_bytes};
use crate::model::vocab::el;
use crate::model::{Budget, CodecError, DecodeNote, MemBlobs};

/// What a check of the page `tree` and the master `master` costs a budget with everything to spend: its items and its bytes.
fn cost_of_check(document: &El, page: &El, master: &El) -> (u64, u64) {
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let blobs = MemBlobs::new();
    let mut check = Check::begin(document, &blobs, &mut budget, &mut notes).unwrap();
    check.page_bytes(&part_bytes(page), 1).unwrap();
    check.master_bytes(&part_bytes(master), 2).unwrap();
    check.finish().unwrap();
    (HUGE - budget.items, HUGE - budget.bytes)
}

#[test]
fn a_check_reads_each_page_and_master_charges_the_budget_for_it_and_refuses_what_does_not_fit() {
    let document = document_of(&[1], &[2]);
    let page = part("page", 1, "<d:shape id=\"1\"/><d:shape id=\"2\"/>");
    let master = part("master", 2, "<d:shape id=\"3\"/>");
    let (items, bytes) = cost_of_check(&document, &page, &master);
    let attempt = |items: u64, bytes: u64| -> Result<(), CodecError> {
        let (mut budget, mut notes) = (Budget::new(items, bytes, HUGE), Vec::new());
        let blobs = MemBlobs::new();
        let mut check = Check::begin(&document, &blobs, &mut budget, &mut notes)?;
        check.page_bytes(&part_bytes(&page), 1)?;
        check.master_bytes(&part_bytes(&master), 2)?;
        check.finish()
    };
    assert_eq!(attempt(items, bytes), Ok(()), "what it costs is enough");
    // One item or one byte short is refused, and by the budget in words: the page and the master are each charged, so that neither is a call that does nothing.
    assert!(matches!(attempt(items - 1, bytes), Err(CodecError::Limit { what: "items in the drawing", .. })));
    assert!(matches!(attempt(items, bytes - 1), Err(CodecError::Limit { what: "bytes of the model in memory", .. })));
    // The page alone is charged what two shapes cost, and the master alone what one costs.
    let bytes_after = |with_page: bool| {
        let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
        let blobs = MemBlobs::new();
        {
            let mut check = Check::begin(&document, &blobs, &mut budget, &mut notes).unwrap();
            if with_page {
                check.page_bytes(&part_bytes(&page), 1).unwrap();
            }
        }
        HUGE - budget.bytes
    };
    let page_only = bytes_after(true) - bytes_after(false);
    assert!(page_only >= 2 * element_bytes(el::SHAPE), "{page_only}");
}

#[test]
fn what_a_check_lost_is_counted_by_the_end_as_an_item_and_a_note_and_is_refused_when_the_budget_has_no_item_for_it() {
    // A second `ext` in a shape is not read and is counted as unknown.
    let document = document_of(&[1], &[]);
    let page = part("page", 1, "<d:shape id=\"1\"><d:ext/><d:ext/></d:shape>");
    let run = |items: u64| {
        let (mut budget, mut notes) = (Budget::new(items, HUGE, HUGE), Vec::new());
        let blobs = MemBlobs::new();
        let mut check = Check::begin(&document, &blobs, &mut budget, &mut notes)?;
        check.page_bytes(&part_bytes(&page), 1)?;
        check.finish()?;
        Ok::<_, CodecError>(notes)
    };
    let ok = run(HUGE).unwrap();
    assert_eq!(ok, vec![DecodeNote::Unknown { count: 1 }]);
    // The items of the document and the page, and then of the whole check: the note is the one more.
    let items_of = |end: bool| {
        let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
        let blobs = MemBlobs::new();
        let mut check = Check::begin(&document, &blobs, &mut budget, &mut notes).unwrap();
        check.page_bytes(&part_bytes(&page), 1).unwrap();
        if end {
            check.finish().unwrap();
        } else {
            drop(check);
        }
        HUGE - budget.items
    };
    let before_end = items_of(false);
    assert_eq!(items_of(true), before_end + 1, "the note is an item");
    assert!(matches!(run(before_end), Err(CodecError::Limit { what: "items in the drawing", .. })), "no item left for the note");
    assert!(run(before_end + 1).is_ok());
}
