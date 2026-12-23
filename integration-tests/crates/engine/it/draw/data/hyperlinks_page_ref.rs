//! A link of this drawing that names a page is written as a reference to the page, so that it follows the page's name (vectors).
//!
//! The `SubAddress` cell of such a link holds `Pages[<NameU of the page>]!ThePage!PAGENAME()` and, for a shape, `&"/<shape>"` after it; its value is the text. A rename of the page changes what
//! `hyperlink.list` answers, in the drawing and in a file saved and opened again. A cell the call does not change stays as it was, a link with an address or with no page named stays text.

use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const REFERENCE: &str = "Pages[Second]!ThePage!PAGENAME()";

/// A drawing of Page-1 and Second, and a rectangle on Page-1 with one link, to Second.
struct Linked {
    s: Session,
    from: u32,
    second: u32,
}

fn linked() -> Linked {
    let mut s = blank_session();
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    let from = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "hyperlink.set", json!({"id": from, "links": [{"description": "To second", "sub_address": "Second"}]}));
    Linked { s, from, second }
}

/// The `SubAddress` cell of row `row` of shape `id` on page 1: the text of its own formula, if it has one, and its value.
fn sub_address(d: &Document, id: u32, row: &str) -> (Option<String>, Option<String>) {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    let shape = d.shape(&at).expect("the shape");
    let section = shape.sheet.section(&SectionKey::new("Hyperlink", None)).expect("the section");
    let cell = section.row(&RowKey::name(row)).expect("the row").cells.get("SubAddress").expect("the cell").clone();
    let formula = match &cell.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    };
    (formula, cell.value.as_ref().map(|v| v.text().to_owned()))
}

fn listed(s: &mut Session, id: u32) -> Vec<Json> {
    run(s, "hyperlink.list", json!({"id": id}))["links"].as_array().unwrap().clone()
}

/// The `sub_address` and the `kind` of the first link `hyperlink.list` answers for shape `id`.
fn first_link(s: &mut Session, id: u32) -> (String, String) {
    let links = listed(s, id);
    (links[0]["sub_address"].as_str().unwrap().to_owned(), links[0]["kind"].as_str().unwrap().to_owned())
}

#[test]
fn a_link_that_names_a_page_holds_the_reference_and_its_value_is_the_text() {
    let mut l = linked();
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_1"), (Some(REFERENCE.to_owned()), Some("Second".to_owned())));
    assert_eq!(first_link(&mut l.s, l.from), ("Second".to_owned(), "page".to_owned()));
    // A shape of the page is a text after the reference: the page's name and a slash.
    run(
        &mut l.s,
        "hyperlink.set",
        json!({"id": l.from, "links": [{"name": "Row_1"}, {"sub_address": "Second/Rectangle"}, {"sub_address": "Second/Say \"hi\""}]}),
    );
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_2"), (Some(format!("{REFERENCE}&\"/Rectangle\"")), Some("Second/Rectangle".to_owned())));
    assert_eq!(
        sub_address(doc(&l.s), l.from, "Row_3"),
        (Some(format!("{REFERENCE}&\"/Say \"\"hi\"\"\"")), Some("Second/Say \"hi\"".to_owned())),
        "a quote in a shape's name is doubled in the text"
    );
    // `hyperlink.add` writes it the same way.
    let other = drop_shape(&mut l.s, "rectangle", 6.0, 3.0);
    run(&mut l.s, "hyperlink.add", json!({"ids": [other], "links": [{"sub_address": "Second/Rectangle"}]}));
    assert_eq!(sub_address(doc(&l.s), other, "Row_1"), (Some(format!("{REFERENCE}&\"/Rectangle\"")), Some("Second/Rectangle".to_owned())));
}

