use super::*;

fn doc_of(pages: &[(u32, &str, bool, Option<u32>)]) -> Document {
    let mut doc = Document::empty();
    for (id, name, background, back) in pages {
        let mut page = Page::new(*id, name);
        page.background = *background;
        page.back_page = *back;
        doc.pages.push(Arc::new(page));
    }
    doc
}

fn names(doc: &Document) -> Vec<String> {
    doc.pages.iter().map(|p| p.name.to_string()).collect()
}

#[test]
fn a_default_name_is_page_and_a_number() {
    assert_eq!(default_number("Page-1"), Some(1));
    assert_eq!(default_number("Page-12"), Some(12));
    for not in ["Page-", "Page-x", "page-1", "Page-1a", "Page 1", "Overview", "Page-1234567890", "Page--1", "Page-+1"] {
        assert_eq!(default_number(not), None, "{not}");
    }
}

#[test]
fn a_copy_of_a_background_page_goes_after_the_last_background_page_and_counts_them() {
    let mut doc = doc_of(&[(9, "Back", true, None), (1, "A", false, None), (8, "B2", true, None), (2, "C", false, None)]);
    let made = duplicate_page(&mut doc, 9).unwrap();
    assert_eq!(made.name, "Background-3");
    assert_eq!(names(&doc), ["Back", "A", "B2", "Background-3", "C"]);
}

#[test]
fn moving_a_page_reorders_the_foreground_pages_and_leaves_the_backgrounds_in_their_places() {
    // A file lists its backgrounds first.
    let mut doc = doc_of(&[(9, "Back", true, None), (1, "A", false, None), (2, "B", false, None), (3, "C", false, None)]);
    let moved = move_page(&mut doc, 3, 0, false).unwrap();
    assert_eq!(moved, Moved { from: 2, to: 0, renamed: 0 });
    assert_eq!(names(&doc), ["Back", "C", "A", "B"]);
    move_page(&mut doc, 3, 2, false).unwrap();
    assert_eq!(names(&doc), ["Back", "A", "B", "C"]);
    // A background between foreground pages stays where it is in the list.
    let mut mixed = doc_of(&[(1, "A", false, None), (9, "Back", true, None), (2, "B", false, None)]);
    move_page(&mut mixed, 2, 0, false).unwrap();
    assert_eq!(names(&mixed), ["B", "Back", "A"]);
}

#[test]
fn a_move_to_the_place_a_page_has_changes_nothing() {
    let mut doc = doc_of(&[(1, "A", false, None), (2, "B", false, None)]);
    let before = doc.clone();
    assert_eq!(move_page(&mut doc, 2, 1, false).unwrap(), Moved { from: 1, to: 1, renamed: 0 });
    assert_eq!(doc, before);
}

#[test]
fn a_background_page_cannot_be_moved_and_a_place_past_the_list_is_refused() {
    let mut doc = doc_of(&[(9, "Back", true, None), (1, "A", false, None), (2, "B", false, None)]);
    let before = doc.clone();
    let err = move_page(&mut doc, 9, 0, false).unwrap_err();
    assert!(!err.bad_params && err.message.contains("background"), "{err:?}");
    assert!(move_page(&mut doc, 77, 0, false).unwrap_err().bad_params, "no such page");
    let err = move_page(&mut doc, 1, 2, false).unwrap_err();
    assert!(err.bad_params && err.message.contains("0 to 1"), "{err:?}");
    assert_eq!(doc, before);
}

#[test]
fn renumbering_names_the_default_named_pages_for_their_new_places() {
    // Page-1 and Page-2, Page-2 moved first, renumbering on: the first tab reads Page-1.
    let mut doc = doc_of(&[(1, "Page-1", false, None), (2, "Page-2", false, None)]);
    let moved = move_page(&mut doc, 2, 0, true).unwrap();
    assert_eq!(moved, Moved { from: 1, to: 0, renamed: 2 });
    assert_eq!(names(&doc), ["Page-1", "Page-2"]);
    assert_eq!(doc.pages.iter().map(|p| p.id).collect::<Vec<_>>(), [2, 1], "the pages moved, and the names followed the places");
    // A name a person gave stays, and the places count it.
    let mut mixed = doc_of(&[(1, "Page-1", false, None), (2, "Overview", false, None), (3, "Page-3", false, None)]);
    move_page(&mut mixed, 3, 0, true).unwrap();
    assert_eq!(names(&mixed), ["Page-1", "Page-2", "Overview"]);
    assert_eq!(mixed.pages.iter().map(|p| p.id).collect::<Vec<_>>(), [3, 1, 2]);
}

