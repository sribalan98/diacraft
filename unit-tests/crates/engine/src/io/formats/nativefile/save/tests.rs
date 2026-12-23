use super::*;

#[test]
fn native_save_and_preview_keep_the_editing_floor_for_repeated_nested_ids() {
    use std::sync::Arc;

    use diacraft_doc::Shape;
    use serde_json::json;

    let mut s = Session::new();
    s.replace_document("file.new", Document::new_blank()).unwrap();
    // Two members shared an ID in the file. Both are gone from the current page, so only the saved baseline knows their ID.
    let mut baseline = Document::new_blank();
    let mut group = Shape::new(3);
    for _ in 0..2 {
        group.push_member(Arc::new(Shape::new(23)));
    }
    crate::draw::page_mut(&mut baseline, 1).unwrap().push_shape(Arc::new(group));
    s.set_read_baseline(baseline);
    s.note_id(1, 4);
    s.pin_clock(Some(1_720_000_000));
    crate::memfs::use_on_this_thread(true);
    let params = json!({ "path": "/web/floor.diacraft" });
    let preview = s.execute("file.check_compatibility", &params).unwrap();
    assert_eq!(ledger_of(&s, s.document().unwrap()).0.get(&1), Some(&23), "the preview writer reads the baseline");
    assert_eq!(s.id_floor(1), 23);
    let saved = s.execute("file.save_as", &params).unwrap();
    assert_eq!(preview["bytes"], saved["bytes"]);
    let bytes = s.source().unwrap().bytes();
    let (_, opened) = diacraft_native::read(bytes, &diacraft_native::Limits::default()).unwrap();
    assert_eq!(opened.state.ledger.0.get(&1), Some(&23), "the saved ledger preserves the deleted members' ID");
    crate::memfs::use_on_this_thread(false);
}

#[test]
fn a_page_of_more_than_five_thousand_shapes_has_no_preview() {
    let mut doc = Document::new_blank();
    assert!(preview_wanted(&doc), "a blank page");
    let shape = std::sync::Arc::new(diacraft_doc::Shape::default());
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for _ in 0..PREVIEW_MOST_SHAPES {
        page.shapes.push(std::sync::Arc::clone(&shape));
    }
    assert!(preview_wanted(&doc), "as many as the most is enough");
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.shapes.push(shape);
    assert!(!preview_wanted(&doc), "one more is not");
    assert_eq!(PREVIEW_MOST_SHAPES, 5_000);
    // No page, no picture; the picture is of the first page that is not a background, so a background page of many shapes does not take it away.
    doc.pages = diacraft_doc::SharedVec::from_vec(Vec::new());
    assert!(!preview_wanted(&doc));
}

#[test]
fn a_refusal_for_memory_says_what_is_held_and_any_other_is_not_told_as_one() {
    let held = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    let memory = NativeError::TooLarge("the file needs more memory to save than is free");
    let words = refusal("file.save", &memory, &held).to_string();
    assert!(words.contains("not enough memory beside what is open") && words.contains("hold 700 bytes") && words.contains("170"), "{words}");
    assert!(
        !refusal("file.save", &memory, &HeldMemory::default()).to_string().contains("beside what is open"),
        "nothing held: the words as they are"
    );
    let other = NativeError::TooLarge("the package would be larger than a DiaCraft file may be");
    let words = refusal("file.save", &other, &held).to_string();
    assert!(words.contains("larger than a DiaCraft file may be") && !words.contains("beside what is open"), "{words}");
}

#[test]
fn a_drawing_saved_again_unedited_at_a_later_time_keeps_its_picture() {
    use serde_json::json;

    let pictured = |s: &Session| {
        let (_, opened) = diacraft_native::read(s.source().unwrap().bytes(), &diacraft_native::Limits::default()).unwrap();
        opened.decoded.has_preview()
    };
    crate::memfs::use_on_this_thread(true);
    let mut s = Session::new();
    s.pin_clock(Some(1_720_000_000));
    s.replace_document("file.new", Document::new_blank()).unwrap();
    s.execute("file.save_as", &json!({ "path": "/web/pictured.diacraft" })).unwrap();
    assert!(pictured(&s), "the first save makes the picture");
    let mut s = Session::new();
    s.pin_clock(Some(1_720_000_060));
    s.execute("file.open", &json!({ "path": "/web/pictured.diacraft" })).unwrap();
    s.execute("file.save_as", &json!({ "path": "/web/again.diacraft" })).unwrap();
    let kept = pictured(&s);
    crate::memfs::use_on_this_thread(false);
    assert!(kept, "the picture of the file that was opened is not in the file saved a minute later");
}