#[test]
fn a_link_to_a_page_of_a_drawio_file_follows_a_rename_of_that_page() {
    let shape = r#"<UserObject label="Go" link="data:page/id,id-Second" id="a"><mxCell style="" vertex="1" parent="1"><mxGeometry x="40" y="40" width="80" height="40" as="geometry"/></mxCell></UserObject>"#;
    let bytes = mxfile(&[plain_page("First", shape), plain_page("Second", "")]).into_bytes();
    let dir = Dir::new();
    let path = dir.write("linked.drawio", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let first = doc(&s).pages.iter().find(|p| &*p.name == "First").expect("the first page").id;
    let second = doc(&s).pages.iter().find(|p| &*p.name == "Second").expect("the second page").id;
    let shape = doc(&s)
        .pages
        .iter()
        .find(|p| p.id == first)
        .and_then(|p| p.shapes.iter().find(|shape| shape.sheet.section(&SectionKey::new("Hyperlink", None)).is_some()))
        .expect("the linked shape")
        .id;
    run(&mut s, "page.rename", json!({"id": second, "name": "Plan"}));
    assert_eq!(first_link(&mut s, shape), ("Plan".to_owned(), "page".to_owned()));
    assert_eq!(sub_address(doc(&s), shape, "Row_1"), (Some("Pages[Second]!ThePage!PAGENAME()".to_owned()), Some("Plan".to_owned())));
}

#[test]
fn a_page_name_the_brackets_cannot_hold_as_it_is_is_written_in_quotes() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "It's [1]"}));
    run(&mut s, "page.add", json!({"name": "2024"}));
    let from = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "hyperlink.set", json!({"id": from, "links": [{"sub_address": "It's [1]"}, {"sub_address": "2024/Box"}]}));
    assert_eq!(sub_address(doc(&s), from, "Row_1"), (Some("Pages['It''s [1]']!ThePage!PAGENAME()".to_owned()), Some("It's [1]".to_owned())));
    assert_eq!(sub_address(doc(&s), from, "Row_2"), (Some("Pages['2024']!ThePage!PAGENAME()&\"/Box\"".to_owned()), Some("2024/Box".to_owned())));
    let kinds: Vec<String> = listed(&mut s, from).iter().map(|l| l["kind"].as_str().unwrap().to_owned()).collect();
    assert_eq!(kinds, ["page", "missing"], "the shape Box is not on the page");
}

/// The first test: a rename of the page, then a save and an open, in the drawing, as `.vsdx` and as `.diacraft`.
#[test]
fn a_link_follows_a_rename_of_its_page_in_the_drawing_and_in_a_vsdx_and_a_diacraft_file() {
    let mut l = linked();
    run(&mut l.s, "hyperlink.set", json!({"id": l.from, "links": [{"name": "Row_1"}, {"sub_address": "Second/Rectangle"}]}));
    run(&mut l.s, "page.rename", json!({"id": l.second, "name": "Plan"}));
    let after = listed(&mut l.s, l.from);
    assert_eq!(after[0]["sub_address"], "Plan", "{after:?}");
    assert_eq!(after[1]["sub_address"], "Plan/Rectangle", "{after:?}");
    assert_eq!(after[0]["kind"], "page");
    let go = run(&mut l.s, "hyperlink.follow", json!({"id": l.from}));
    assert_eq!((go["kind"].as_str(), go["target_page"].as_u64()), (Some("page"), Some(u64::from(l.second))), "{go}");
    let dir = Dir::new();
    for name in ["plan.vsdx", "plan.diacraft"] {
        let saved = run(&mut l.s, "file.save_as", json!({"path": dir.path(name)}));
        assert_eq!(saved["checked"]["classes"], json!([]), "{name}: the file reads back as the drawing is: {saved}");
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": dir.path(name)}));
        let links = listed(&mut reopened, l.from);
        assert_eq!(links[0]["sub_address"], "Plan", "{name}: {links:?}");
        assert_eq!(links[0]["kind"], "page", "{name}");
        assert_eq!(links[1]["sub_address"], "Plan/Rectangle", "{name}: {links:?}");
        let (formula, value) = sub_address(doc(&reopened), l.from, "Row_1");
        assert_eq!((formula.as_deref(), value.as_deref()), (Some(REFERENCE), Some("Plan")), "{name}: the formula is kept");
        // The page is renamed again in the file that was opened.
        run(&mut reopened, "page.rename", json!({"id": l.second, "name": "Site"}));
        assert_eq!(first_link(&mut reopened, l.from), ("Site".to_owned(), "page".to_owned()), "{name}");
    }
}

