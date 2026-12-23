use super::*;

/// Every family the gallery lists names the stencil that holds its masters, which the window opens when it is chosen; a word that is no family names none.
#[test]
fn each_family_names_its_stencil_and_another_word_none() {
    assert_eq!(super::stencil_of("outline"), Some("orgchart"));
    assert_eq!(super::stencil_of(" round "), Some("orgchart-round"));
    assert_eq!(super::stencil_of("side-bar"), Some("orgchart-side-bar"));
    assert_eq!(super::stencil_of("compact"), Some("orgchart-compact"));
    assert_eq!(super::stencil_of("nope"), None);
    assert_eq!(super::stencil_of(""), None);
    for (id, _) in super::families() {
        assert!(super::stencil_of(id).is_some_and(|s| s.starts_with("orgchart")), "{id}");
    }
}

/// A one-page drawing with an Outline Executive dropped on it → the document, the page and the position's `ID`.
fn outline_card() -> (Document, u32, u32) {
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).expect("a new drawing has a page");
    let spec = hooks::master_of(Look::Outline, Kind::Executive).expect("an Outline Executive");
    let id = crate::draw::drop_shape(&mut doc, page, spec, 4.0, 5.0).expect("the drop").id;
    (doc, page, id)
}

/// What shape `id` shows: its characters, then its fields' results.
fn shown_words(doc: &Document, page: u32, id: u32) -> String {
    let view = crate::draw::shown_text_view(doc, page, id).expect("the shape");
    let mut out = view.chars;
    for field in view.fields {
        out.push_str(&field.text);
    }
    out
}

fn name_member(doc: &Document, page: u32, id: u32) -> u32 {
    let at = doc.find_shape(Owner::Page(page), id).expect("the position");
    org_group::parts(doc, &at).name().expect("a name member").id
}

fn data_name(doc: &Document, page: u32, id: u32) -> Option<String> {
    org_group::data_text(doc, &doc.find_shape(Owner::Page(page), id).expect("the position"), "Name")
}

/// A card of a file whose name member holds words the card's `Name` data does not: no edit made them, so no edit wrote the data. A change of family or style writes them to the data first,
/// and every family then shows them (the file of a person who typed the name).
#[test]
fn a_name_that_stands_apart_from_the_data_is_the_data_after_a_change_of_family() {
    for family in [Look::Compact, Look::Round] {
        let (mut doc, page, id) = outline_card();
        let member = name_member(&doc, page, id);
        crate::draw::set_text(&mut doc, page, member, "Ann Lee").expect("the text is set");
        assert_eq!(data_name(&doc, page, id).as_deref(), Some("Name"), "a bare write leaves the data");
        change_family(&mut doc, page, family, false, 1_000).expect("the change");
        assert_eq!(data_name(&doc, page, id).as_deref(), Some("Ann Lee"), "{family:?}: the data");
        let name = name_member(&doc, page, id);
        assert_eq!(shown_words(&doc, page, name), "Ann Lee", "{family:?}: the name shown");
    }
}

/// A position with no `Name` row cannot hold the typed name in its data: the typed words go onto the new family's name member all the same, a Compact line included.
#[test]
fn a_name_the_data_cannot_take_is_kept_on_the_new_name_member_even_on_a_compact_card() {
    let (mut doc, page, id) = outline_card();
    let only_title = crate::draw::shapedata::FieldSpec { row: Some("Title".to_owned()), ..Default::default() };
    crate::draw::shapedata::apply(&mut doc, page, id, &[only_title], true).expect("the list of the Title alone");
    assert_eq!(data_name(&doc, page, id), None, "the Name row is gone");
    let member = name_member(&doc, page, id);
    crate::draw::set_text(&mut doc, page, member, "Ann Lee").expect("the text is set");
    change_family(&mut doc, page, Look::Compact, false, 1_000).expect("the change");
    let name = name_member(&doc, page, id);
    assert_eq!(shown_words(&doc, page, name), "Ann Lee");
}

fn data_title(doc: &Document, page: u32, id: u32) -> Option<String> {
    org_group::data_text(doc, &doc.find_shape(Owner::Page(page), id).expect("the position"), "Title")
}

/// The shape that holds the title of the position `id`: its `title` member, else the position.
fn title_shape(doc: &Document, page: u32, id: u32) -> u32 {
    let at = doc.find_shape(Owner::Page(page), id).expect("the position");
    org_group::parts(doc, &at).title().map_or(id, |member| member.id)
}

/// A card of a file whose title holds words the card's `Title` data does not: no edit made them, so no edit wrote the data. A change of family writes them to the data first, and every
/// family then shows them.
#[test]
fn a_title_that_stands_apart_from_the_data_is_the_data_after_a_change_of_family() {
    for family in [Look::Compact, Look::Round] {
        let (mut doc, page, id) = outline_card();
        crate::draw::set_text(&mut doc, page, id, "Chief Officer").expect("the text is set");
        assert_eq!(data_title(&doc, page, id).as_deref(), Some("Title"), "a bare write leaves the data");
        change_family(&mut doc, page, family, false, 1_000).expect("the change");
        assert_eq!(data_title(&doc, page, id).as_deref(), Some("Chief Officer"), "{family:?}: the data");
        let title = title_shape(&doc, page, id);
        assert_eq!(shown_words(&doc, page, title), "Chief Officer", "{family:?}: the title shown");
    }
}

/// A Compact card with no `Title` row cannot hold the typed title in its data: the typed line goes onto the new card's title member all the same, which `compact_words` has written from the kind.
#[test]
fn a_title_the_data_cannot_take_is_kept_on_the_new_title_member_of_a_compact_card() {
    let (mut doc, page, id) = outline_card();
    change_family(&mut doc, page, Look::Compact, false, 1_000).expect("the change into Compact");
    let only_name = crate::draw::shapedata::FieldSpec { row: Some("Name".to_owned()), ..Default::default() };
    crate::draw::shapedata::apply(&mut doc, page, id, &[only_name], true).expect("the list of the Name alone");
    assert_eq!(data_title(&doc, page, id), None, "the Title row is gone");
    let line = title_shape(&doc, page, id);
    crate::draw::set_text(&mut doc, page, line, "Chief Officer").expect("the text is set");
    change_type(&mut doc, page, &[id], Kind::Manager, 1_000).expect("the change of kind");
    let line = title_shape(&doc, page, id);
    assert_eq!(shown_words(&doc, page, line), "Chief Officer");
}

#[test]
fn a_width_that_reads_the_family_of_the_chart_follows_a_change_of_family() {
    // What a command works out again is what it changed and what reads it.
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap();
    let formula = "IFERROR(LEN(ThePage!User.DiaCraftOrgFamily), 0) + 1";
    s.execute("sheet.set_cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width", "formula": formula})).unwrap();
    let width =
        |s: &mut crate::Session| s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width"})).unwrap()["value"].as_f64();
    assert_eq!(width(&mut s), Some(1.0));
    s.execute("orgchart.change_family", &serde_json::json!({"page": 1, "family": "round"})).unwrap();
    assert_eq!(width(&mut s), Some(6.0), "the width reads the page row the command wrote");
}
