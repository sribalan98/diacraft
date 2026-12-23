use std::sync::Arc;

use diacraft_doc::{Document, Page, RawNode, Shape, ShapeList};

use super::*;
use crate::model::MemBlobs;

const CHILD_WORDS: &str = "XML items in one element of a part";
const PART_WORDS: &str = "XML items in one part";
const BYTE_WORDS: &str = "bytes in one part as written";
/// A page and a master, each as a stream and as a tree, with the number of the children of its root that are made one by one: the sheet, each shape and each connect.
const PARTS: [(Stream, Tree, usize); 2] = [(page_as_stream, page_as_tree, 4), (master_as_stream, master_as_tree, 4)];

/// What one element or text adds to the counts, as (items, bytes).
type Count = (u64, u64);

type Stream = fn(&mut Encoder<'_>, Option<ChildCap>, &mut dyn PartSink) -> Result<u64, CodecError>;

type Tree = fn(&mut Encoder<'_>) -> Result<(El, u64), CodecError>;

fn page_of(n: u32) -> Page {
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(
        (1..=n)
            .map(|i| {
                let mut s = Shape::new(i);
                s.name = Some(Arc::from("n"));
                Arc::new(s)
            })
            .collect(),
    );
    page
}

/// A page made as a stream with at most `part` items in all and `child` in one child: its items, or the refusal.
fn made(page: &Page, child: u64, part: u64) -> Result<u64, CodecError> {
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    let cap = ChildCap { items: child, what: "XML items in one element of a part", max: child, part };
    let mut sink = ByteSink::new(u64::MAX, ("bytes in one part as written", u64::MAX));
    enc.page_stream(page, Some(cap), &mut sink)
}

#[test]
fn a_part_made_as_a_stream_is_held_to_the_items_a_part_may_have_in_all_though_each_child_is_small() {
    // The format allows a part so many items (6.1), and a page that a reader opens child by child is still one part: its children are small, and it is refused when
    // their sum passes the part's cap, in the words of the part.
    let page = page_of(200);
    let items = made(&page, 1_000, u64::MAX).expect("a page with no cap for the part");
    assert!(items > 400, "each shape is an element with its attributes: {items}");
    assert_eq!(made(&page, 1_000, items), Ok(items), "at exactly the items it has, it is made");
    assert_eq!(
        made(&page, 1_000, items - 1),
        Err(CodecError::Limit { what: "XML items in one part", max: items - 1 }),
        "one item fewer, it is refused"
    );
    // The child's cap is the child's: a part of many small children is not refused by it.
    assert!(made(&page, 40, u64::MAX).is_ok());
    assert_eq!(made(&page, 1, u64::MAX), Err(CodecError::Limit { what: "XML items in one element of a part", max: 1 }));
}

fn long_name() -> Arc<str> {
    Arc::from("n".repeat(crate::model::escape::ATTR_MAX_BYTES + 1))
}

/// A page with one of each thing a stream makes apart: a name too long for an attribute (a child of the root of its own), a sheet, two shapes, a connect, and in the tail a raw
/// attribute and a node that was kept.
fn full_page() -> Page {
    let mut page = page_of(2);
    page.name = long_name();
    Arc::make_mut(&mut page.sheet).raw.push("Extra", "1");
    page.connects.push(Connect { from_sheet: 1, to_sheet: 2, ..Connect::default() });
    page.raw.push("Other", "1");
    page.passthrough.push(0, RawNode::Text(Arc::from("kept")));
    page
}

/// The master of [`full_page`].
fn full_master() -> Master {
    let page = full_page();
    Master {
        id: 1,
        name: Some(page.name),
        sheet: page.sheet,
        shapes: page.shapes,
        connects: page.connects,
        raw: page.raw,
        passthrough: page.passthrough,
        ..Master::default()
    }
}

fn page_as_stream(enc: &mut Encoder<'_>, cap: Option<ChildCap>, sink: &mut dyn PartSink) -> Result<u64, CodecError> {
    enc.page_stream(&full_page(), cap, sink)
}

fn page_as_tree(enc: &mut Encoder<'_>) -> Result<(El, u64), CodecError> {
    enc.page_part(&full_page())
}

fn master_as_stream(enc: &mut Encoder<'_>, cap: Option<ChildCap>, sink: &mut dyn PartSink) -> Result<u64, CodecError> {
    enc.master_stream(&full_master(), cap, sink)
}

fn master_as_tree(enc: &mut Encoder<'_>) -> Result<(El, u64), CodecError> {
    enc.master_part(&full_master())
}

/// The counts of `node` and of what is in it, in the order the encoder takes them: what an element holds before the element.
fn counts_of(node: &Node, into: &mut Vec<Count>) {
    match node {
        Node::El(e) => {
            for child in &e.children {
                counts_of(child, into);
            }
            into.push((1 + e.attrs.len() as u64, element_floor(e)));
        }
        Node::Text(text) => into.push((1, text.len() as u64)),
        other => panic!("the writer makes no such node: {other:?}"),
    }
}

/// The counts of the children of the root in the order a stream makes them, from the tree of the part: the head (the long field, then the root itself), each of the `each` children that are
/// made one by one, and the tail, which is one child.
fn units(tree: Tree, each: usize) -> Vec<Vec<Count>> {
    let mut blobs = MemBlobs::new();
    let (root, _) = tree(&mut Encoder::new(&mut blobs)).expect("a part with no caps of the test");
    assert_eq!(root.children.len(), 1 + each + 2, "the long name, the children made one by one, and the two of the tail");
    let counted = |nodes: &[Node]| {
        let mut counts = Vec::new();
        for node in nodes {
            counts_of(node, &mut counts);
        }
        counts
    };
    let mut head = counted(&root.children[..1]);
    head.push((1 + root.attrs.len() as u64, element_floor(&root)));
    let mut units = vec![head];
    units.extend(root.children[1..=each].iter().map(|node| counted(std::slice::from_ref(node))));
    units.push(counted(&root.children[1 + each..]));
    units
}

fn items_of(unit: &[Count]) -> u64 {
    unit.iter().map(|count| count.0).sum()
}

fn bytes_of(unit: &[Count]) -> u64 {
    unit.iter().map(|count| count.1).sum()
}

fn stream_made(stream: Stream, child: u64, part: u64, bytes: u64) -> Result<u64, CodecError> {
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    enc.set_byte_cap(bytes, BYTE_WORDS, bytes);
    let cap = ChildCap { items: child, what: CHILD_WORDS, max: child, part };
    let mut sink = ByteSink::new(u64::MAX, (BYTE_WORDS, u64::MAX));
    stream(&mut enc, Some(cap), &mut sink)
}

fn tree_made(tree: Tree, items: u64, bytes: u64) -> Result<u64, CodecError> {
    let mut blobs = MemBlobs::new();
    let mut enc = Encoder::new(&mut blobs);
    enc.set_cap(items, PART_WORDS, items);
    enc.set_byte_cap(bytes, BYTE_WORDS, bytes);
    tree(&mut enc).map(|(_, items)| items)
}

#[test]
fn a_stream_refuses_the_first_child_that_passes_the_items_of_one_child_or_takes_the_part_past_its_own() {
    for (stream, tree, each) in PARTS {
        let units = units(tree, each);
        let total: u64 = units.iter().map(|unit| items_of(unit)).sum();
        let biggest = units.iter().map(|unit| items_of(unit)).max().unwrap_or(0);
        for child in 0..=biggest + 1 {
            for part in 0..=total + 1 {
                let mut all = 0;
                let mut expected = Ok(total);
                for unit in &units {
                    if items_of(unit) > child {
                        expected = Err(CodecError::Limit { what: CHILD_WORDS, max: child });
                        break;
                    }
                    all += items_of(unit);
                    if all > part {
                        expected = Err(CodecError::Limit { what: PART_WORDS, max: part });
                        break;
                    }
                }
                assert_eq!(stream_made(stream, child, part, u64::MAX), expected, "child {child}, part {part}");
            }
        }
    }
}

#[test]
fn a_stream_is_held_to_the_bytes_of_the_part_and_reports_the_limit_of_the_child_that_passes_first() {
    for (stream, tree, each) in PARTS {
        let units = units(tree, each);
        let total: u64 = units.iter().map(|unit| items_of(unit)).sum();
        let biggest = units.iter().map(|unit| items_of(unit)).max().unwrap_or(0);
        let all_bytes: u64 = units.iter().map(|unit| bytes_of(unit)).sum();
        // The bytes counted after each element or text: the caps at which the answer changes.
        let marks: Vec<u64> = units
            .iter()
            .flatten()
            .scan(0, |sum, count| {
                *sum += count.1;
                Some(*sum)
            })
            .collect();
        for cap in marks.iter().flat_map(|&mark| [mark - 1, mark]) {
            for child in 1..=biggest {
                let by_items = units.iter().position(|unit| items_of(unit) > child);
                let by_bytes = units
                    .iter()
                    .scan(0, |sum, unit| {
                        *sum += bytes_of(unit);
                        Some(*sum)
                    })
                    .position(|sum| sum > cap);
                let items_error = Err(CodecError::Limit { what: CHILD_WORDS, max: child });
                let bytes_error = Err(CodecError::Limit { what: BYTE_WORDS, max: cap });
                let expected = match (by_items, by_bytes) {
                    (None, None) => Ok(total),
                    (Some(_), None) => items_error,
                    (None, Some(_)) => bytes_error,
                    (Some(i), Some(b)) if i < b => items_error,
                    (Some(i), Some(b)) if b < i => bytes_error,
                    // Both in one child: the order of its elements decides, which the test of the items holds.
                    _ => continue,
                };
                assert_eq!(stream_made(stream, child, u64::MAX, cap), expected, "child {child}, bytes {cap} of {all_bytes}");
            }
        }
    }
}

#[test]
fn a_tree_is_held_to_the_items_and_the_bytes_of_the_whole_part() {
    for (_, tree, each) in PARTS {
        let units = units(tree, each);
        let total: u64 = units.iter().map(|unit| items_of(unit)).sum();
        let bytes: u64 = units.iter().map(|unit| bytes_of(unit)).sum();
        assert_eq!(tree_made(tree, total, bytes), Ok(total), "at exactly what it has, it is made");
        assert_eq!(tree_made(tree, total - 1, u64::MAX), Err(CodecError::Limit { what: PART_WORDS, max: total - 1 }));
        assert_eq!(tree_made(tree, u64::MAX, bytes - 1), Err(CodecError::Limit { what: BYTE_WORDS, max: bytes - 1 }));
    }
}

#[test]
fn the_root_of_the_document_part_is_counted_last_its_items_before_its_bytes() {
    let doc = Document::new_blank();
    let made = |items: u64, bytes: u64| {
        let mut blobs = MemBlobs::new();
        let mut enc = Encoder::new(&mut blobs);
        enc.set_cap(items, PART_WORDS, items);
        enc.set_byte_cap(bytes, BYTE_WORDS, bytes);
        enc.document_part(&doc).map(|(_, items)| (items, enc.part_bytes()))
    };
    let (items, bytes) = made(u64::MAX, u64::MAX).expect("a part with no caps of the test");
    assert_eq!(made(items, bytes), Ok((items, bytes)));
    assert_eq!(made(items - 1, u64::MAX), Err(CodecError::Limit { what: PART_WORDS, max: items - 1 }));
    assert_eq!(made(u64::MAX, bytes - 1), Err(CodecError::Limit { what: BYTE_WORDS, max: bytes - 1 }));
    assert_eq!(
        made(items - 1, bytes - 1),
        Err(CodecError::Limit { what: PART_WORDS, max: items - 1 }),
        "both passed by the root: its items are counted first"
    );
}