#[test]
fn a_row_the_call_does_not_change_keeps_its_cell_as_it_is() {
    let mut l = linked();
    // A set that gives the text the row has, a set that changes the description alone, and a link that is new.
    run(&mut l.s, "hyperlink.set", json!({"id": l.from, "links": [{"name": "Row_1", "sub_address": "Second"}]}));
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_1").0.as_deref(), Some(REFERENCE));
    run(&mut l.s, "hyperlink.set", json!({"id": l.from, "links": [{"name": "Row_1", "description": "Renamed"}, {"sub_address": "Third"}]}));
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_1").0.as_deref(), Some(REFERENCE));
    // Row_2 names a page the drawing does not have, so it is text. The page comes later: a call that leaves the cell alone leaves it text.
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_2"), (None, Some("Third".to_owned())));
    run(&mut l.s, "page.add", json!({"name": "Third"}));
    run(
        &mut l.s,
        "hyperlink.set",
        json!({"id": l.from, "links": [{"name": "Row_1"}, {"name": "Row_2", "description": "Third page", "sub_address": "Third"}]}),
    );
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_2"), (None, Some("Third".to_owned())));
    // A call that changes the cell writes it for the page the new text names, or as text when it names none.
    run(
        &mut l.s,
        "hyperlink.set",
        json!({"id": l.from, "links": [{"name": "Row_1", "sub_address": "Page-1"}, {"name": "Row_2", "sub_address": "Third/Box"}, {"sub_address": "Nowhere"}]}),
    );
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_1"), (Some("Pages[Page-1]!ThePage!PAGENAME()".to_owned()), Some("Page-1".to_owned())));
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_2"), (Some("Pages[Third]!ThePage!PAGENAME()&\"/Box\"".to_owned()), Some("Third/Box".to_owned())));
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_3"), (None, Some("Nowhere".to_owned())));
    // A set that changes nothing is no undo step.
    let steps = l.s.history().unwrap().undo_len();
    run(&mut l.s, "hyperlink.set", json!({"id": l.from, "links": [{"name": "Row_1"}, {"name": "Row_2"}, {"name": "Row_3"}]}));
    assert_eq!(l.s.history().unwrap().undo_len(), steps);
}

#[test]
fn a_link_with_an_address_or_with_no_page_named_stays_text() {
    let mut l = linked();
    run(
        &mut l.s,
        "hyperlink.set",
        json!({"id": l.from, "links": [
            {"name": "Row_1"},
            {"sub_address": "Nowhere"},
            {"address": "https://example.org/a", "sub_address": "Second"},
            {"sub_address": " Second"},
        ]}),
    );
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_2"), (None, Some("Nowhere".to_owned())));
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_3"), (None, Some("Second".to_owned())), "the fragment of a web address is no page's name");
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_4"), (None, Some(" Second".to_owned())), "a text with a blank at its end is kept as typed");
    // The same through `hyperlink.add`.
    let other = drop_shape(&mut l.s, "rectangle", 6.0, 3.0);
    run(
        &mut l.s,
        "hyperlink.add",
        json!({"ids": [other], "links": [{"address": "https://example.org/b", "sub_address": "Second"}, {"sub_address": "Elsewhere"}]}),
    );
    assert_eq!(sub_address(doc(&l.s), other, "Row_1"), (None, Some("Second".to_owned())));
    assert_eq!(sub_address(doc(&l.s), other, "Row_2"), (None, Some("Elsewhere".to_owned())));
}

#[test]
fn a_link_that_gains_an_address_keeps_its_sub_address_as_text_and_one_that_loses_it_refers_again() {
    let mut l = linked();
    run(&mut l.s, "hyperlink.set", json!({"id": l.from, "links": [{"name": "Row_1", "address": "https://example.org/a"}]}));
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_1"), (None, Some("Second".to_owned())), "the fragment of a web address follows no page");
    run(&mut l.s, "page.rename", json!({"id": l.second, "name": "Plan"}));
    assert_eq!(listed(&mut l.s, l.from)[0]["sub_address"], "Second");
    run(&mut l.s, "page.rename", json!({"id": l.second, "name": "Second"}));
    run(&mut l.s, "hyperlink.set", json!({"id": l.from, "links": [{"name": "Row_1", "address": ""}]}));
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_1"), (Some(REFERENCE.to_owned()), Some("Second".to_owned())));
    run(&mut l.s, "page.rename", json!({"id": l.second, "name": "Plan"}));
    assert_eq!(first_link(&mut l.s, l.from), ("Plan".to_owned(), "page".to_owned()));
}

