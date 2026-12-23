use super::*;
use crate::model::MemBlobs;

use crate::model::share::Share;

pub(super) const HUGE: u64 = u64::MAX / 4;

#[test]
fn the_check_reads_a_master_part_as_an_open_does_from_its_bytes_and_charges_it() {
    // The second pass of a save checks each master part's bytes as it checks each page's.
    use diacraft_doc::{Master, Shape, ShapeList};
    let mut doc = diacraft_doc::Document::empty();
    let mut master = Master { id: 10, ..Master::default() };
    master.shapes = ShapeList::from_vec((1..=20).map(|i| Arc::new(Shape::new(i))).collect());
    doc.masters.push(Arc::new(master));
    let encoded = crate::model::encode(&doc, &mut MemBlobs::new()).expect("a document and a master");
    let (id, tree) = encoded.masters.first().expect("one master part");
    let bytes = diacraft_container::xml::to_bytes(tree, &[], &[], true).expect("the bytes of the part");
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let mut check = Check::begin(&encoded.document, &blobs, &mut budget, &mut notes).expect("a check");
    let before = check.dec.budget.bytes;
    check.master_bytes(&bytes, *id).expect("the master part is read");
    let charged = before - check.dec.budget.bytes;
    assert!(charged > 20 * 100, "twenty shapes are charged: {charged}");
    // A master whose ID is not the list's is damage, as it is of a tree; a page's bytes are no master.
    let wrong = check.master_bytes(&bytes, id + 1);
    assert_eq!(wrong, Err(CodecError::malformed("master", "a master part whose ID is not the one the list gives")));
    let page = check.master_bytes(b"<page/>", *id);
    assert!(matches!(page, Err(CodecError::Malformed { .. })), "{page:?}");
}

/// A document whose own sheet is a path of `rows` rows of one cell each: a document part of many items (about eight a row).
fn document_with_rows(rows: u32) -> diacraft_doc::Document {
    use diacraft_doc::{Cell, Row, Section, Value};
    let mut doc = diacraft_doc::Document::empty();
    let mut section = Section::new("Geometry", Some(0));
    for i in 0..rows {
        let mut row = Row { row_type: Some(Arc::from("LineTo")), ix: Some(i + 1), ..Row::default() };
        row.cells.insert("X".into(), Cell::constant(Value::from_text(&i.to_string())));
        section.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut doc.sheet).sections.push(Arc::new(section));
    doc
}

#[test]
fn the_check_holds_back_the_document_parts_tree_beyond_what_is_free_as_the_open_does_and_gives_it_back_when_it_is_done() {
    // The second pass of a save reads the parts as an open does, and an open holds the document part's tree while the pages are read; a check that
    // did not passed drawings whose model, with that tree, is past the pool that the open then refuses.
    let doc = document_with_rows(60_000);
    let encoded = crate::model::encode(&doc, &mut MemBlobs::new()).expect("a document part");
    let items = crate::model::save::items_and_depth(&encoded.document).0;
    assert!(items > crate::model::OPEN_DOCUMENT_FREE_ITEMS + 100_000, "a document part of more items than are free: {items}");
    let held = (items - crate::model::OPEN_DOCUMENT_FREE_ITEMS) * crate::model::cost::TREE_ITEM_BYTES;
    let blobs = MemBlobs::new();
    // What the document costs the model, without a tree held back: the open's budget after the document part.
    let (mut open, mut notes) = (Budget::new(HUGE, HUGE, 0), Vec::new());
    crate::model::decode(&encoded.document, &[], &[], &blobs, &mut open, &mut notes).expect("an open");
    let cost = HUGE - open.bytes;
    // The check of the same document at a pool that holds the model and not the tree: the open refuses it, and so must the check.
    let tight = |pool: u64| {
        let mut budget = Budget::new(HUGE, pool, 0);
        let mut notes = Vec::new();
        let opened = crate::model::decode(&encoded.document, &[], &[], &blobs, &mut budget, &mut notes).map(drop);
        let mut budget = Budget::new(HUGE, pool, 0);
        let mut notes = Vec::new();
        let checked = Check::begin(&encoded.document, &blobs, &mut budget, &mut notes).and_then(Check::finish);
        (opened, checked)
    };
    let edge = cost + held;
    assert_eq!(tight(edge), (Ok(()), Ok(())), "a pool of the model and the tree holds both");
    let (opened, checked) = tight(edge - 1);
    assert!(matches!(opened, Err(CodecError::Limit { what: "bytes of the model in memory", .. })), "the open: {opened:?}");
    assert_eq!(checked, opened, "one byte short of the model and the tree, the check says what the open does");
    // The tree is held for as long as the check runs and given back when it is done.
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, 0), Vec::new());
    let check = Check::begin(&encoded.document, &blobs, &mut budget, &mut notes).expect("a check");
    assert_eq!(check.dec.budget.bytes - check.dec.budget.room(), held, "the tree is held back beyond what is free");
    check.finish().expect("done");
    assert_eq!(budget.bytes, budget.room(), "given back");
}

// ----------------------------------------------------------------------------------------------------------------------------- a collision of keys