#[test]
fn renumbering_alone_is_a_change_and_a_tidy_order_is_not() {
    let mut doc = doc_of(&[(1, "Page-1", false, None), (2, "Page-5", false, None)]);
    let moved = move_page(&mut doc, 2, 1, true).unwrap();
    assert_eq!(moved, Moved { from: 1, to: 1, renamed: 1 });
    assert_eq!(names(&doc), ["Page-1", "Page-2"]);
    let before = doc.clone();
    assert_eq!(move_page(&mut doc, 2, 1, true).unwrap().renamed, 0);
    assert_eq!(doc, before);
}

#[test]
fn deleting_a_page_clears_the_backgrounds_that_named_it_and_keeps_the_last_page() {
    let mut doc = doc_of(&[(9, "Back", true, None), (1, "A", false, Some(9)), (2, "B", false, Some(9))]);
    assert_eq!(delete_page(&mut doc, 9).unwrap(), Deleted { name: "Back".to_owned(), unassigned: 2 });
    assert_eq!(doc.pages.iter().map(|p| p.back_page).collect::<Vec<_>>(), [None, None]);
    assert_eq!(delete_page(&mut doc, 1).unwrap().name, "A");
    let before = doc.clone();
    let err = delete_page(&mut doc, 2).unwrap_err();
    assert!(!err.bad_params && err.message.contains("at least one"), "{err:?}");
    assert!(delete_page(&mut doc, 5).unwrap_err().bad_params);
    assert_eq!(doc, before);
}

#[test]
fn a_drawing_may_lose_a_background_while_it_has_a_foreground_page() {
    let mut doc = doc_of(&[(9, "Back", true, None), (1, "A", false, None)]);
    delete_page(&mut doc, 9).unwrap();
    assert_eq!(names(&doc), ["A"]);
}

#[test]
fn a_page_whose_id_a_second_page_holds_keeps_the_backgrounds_that_name_it() {
    // A hostile file with two pages of one ID: the one that is left is the one a reference finds.
    let mut doc = doc_of(&[(1, "A", false, Some(2)), (2, "Back", true, None), (2, "Back again", true, None)]);
    delete_page(&mut doc, 2).unwrap();
    assert_eq!(doc.pages.iter().map(|p| p.back_page).collect::<Vec<_>>(), [Some(2), None]);
}

fn raw_of(doc: &Document, id: u32) -> Vec<(String, String)> {
    doc.page(id).unwrap().raw.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect()
}

#[test]
fn a_spelling_a_file_kept_does_not_outlive_the_change_it_is_the_attribute_of() {
    // The writer lets a kept spelling win (`AttrBuilder::typed`), so a `BackPage="009"` left in `raw` would write the old background back.
    let mut doc = doc_of(&[(9, "Back", true, None), (1, "A", false, Some(9)), (2, "B", false, None)]);
    Arc::make_mut(doc.pages.get_mut(1).unwrap()).raw.push("BackPage", "009");
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).raw.push("Background", "true");
    Arc::make_mut(doc.pages.get_mut(1).unwrap()).raw.push("ViewScale", "1.5");
    assert!(set_background(&mut doc, 1, None).unwrap());
    assert_eq!(raw_of(&doc, 1), [("ViewScale".to_owned(), "1.5".to_owned())], "the spelling went with the assignment, the rest of the row stayed");
    // A page that stops being a background takes its `Background` spelling with it, and lets go of the pages that named it.
    Arc::make_mut(doc.pages.get_mut(2).unwrap()).back_page = Some(9);
    let done = set_page_type(&mut doc, 9, false).unwrap();
    assert_eq!(done, Retyped { changed: true, unassigned: 1 });
    assert!(raw_of(&doc, 9).is_empty());
    assert_eq!(doc.page(2).unwrap().back_page, None);
    // A page let go of by a deletion loses its spelling too.
    let mut doc = doc_of(&[(9, "Back", true, None), (1, "A", false, Some(9))]);
    Arc::make_mut(doc.pages.get_mut(1).unwrap()).raw.push("BackPage", "9 ");
    delete_page(&mut doc, 9).unwrap();
    assert!(raw_of(&doc, 1).is_empty());
}