#[test]
fn a_page_taken_away_leaves_the_link_missing_with_the_text_it_had() {
    let mut l = linked();
    run(&mut l.s, "page.delete", json!({"id": l.second}));
    // The formula gives an error and the saved value stands.
    assert_eq!(sub_address(doc(&l.s), l.from, "Row_1").1.as_deref(), Some("Second"));
    assert_eq!(first_link(&mut l.s, l.from), ("Second".to_owned(), "missing".to_owned()));
    let e = l.s.execute("hyperlink.follow", &json!({"id": l.from})).expect_err("no such page");
    assert!(e.to_string().contains("Second"), "{e}");
    run(&mut l.s, "edit.undo", json!({}));
    assert_eq!(first_link(&mut l.s, l.from), ("Second".to_owned(), "page".to_owned()), "the page is back");
}

#[test]
fn a_copy_of_the_shape_in_a_drawing_with_no_such_page_has_its_text_and_the_link_is_missing() {
    let mut l = linked();
    run(&mut l.s, "edit.copy", json!({"ids": [l.from]}));
    let bytes = fragment_of(&l.s);
    let mut other = blank_session();
    let pasted = paste_from(&mut other, &bytes);
    let id = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(first_link(&mut other, id), ("Second".to_owned(), "missing".to_owned()));
    // The drawing that gets such a page afterwards finds the link again.
    run(&mut other, "page.add", json!({"name": "Second"}));
    assert_eq!(first_link(&mut other, id).1, "page");
}

#[test]
fn the_web_page_export_and_an_odg_follow_the_rename_too() {
    let mut l = linked();
    run(&mut l.s, "page.rename", json!({"id": l.second, "name": "Plan"}));
    let dir = Dir::new();
    // The web page links to the page by its place in the file, found by the name the link has now.
    run(&mut l.s, "file.export", json!({"path": dir.path("plan.html")}));
    let html = String::from_utf8(dir.read("plan.html")).unwrap();
    assert!(html.contains("<a href=\"#page-2\" rel=\"noopener noreferrer\" title=\"To second\">"), "{html}");
    // An `.odg` holds the value, and a link read from it finds the page by it.
    let saved = run(&mut l.s, "file.save_as", json!({"path": dir.path("plan.odg")}));
    assert_eq!(saved["checked"]["classes"], json!([]), "the `.odg` reads back as the drawing is: {saved}");
    let mut reopened = Session::isolated();
    run(&mut reopened, "file.open", json!({"path": dir.path("plan.odg")}));
    assert_eq!(first_link(&mut reopened, l.from), ("Plan".to_owned(), "page".to_owned()));
}

/// `Pages[X]` reads the page whose `NameU` is X. A link to the page that has X only as its `Name` cannot be written as a reference, and stays text.
#[test]
fn a_link_to_a_page_that_another_pages_name_u_hides_stays_text() {
    let mut s = blank_session();
    let named = u32::try_from(run(&mut s, "page.add", json!({"name": "X"}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.add", json!({"name": "Other"}));
    let mut d = doc(&s).clone();
    Arc::make_mut(d.pages.get_mut(1).unwrap()).name_u = None;
    Arc::make_mut(d.pages.get_mut(2).unwrap()).name_u = Some(Arc::from("X"));
    let mut s = session_of(d);
    let from = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "hyperlink.set", json!({"id": from, "links": [{"sub_address": "X"}]}));
    assert_eq!(sub_address(doc(&s), from, "Row_1"), (None, Some("X".to_owned())));
    assert_eq!(run(&mut s, "hyperlink.follow", json!({"id": from}))["target_page"].as_u64(), Some(u64::from(named)));
}
