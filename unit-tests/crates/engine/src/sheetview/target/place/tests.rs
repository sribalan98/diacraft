use super::*;

#[test]
fn a_place_names_the_sheet_back_with_only_the_keys_that_apply() {
    assert_eq!(Place::Document.json(), json!({"kind": "document"}));
    assert_eq!(Place::Shape { owner: Owner::Master(2), id: 5 }.json(), json!({"kind": "shape", "master": 2, "id": 5}));
    assert_eq!(Place::Page(1).json(), json!({"kind": "page", "page": 1}));
}

#[test]
fn a_place_on_a_document_without_it_is_not_there() {
    let doc = Document::new_blank();
    assert_eq!(Place::Page(9).sheet(&doc), None);
    assert_eq!(Place::Shape { owner: Owner::Page(1), id: 3 }.sheet(&doc), None);
    assert_eq!(Place::Document.sheet(&doc), Some(SheetRef::Document));
    assert_eq!(Place::Page(1).kind(), SheetKind::Page);
}