#[test]
fn a_page_becomes_a_background_before_the_pages_that_are_not_and_goes_back_after_them() {
    let mut doc = doc_of(&[(7, "Old back", true, None), (1, "A", false, None), (2, "B", false, None), (3, "C", false, None)]);
    assert!(set_page_type(&mut doc, 2, true).unwrap().changed);
    assert_eq!(names(&doc), ["Old back", "B", "A", "C"], "after the backgrounds there were, before the first page that is not one");
    assert!(set_page_type(&mut doc, 7, false).unwrap().changed);
    assert_eq!(names(&doc), ["B", "A", "C", "Old back"], "the last of the pages that are not backgrounds");
    // A list that is not in the file's order (backgrounds first) is left as it is but for the page: it goes before the first page that is not a background.
    let mut mixed = doc_of(&[(1, "A", false, None), (9, "Back", true, None), (2, "B", false, None)]);
    add_background_page(&mut mixed, None).unwrap();
    assert_eq!(names(&mixed), ["VBackground-1", "A", "Back", "B"]);
    let none = set_page_type(&mut mixed, 2, true).unwrap();
    assert!(none.changed);
    assert_eq!(names(&mixed), ["VBackground-1", "B", "A", "Back"]);
}

#[test]
fn a_background_page_is_named_for_the_first_number_no_page_has_and_a_copy_as_a_new_page_is_named() {
    let mut doc = doc_of(&[(1, "A", false, None), (2, "VBackground-1", true, None), (3, "VBackground-3", true, None)]);
    let id = add_background_page(&mut doc, None).unwrap();
    assert_eq!((id, doc.page(id).unwrap().name.to_string()), (4, "VBackground-2".to_owned()));
    // A copy is named as `page.add` names a page, not for its source and a number.
    let made = duplicate_page(&mut doc, 1).unwrap();
    assert_eq!(made, Duplicated { id: 5, name: "Page-5".to_owned() });
    let again = duplicate_page(&mut doc, 1).unwrap();
    assert_eq!(again.name, "Page-6");
    // The copy of a background page is called `Background-N`, N one more than the number of background pages.
    let back = duplicate_page(&mut doc, 2).unwrap();
    assert_eq!(back.name, "Background-4", "three background pages are there");
    assert!(doc.page(back.id).unwrap().background);
    // A name that fails the rule for names (a file may hold one) is not carried to the copy.
    let mut hostile = doc_of(&[(1, "bad\nname", false, None)]);
    let made = duplicate_page(&mut hostile, 1).unwrap();
    assert_eq!(made.name, "Page-2");
    assert!(check_page_name(&made.name).is_ok());
}

#[test]
fn a_page_just_added_is_put_right_after_the_page_named_and_only_a_page_that_is_not_a_background_is_a_place() {
    let mut doc = doc_of(&[(8, "Back", true, None), (1, "A", false, None), (2, "B", false, None), (3, "C", false, None)]);
    // `Document::add_page` gives the new page one more than the highest id: 9, then 10, then 11.
    assert_eq!(doc.add_page(Some("New")).unwrap(), 9);
    put_page_after(&mut doc, 9, 1).unwrap();
    assert_eq!(names(&doc), ["Back", "A", "New", "B", "C"]);
    // After the last page, or after the page it already follows, it stays.
    assert_eq!(doc.add_page(Some("Last")).unwrap(), 10);
    put_page_after(&mut doc, 10, 3).unwrap();
    assert_eq!(names(&doc), ["Back", "A", "New", "B", "C", "Last"]);
    // A background page is no place, a page that is not there is none, and the page must be the last of the list.
    assert_eq!(doc.add_page(Some("More")).unwrap(), 11);
    assert!(put_page_after(&mut doc, 11, 8).unwrap_err().bad_params);
    assert!(put_page_after(&mut doc, 11, 99).unwrap_err().bad_params);
    assert!(!put_page_after(&mut doc, 9, 1).unwrap_err().bad_params, "page 9 is not the last of the list");
    assert_eq!(names(&doc), ["Back", "A", "New", "B", "C", "Last", "More"], "nothing moved");
}

