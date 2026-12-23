use diacraft_engine::Session;
use diacraft_engine::doc::{Owner, Resolver, SectionKey, SheetRef};
use serde_json::json;

use super::*;

/// The outline of one shape merges no more than its share of rows, however often it asks, and merges none once every point it may walk is walked.
#[test]
fn a_shape_merges_only_its_share_of_rows_for_its_outline() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.iter().next().unwrap().id;
    let answer = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let doc = session.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let res = Resolver::new(doc);
    let key = SectionKey::new("Geometry", Some(0));
    let held = res.rows_held(&sheet, &key).unwrap();
    assert!(Merged::default().rows(&res, &sheet, &key, 0).is_none(), "no point left to walk");
    let mut merged = Merged::default();
    let read = (0..10_000).take_while(|_| merged.rows(&res, &sheet, &key, 1).is_some()).count();
    assert_eq!(read, MOST.div_ceil(held), "{held} rows a section");
}
