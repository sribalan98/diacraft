use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape};

use super::super::picture_items;
use super::*;
#[test]
fn the_xml_items_of_an_element_are_itself_its_attributes_and_each_node_in_it() {
    let leaf = |name: &str| El { name: name.to_owned(), attrs: vec![("a".to_owned(), "1".to_owned())], children: Vec::new() };
    let el = El {
        name: "x".to_owned(),
        attrs: vec![("a".to_owned(), "1".to_owned()), ("b".to_owned(), "2".to_owned())],
        children: vec![
            Node::El(leaf("y")),
            Node::Text("t".to_owned()),
            Node::Comment("c".to_owned()),
            Node::El(El { name: "z".to_owned(), attrs: Vec::new(), children: vec![Node::El(leaf("w"))] }),
        ],
    };
    // x and its 2 attributes; y and its 1; a text; a comment; z; w and its 1.
    assert_eq!(xml_items(&el), 3 + 2 + 1 + 1 + 1 + 2);
    assert_eq!(xml_items(&El { name: "e".to_owned(), attrs: Vec::new(), children: Vec::new() }), 1);
}

#[test]
fn two_builds_are_the_same_only_when_their_items_and_their_bytes_are() {
    let blob = |bytes: &[u8]| Blob { media_type: "x/y".to_owned(), bytes: Arc::from(bytes) };
    let item = |kind: &str| El { name: "item".to_owned(), attrs: vec![("kind".to_owned(), kind.to_owned())], children: Vec::new() };
    let a = Built { items: vec![item("page")], blobs: vec![blob(b"1")], ..Built::default() };
    let same = Built { items: vec![item("page")], blobs: vec![blob(b"1")], ..Built::default() };
    assert!(same_build(&a, &same));
    assert!(!same_build(&a, &Built { items: vec![item("style")], blobs: vec![blob(b"1")], ..Built::default() }), "an item");
    assert!(!same_build(&a, &Built { items: vec![item("page")], blobs: vec![blob(b"2")], ..Built::default() }), "bytes");
    assert!(!same_build(&a, &Built { items: vec![item("page")], blobs: Vec::new(), ..Built::default() }), "a part less");
    let mut typed = Built { items: vec![item("page")], blobs: vec![blob(b"1")], ..Built::default() };
    typed.blobs[0].media_type = "x/z".to_owned();
    assert!(!same_build(&a, &typed), "the type");
}

fn same_build(a: &Built, b: &Built) -> bool {
    super::super::same(a, b)
}

/// A drawing of one page whose one shape shows an SVG picture that no other `n` gives, with a PNG that stands for it.
fn drawing_of_a_picture(n: u32) -> (Document, HashMap<u32, u32>, Arc<[u8]>) {
    let media = |content_type: &str, bytes: &[u8]| {
        Arc::new(diacraft_doc::Media { part: Arc::from("a"), content_type: Arc::from(content_type), bytes: Arc::from(bytes) })
    };
    let svg = media("image/svg+xml", format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{n}" height="3"/>"#).as_bytes());
    let foreign = diacraft_doc::ForeignData { picture: Some(Arc::clone(&svg)), ..diacraft_doc::ForeignData::default() };
    let shape = Shape { id: 1, kind: diacraft_doc::ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::default() };
    let mut doc = Document::empty();
    let id = doc.add_page(Some("P")).unwrap();
    let slot = doc.pages.iter().position(|p| p.id == id).unwrap();
    Arc::make_mut(doc.pages.get_mut(slot).unwrap()).shapes.push(Arc::new(shape));
    doc.stand_ins.insert(Arc::clone(&svg), media("image/png", &[0x89, b'P', b'N', b'G']), false);
    (doc, HashMap::from([(id, 1)]), Arc::clone(&svg.bytes))
}

#[test]
fn an_original_past_the_most_parts_is_refused_and_one_a_part_holds_already_is_not() {
    let blob = |media_type: &str, bytes: Arc<[u8]>| Blob { media_type: media_type.to_owned(), bytes };
    let filled = |n: usize| (0..n).map(|i| blob("x/y", Arc::from(i.to_le_bytes().to_vec()))).collect::<Vec<_>>();
    let most = super::super::super::MAX_CARRIED_PARTS;
    // One short of the most: the original takes the last part.
    let (doc, uses, _) = drawing_of_a_picture(1);
    let mut b = Built { blobs: filled(most - 1), ..Built::default() };
    picture_items(&doc, &uses, &HashMap::new(), &mut b).unwrap();
    assert_eq!(b.blobs.len(), most);
    // At the most, an original that a part holds already takes none.
    let (doc, uses, original) = drawing_of_a_picture(2);
    let mut blobs = filled(most - 1);
    blobs.push(blob("image/svg+xml", original));
    let mut b = Built { blobs, ..Built::default() };
    picture_items(&doc, &uses, &HashMap::new(), &mut b).unwrap();
    assert_eq!((b.blobs.len(), b.items.len()), (most, 1));
    // At the most, an original that none holds is refused in words.
    let (doc, uses, _) = drawing_of_a_picture(3);
    let mut b = Built { blobs: filled(most), ..Built::default() };
    let refused = picture_items(&doc, &uses, &HashMap::new(), &mut b);
    assert!(matches!(&refused, Err(WriteError::Limit(words)) if words.contains("30,000")), "{refused:?}");
    assert_eq!(b.blobs.len(), most);
}