#[test]
fn a_copy_leaves_the_place_its_source_had_in_its_package_and_the_markup_that_names_its_element() {
    let mut doc = doc_of(&[(1, "A", false, None)]);
    {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        page.rel_id = Some(Arc::from("rId3"));
        page.part_name = Some(Arc::from("/visio/pages/page1.xml"));
        let data = page.ext.make_mut();
        data.odf.kept.raw.push("xml:id", "page-one");
        data.odf.master_page = Some(Arc::from("Default"));
        data.vsdx.0.push((Arc::from("Rel"), Kept { raw: RawAttrs::from_pairs([("Extra", "1")]), kept: Default::default() }));
        data.vsdx.0.push((
            Arc::from("PageContents"),
            Kept { raw: RawAttrs::from_pairs([("xmlns:r", "urn:x"), ("xml:space", "preserve")]), kept: Default::default() },
        ));
    }
    let made = duplicate_page(&mut doc, 1).unwrap();
    let copy = doc.page(made.id).unwrap();
    assert!(copy.rel_id.is_none() && copy.part_name.is_none());
    let data = copy.ext.get().unwrap();
    assert!(data.odf.kept.raw.is_empty(), "the element's own markup (an id) is not the copy's");
    assert_eq!(data.odf.master_page.as_deref(), Some("Default"), "the master page it is on is");
    assert!(data.vsdx.0.iter().all(|(key, _)| &**key != "Rel"));
    let root = data.vsdx.0.iter().find(|(key, _)| &**key == "PageContents").unwrap();
    assert_eq!(root.1.raw.iter().collect::<Vec<_>>(), [("xmlns:r", "urn:x")], "the prefixes of the root stay, for what is kept below it");
    // The source is as it was.
    let source = doc.page(1).unwrap();
    assert_eq!(source.rel_id.as_deref(), Some("rId3"));
    assert!(source.ext.get().unwrap().vsdx.0.iter().any(|(key, _)| &**key == "Rel"));
}

#[test]
fn the_ids_of_pages_run_out_in_words() {
    let mut doc = doc_of(&[(u32::MAX, "A", false, None)]);
    let err = duplicate_page(&mut doc, u32::MAX).unwrap_err();
    assert!(!err.bad_params, "{err:?}");
    assert_eq!(names(&doc), ["A"]);
    assert!(add_background_page(&mut doc, None).is_err());
    assert_eq!(names(&doc), ["A"], "nothing changed");
}

#[test]
fn a_link_to_a_page_goes_to_that_page_after_a_move_that_numbers_the_pages_again() {
    // Writes the link as a reference to the page's `NameU`, and finds a page by it. The move gives page 3 the
    // `Name` "Page-2" and leaves the `NameU` of both pages alone.
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    for _ in 0..2 {
        s.execute("page.add", &serde_json::json!({})).unwrap();
    }
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap();
    s.execute("hyperlink.set", &serde_json::json!({"page": 1, "id": 1, "links": [{"sub_address": "Page-2"}]})).unwrap();
    let target = |s: &mut crate::Session| s.execute("hyperlink.follow", &serde_json::json!({"page": 1, "id": 1})).unwrap()["target_page"].as_u64();
    assert_eq!(target(&mut s), Some(2));
    s.execute("page.move", &serde_json::json!({"id": 2, "to": 2, "renumber": true})).unwrap();
    assert_eq!(target(&mut s), Some(2), "the page the link was made to");
}

#[test]
fn a_background_sized_from_the_page_with_the_name_u_is_shared_by_a_copy_of_the_page_that_has_it_as_its_name() {
    // Reads `Pages[X]` as page 2, whose `NameU` is X. Page 1 only has X as its `Name`.
    let mut doc = doc_of(&[(1, "X", false, Some(9)), (2, "B", false, None), (9, "Back", true, None)]);
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).name_u = Some(Arc::from("A"));
    Arc::make_mut(doc.pages.get_mut(1).unwrap()).name_u = Some(Arc::from("X"));
    let sheet = Arc::make_mut(&mut Arc::make_mut(doc.pages.get_mut(2).unwrap()).sheet);
    for key in ["PageWidth", "PageHeight"] {
        sheet.cells.put(key, diacraft_doc::Cell::with_formula(&format!("Pages[X]!{key}"), None));
    }
    duplicate_page(&mut doc, 1).unwrap();
    assert_eq!(doc.pages.len(), 4, "the background is shared");
}
