//! Public issue #19: **a page's number counts the foreground pages first, in the order the file lists them, then the background pages, in theirs**, as the ruling "Tab
//! order" of has it ("Foreground pages in file order, then background pages"). A file lists its background pages first, so the
//! pages index's order is not the order a person counts them in: `document.inspect` listed the background page first, and `export --page 1` drew it. Every route that numbers the pages
//! or walks them in a person's order now asks one function of the model (`Document::numbered_pages`), and **none of them moves a page**: the model and a save keep the file's order.
//!
//! The fixture is our own, built in code from the structure the issue describes (a pages index that lists a background page, then two pages that show it). No file of the issue is used.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{blank_session, check_session, page_names, run};

/// The order of the pages index: what the model and a save keep.
const IN_THE_FILE: [&str; 3] = ["Frame", "Main", "Second"];

/// The pages index lists the background page `Frame` first, then `Main` and `Second`, which both show it. Each page holds one shape whose text is `needle`.
fn background_then_two() -> Vec<u8> {
    let marked = |id: u32, x: &str| shape(id, &format!("{}<Text>needle</Text>", cell("PinX", x)));
    VsdxBuilder::new()
        .page(PageSpec::new(1, "Frame").attrs(r#" Background="1""#).shapes(&marked(11, "1")))
        .page(PageSpec::new(2, "Main").attrs(r#" BackPage="1""#).shapes(&marked(12, "2")))
        .page(PageSpec::new(3, "Second").attrs(r#" BackPage="1""#).shapes(&marked(13, "3")))
        .build()
}

/// `(name, background)` of each page an answer lists, in its order.
fn listed(answer: &Value) -> Vec<(String, bool)> {
    answer["pages"]
        .as_array()
        .unwrap_or_else(|| panic!("no pages in {answer}"))
        .iter()
        .map(|p| (p["name"].as_str().unwrap().to_owned(), p["background"].as_bool().unwrap_or_else(|| panic!("no `background` in {p}"))))
        .collect()
}

/// The pages as they are numbered: page 1 first.
fn numbered() -> Vec<(String, bool)> {
    [("Main", false), ("Second", false), ("Frame", true)].map(|(name, background)| (name.to_owned(), background)).to_vec()
}

fn opened(dir: &Dir) -> (Session, String, Value) {
    let path = dir.write("issue19.vsdx", &background_then_two());
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.open", json!({ "path": path }));
    (s, path, answer)
}

#[test]
fn document_inspect_lists_the_foreground_pages_first_then_the_background_pages() {
    let dir = Dir::new();
    let (mut s, _path, answer) = opened(&dir);
    assert_eq!(listed(&answer), numbered(), "file.open answers the document as document.inspect does");
    let inspected = run(&mut s, "document.inspect", json!({}));
    assert_eq!(listed(&inspected), numbered(), "{inspected}");
    assert_eq!(inspected["pages"][0]["id"], 2, "page 1 is `Main`, whose `ID` is 2");
    assert_eq!(page_names(&s), IN_THE_FILE, "the model keeps the file's order: numbering moves no page");
    check_session(&s).unwrap();
}

#[test]
fn a_drawing_made_in_a_session_is_numbered_the_same_way() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "Second"}));
    run(&mut s, "page.add", json!({"name": "Plan", "background": true}));
    assert_eq!(page_names(&s), ["Plan", "Page-1", "Second"], "a background page is kept before the others in the model");
    let inspected = run(&mut s, "document.inspect", json!({}));
    assert_eq!(listed(&inspected), [("Page-1".to_owned(), false), ("Second".to_owned(), false), ("Plan".to_owned(), true)], "{inspected}");
}

#[test]
fn a_save_keeps_the_order_the_file_lists_its_pages_in() {
    let dir = Dir::new();
    let (mut s, path, _) = opened(&dir);
    let pages_index = |bytes: &[u8]| {
        let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
        // The pages index, the part the format names `pages/pages.xml` in its folder.
        let name = package.parts().find(|name| name.ends_with("/pages/pages.xml")).expect("a pages index").to_owned();
        String::from_utf8(package.part(&name).expect("a pages index").to_vec()).unwrap()
    };
    let order = |xml: &str| -> Vec<usize> {
        IN_THE_FILE.iter().map(|name| xml.find(&format!("Name='{name}'")).or_else(|| xml.find(&format!("Name=\"{name}\""))).unwrap()).collect()
    };
    // A plain save, after an edit, and a Save As: each writes the pages in the file's order, the background page first.
    run(&mut s, "shape.set_text", json!({"id": 12, "page": 2, "text": "edited"}));
    run(&mut s, "file.save", json!({}));
    let saved = pages_index(&std::fs::read(&path).unwrap());
    let at = order(&saved);
    assert!(at.windows(2).all(|w| w[0] < w[1]), "the pages index of a plain save lists Frame, Main, Second: {saved}");
    let copy = dir.path("copy.vsdx");
    run(&mut s, "file.save_as", json!({ "path": copy }));
    let copied = pages_index(&std::fs::read(&copy).unwrap());
    let at = order(&copied);
    assert!(at.windows(2).all(|w| w[0] < w[1]), "the pages index of a Save As lists Frame, Main, Second: {copied}");
    assert_eq!(page_names(&s), IN_THE_FILE);
    // Read back, the numbers are the same.
    let mut back = Session::isolated();
    let answer = run(&mut back, "file.open", json!({ "path": copy }));
    assert_eq!(listed(&answer), numbered());
    check_session(&s).unwrap();
}

#[test]
fn next_comment_steps_through_the_pages_in_the_order_they_are_numbered() {
    let mut s = blank_session();
    let plan = run(&mut s, "page.add", json!({"name": "Plan", "background": true}))["id"].as_u64().unwrap();
    assert_eq!(page_names(&s), ["Plan", "Page-1"]);
    // The comment on the background page is made first, so its number is the lower.
    let on_back = run(&mut s, "comment.add", json!({"text": "on the background", "page": plan}))["comment"]["id"].as_u64().unwrap();
    let on_page = run(&mut s, "comment.add", json!({"text": "on page 1", "page": 1}))["comment"]["id"].as_u64().unwrap();
    let next = |s: &mut Session, from: Option<u64>| {
        let params = from.map_or_else(|| json!({}), |id| json!({"from": id}));
        run(s, "comment.next", params)["comment"]["id"].as_u64()
    };
    assert_eq!(next(&mut s, None), Some(on_page), "with no place, the first is the one on page 1, the first page numbered");
    assert_eq!(next(&mut s, Some(on_page)), Some(on_back), "then the background page's");
    assert_eq!(next(&mut s, Some(on_back)), Some(on_page), "and round to the start");
}

#[test]
fn find_in_every_page_walks_them_in_the_order_they_are_numbered() {
    let dir = Dir::new();
    let (mut s, _path, _) = opened(&dir);
    let found = run(&mut s, "edit.find", json!({"what": "needle", "scope": "all"}));
    let pages: Vec<u64> = found["matches"].as_array().unwrap().iter().map(|m| m["page"].as_u64().unwrap()).collect();
    assert_eq!(pages, [2, 3, 1], "Main, Second, then the background page Frame: {found}");
    // Find Next from the last foreground page goes on to the background page, and from there round to page 1.
    let after =
        |page: u64, id: u64| json!({"what": "needle", "scope": "all", "limit": 1, "after": {"page": page, "id": id, "place": "text", "offset": 6}});
    let one = run(&mut s, "edit.find", after(3, 13));
    assert_eq!((one["matches"][0]["page"].as_u64(), one["wrapped"].as_bool()), (Some(1), Some(false)), "{one}");
    let round = run(&mut s, "edit.find", after(1, 11));
    assert_eq!((round["matches"][0]["page"].as_u64(), round["wrapped"].as_bool()), (Some(2), Some(true)), "{round}");
}