/// A page of `shapes` shapes whose sheet is one of `kinds` different ones, in turn: each has a cell of its own and a section that is the same for all of its kind.
pub(super) fn page_of_kinds(kinds: usize, shapes: usize) -> El {
    let body: String = (0..shapes)
        .map(|i| {
            let k = i % kinds;
            format!(
                "<d:shape id=\"{}\"><d:sheet><d:Cell N=\"PinX\" V=\"{k}\"/><d:Section N=\"User\"><d:Cell N=\"A\" V=\"{k}\"/></d:Section></d:sheet></d:shape>",
                i + 1
            )
        })
        .collect();
    parsed(&format!("<d:page xmlns:d=\"{URN}\" id=\"1\">{body}</d:page>"))
}

/// The page `tree` read by a decode that shares as `share` says, and what it spent: its bytes and its items.
pub(super) fn read_with(share: Share, tree: &El) -> (Page, u64, u64) {
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    dec.share = share;
    let page = dec.read_page(tree, 1).expect("a page");
    (page, HUGE - budget.bytes, HUGE - budget.items)
}

#[test]
fn a_decode_that_makes_the_document_keeps_the_copy_of_each_unit_and_a_check_keeps_the_cost_of_each_and_nothing_more() {
    assert_eq!(sharing_for(true), Sharing::Keep);
    assert_eq!(sharing_for(false), Sharing::Count);
    // The check of a save is the second: what it reads, it keeps no unit of (a copy of the model beside the model).
    let tree = page_of_kinds(2, 6);
    let document = document_of(&[1], &[]);
    let blobs = MemBlobs::new();
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let mut check = Check::begin(&document, &blobs, &mut budget, &mut notes).unwrap();
    assert_eq!(check.dec.share.mode, Sharing::Count);
    check.page_bytes(&part_bytes(&tree), 1).unwrap();
    assert!(check.dec.share.sheets.len() > 0 && check.dec.share.sections.len() > 0, "the units were entered");
    assert!(check.dec.share.sheets.values_kept() == 0 && check.dec.share.sections.values_kept() == 0, "and none of them is held");
    // The decode of the same page that keeps units holds each of them.
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let mut dec = Dec::new(&mut budget, &mut notes, &blobs);
    dec.read_page(&tree, 1).unwrap();
    assert_eq!(dec.share.mode, Sharing::Keep);
    assert_eq!(dec.share.sheets.values_kept(), dec.share.sheets.len());
    assert_eq!(dec.share.sections.values_kept(), dec.share.sections.len());
}

#[test]
fn a_check_and_an_open_spend_the_same_when_every_key_collides() {
    let tree = page_of_kinds(3, 36);
    let (_, keep_bytes, keep_items) = read_with(Share::colliding(Sharing::Keep), &tree);
    let (_, count_bytes, count_items) = read_with(Share::colliding(Sharing::Count), &tree);
    assert_eq!((count_bytes, count_items), (keep_bytes, keep_items));
}

// ----------------------------------------------------------------------------------------------------------------------------- the save's check

fn parsed(xml: &str) -> El {
    diacraft_container::xml::parse_with(xml.as_bytes(), &diacraft_container::xml::XmlLimits { max_depth: 512, ..Default::default() }).unwrap()
}

pub(super) fn document_of(page_ids: &[u32], master_ids: &[u32]) -> El {
    let d = "diacraft";
    let pages: String = page_ids.iter().map(|id| format!("<{d}:page-ref id=\"{id}\" part=\"pages/page{id}.xml\"/>")).collect();
    let masters: String = master_ids.iter().map(|id| format!("<{d}:master-ref id=\"{id}\" part=\"masters/master{id}.xml\"/>")).collect();
    parsed(&format!("<{d}:document xmlns:{d}=\"{URN}\">{pages}{masters}</{d}:document>"))
}

pub(super) fn part(kind: &str, id: u32, inner: &str) -> El {
    parsed(&format!("<d:{kind} xmlns:d=\"{URN}\" id=\"{id}\">{inner}</d:{kind}>"))
}

/// The bytes of a part, which is what a save checks.
pub(super) fn part_bytes(tree: &El) -> Vec<u8> {
    diacraft_container::xml::to_bytes(tree, &[], &[], true).expect("the bytes of the part")
}

#[test]
fn a_check_refuses_a_page_or_a_master_that_is_not_the_one_the_list_names() {
    let document = document_of(&[1], &[2]);
    let (mut budget, mut notes) = (Budget::new(HUGE, HUGE, HUGE), Vec::new());
    let blobs = MemBlobs::new();
    let mut check = Check::begin(&document, &blobs, &mut budget, &mut notes).unwrap();
    assert_eq!(check.lists().pages, vec![(1, "pages/page1.xml".to_owned())]);
    assert_eq!(check.lists().masters, vec![(2, "masters/master2.xml".to_owned())]);
    assert_eq!(
        check.page_bytes(&part_bytes(&part("page", 9, "")), 1).err(),
        Some(CodecError::malformed("page", "a page part whose ID is not the one the list gives"))
    );
    assert_eq!(
        check.master_bytes(&part_bytes(&part("master", 9, "")), 2).err(),
        Some(CodecError::malformed("master", "a master part whose ID is not the one the list gives"))
    );
    // A part that is not the kind asked for is refused too.
    assert!(check.page_bytes(&part_bytes(&part("master", 1, "")), 1).is_err());
    assert!(check.master_bytes(&part_bytes(&part("page", 2, "")), 2).is_err());
}
