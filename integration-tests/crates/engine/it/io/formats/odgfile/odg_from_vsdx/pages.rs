//! Pages of a VSDX file an `.odg` has no form for (`docs/commands/file.md`): a page with no size, a `BackPage` that names no background page, and background pages alone. The drawing is saved, the
//! file says what it can in their place and the save tells it.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use super::{Trip, page, rect, root_style};
use crate::run;
use crate::support::native_common::{Dir, pinned};

const SIZE: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// The pages of a drawing: the name, whether it is a background page, the name of the page behind it, its size and how many shapes it has.
type Told = (String, bool, Option<String>, [f64; 2], usize);

/// A drawing of `pages` whose root style holds the cells `root`.
fn drawing(root: &str, pages: Vec<PageSpec>) -> Vec<u8> {
    pages.into_iter().fold(VsdxBuilder::new().styles(&root_style(root)), VsdxBuilder::page).build()
}

fn spec(id: u32, name: &str, cells: &str, attrs: &str) -> PageSpec {
    PageSpec::new(id, name).sheet(cells).shapes(&rect(1, 3.0, 5.0)).attrs(attrs)
}

fn warnings(said: &Value) -> Vec<String> {
    said["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect()
}

fn told(doc: &Document) -> Vec<Told> {
    let name = |id: u32| doc.page(id).map(|page| page.name.to_string());
    let number = |page: &diacraft_doc::Page, cell: &str| page.sheet.cell(cell).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN);
    doc.pages
        .iter()
        .map(|p| (p.name.to_string(), p.background, p.back_page.and_then(name), [number(p, "PageWidth"), number(p, "PageHeight")], p.shapes.len()))
        .collect()
}

/// Checks that the file of the trip holds the pages `wanted`, that the save told `words` of it alone, and that it is saved again: unchanged, and after an edit.
fn holds(what: &str, trip: &Trip, wanted: &[Told], words: &[&str]) {
    let said = warnings(&trip.said);
    assert_eq!(said.len(), words.len(), "{what}: {said:?}");
    for word in words {
        assert!(said.iter().any(|w| w.contains(word)), "{what}: {word:?} is not in {said:?}");
    }
    assert_eq!(trip.classes(), Vec::<String>::new(), "{what}: what is told is not told twice: {}", trip.said["checked"]);
    let mut after = told(&trip.after());
    after.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(after, wanted, "{what}");
    trip.saves_again();
}

fn row(name: &str, background: bool, back: Option<&str>, size: [f64; 2], shapes: usize) -> Told {
    (name.to_owned(), background, back.map(str::to_owned), size, shapes)
}

/// A page with no size, with one side alone, with the root style's size and with no sheet at all.
#[test]
fn a_page_with_no_size_is_saved_on_letter_paper_and_told() {
    let letter = [8.5, 11.0];
    let no_size = "1 page of the drawing has no width or no height";
    let bare = PageSpec { sheet: None, ..spec(1, "Page-1", "", "") };
    for (what, root, page, size, words) in [
        ("no size", "", spec(1, "Page-1", "", ""), letter, vec![no_size]),
        ("no sheet", "", bare, letter, vec![no_size]),
        ("a width alone", "", spec(1, "Page-1", r#"<Cell N="PageWidth" V="5"/>"#, ""), [5.0, 11.0], vec![no_size]),
        ("a size of zero", "", spec(1, "Page-1", r#"<Cell N="PageWidth" V="0"/><Cell N="PageHeight" V="0"/>"#, ""), letter, vec![no_size]),
        ("the root style's size", SIZE, spec(1, "Page-1", "", ""), letter, Vec::new()),
    ] {
        let trip = Trip::of(&drawing(root, vec![page]));
        holds(what, &trip, &[row("Page-1", false, None, size, 1)], &words);
    }
}

/// **A page whose margins and orientation are formulas** (`F="Inh"`, or one of its own): the layout holds what each came to, and DiaCraft's data the formula. One with no saved value is worked out.
#[test]
fn page_cells_that_are_formulas_are_saved_and_read_back() {
    let margins = |f: &str| ["Left", "Right", "Top", "Bottom"].map(|side| format!(r#"<Cell N="Page{side}Margin" V="0.25" F="{f}"/>"#)).concat();
    for (what, root, cells) in [
        ("inherited margins", margins("Inh").replace(r#" F="Inh""#, ""), margins("Inh")),
        ("margins of its own", String::new(), margins("PageWidth/34")),
        (
            "an inherited orientation",
            r#"<Cell N="PrintPageOrientation" V="2"/>"#.to_owned(),
            r#"<Cell N="PrintPageOrientation" V="2" F="Inh"/>"#.to_owned(),
        ),
    ] {
        let trip = Trip::of(&drawing(&root, vec![spec(1, "Page-1", &format!("{SIZE}{cells}"), "")]));
        assert_eq!(warnings(&trip.said), Vec::<String>::new(), "{what}");
        trip.same();
        let sheet = |doc: &Document| doc.pages.get(0).unwrap().sheet.cells.clone();
        for name in ["PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin", "PrintPageOrientation"] {
            assert_eq!(sheet(&trip.after()).get(name), sheet(&trip.before).get(name), "{what}: {name}");
        }
    }
    let sized = r#"<Cell N="PageWidth" V="8.5" F="PageHeight*8.5/11"/><Cell N="PageHeight" V="11"/><Cell N="PageLeftMargin" F="PageWidth/34"/>"#;
    let trip = Trip::of(&drawing("", vec![spec(1, "Page-1", sized, "")]));
    holds("a width that is a formula", &trip, &[row("Page-1", false, None, [8.5, 11.0], 1)], &[]);
    let after = trip.after();
    let page = after.pages.get(0).unwrap();
    assert_eq!(page.sheet.cell("PageWidth"), trip.before.pages.get(0).unwrap().sheet.cell("PageWidth"));
    assert_eq!(page.sheet.cell("PageLeftMargin").and_then(|c| c.value.as_ref()?.number()), Some(0.25));
}

/// **A page cell that holds an element or an attribute of another program beside its formula** (`RefBy`): the layout holds its value and DiaCraft's data the rest, on a page and on a background page.
#[test]
fn page_cells_with_more_than_a_formula_are_saved_and_read_back() {
    let cells = concat!(
        r#"<Cell N="PageWidth" V="8.5" F="PageHeight*8.5/11"><RefBy T="Page" ID="0"/></Cell><Cell N="PageHeight" V="11" xmlns:o="urn:other" o:by="us"/>"#,
        r#"<Cell N="PageLeftMargin" V="0.25" F="PageWidth/34"><RefBy T="Page" ID="0"/></Cell>"#
    );
    let back = spec(2, "Back", cells, r#" Background="1""#);
    let trip = Trip::of(&drawing("", vec![spec(1, "Page-1", cells, r#" BackPage="2""#), back]));
    assert_eq!(warnings(&trip.said), Vec::<String>::new());
    trip.same();
    let after = trip.after();
    for page in &trip.before.pages {
        let read = after.pages.iter().find(|p| p.name == page.name).unwrap();
        for name in ["PageWidth", "PageHeight", "PageLeftMargin"] {
            assert_eq!(read.sheet.cell(name), page.sheet.cell(name), "{}: {name}", page.name);
        }
    }
}

/// Two pages that name no background page: one names no page of the drawing, one names a page that is none.
#[test]
fn a_back_page_that_names_no_background_page_is_left_out_and_told() {
    let bytes =
        drawing("", vec![spec(1, "Page-1", SIZE, r#" BackPage="9""#), spec(2, "Page-2", SIZE, r#" BackPage="1""#), spec(3, "Page-3", SIZE, "")]);
    let page = |name: &str| row(name, false, None, [8.5, 11.0], 1);
    holds(
        "no background",
        &Trip::of(&bytes),
        &[page("Page-1"), page("Page-2"), page("Page-3")],
        &["2 pages of the drawing name a background page that the drawing does not have"],
    );
}

/// Background pages that name each other in a ring: each draws what is behind it until the ring closes, and the file says the ring as the drawing does.
#[test]
fn background_pages_in_a_ring_are_saved() {
    let back = |id: u32, name: &str, on: u32| spec(id, name, SIZE, &format!(r#" Background="1" BackPage="{on}""#));
    let bytes = drawing("", vec![back(2, "Back", 3), back(3, "Far", 2), spec(1, "Page-1", SIZE, r#" BackPage="2""#)]);
    let size = [8.5, 11.0];
    holds(
        "a ring",
        &Trip::of(&bytes),
        &[row("Back", true, Some("Far"), size, 1), row("Far", true, Some("Back"), size, 1), row("Page-1", false, Some("Back"), size, 1)],
        &[],
    );
}

#[test]
fn background_pages_alone_are_saved_under_a_page_of_their_own() {
    let size = [8.5, 11.0];
    let word = "the drawing has no page that is not a background page";
    let back = |id: u32, name: &str, more: &str| spec(id, name, SIZE, &format!(r#" Background="1"{more}"#));
    holds(
        "one",
        &Trip::of(&drawing("", vec![back(1, "Back", "")])),
        &[row("Back", true, None, size, 1), row("Page-2", false, Some("Back"), size, 0)],
        &[word],
    );
    let two = drawing("", vec![back(1, "Back", ""), back(2, "Over", r#" BackPage="1""#)]);
    holds(
        "two",
        &Trip::of(&two),
        &[row("Back", true, None, size, 1), row("Over", true, Some("Back"), size, 1), row("Page-3", false, Some("Over"), size, 0)],
        &[word],
    );
}

/// All three in one drawing.
#[test]
fn all_that_a_page_lacks_is_told_at_once() {
    let bytes = drawing("", vec![spec(1, "Back", "", r#" Background="1" BackPage="7""#)]);
    let letter = [8.5, 11.0];
    holds(
        "all",
        &Trip::of(&bytes),
        &[row("Back", true, None, letter, 1), row("Page-2", false, Some("Back"), letter, 0)],
        &[
            "1 page of the drawing has no width or no height",
            "1 page of the drawing names a background page that the drawing does not have",
            "the drawing has no page that is not a background page",
        ],
    );
}

/// A session that opened the composed drawing and saved it as an `.odg`.
fn saved_session(dir: &Dir, bytes: &[u8]) -> Session {
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", bytes) }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    s
}

/// **The drawing in hand stays as it is, and is saved again**: with no change the file is left as it is, and after a change of the very pages the file says otherwise it holds the drawing.
#[test]
fn the_drawing_that_was_saved_so_is_saved_after_its_pages_change() {
    let back = |attrs: &str| spec(1, "Back", SIZE, attrs);
    type Edit = (&'static str, Value);
    let cases: Vec<(&str, Vec<u8>, Vec<Edit>, usize)> = vec![
        ("a size", drawing("", vec![spec(1, "Page-1", "", "")]), vec![("shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.5 }))], 1),
        (
            "a background page for one that names none",
            drawing("", vec![spec(1, "Page-1", SIZE, r#" BackPage="9""#), spec(2, "Back", SIZE, r#" Background="1""#)]),
            vec![("page.background", json!({ "page": 1, "background": 2 }))],
            0,
        ),
        ("a page beside background pages alone", drawing("", vec![back(r#" Background="1""#)]), vec![("page.add", json!({}))], 0),
        ("a background page more", drawing("", vec![back(r#" Background="1""#)]), vec![("page.add", json!({ "background": true }))], 1),
        (
            "the background page made a page",
            drawing("", vec![back(r#" Background="1""#)]),
            vec![("page.type", json!({ "page": 1, "type": "foreground" }))],
            0,
        ),
        (
            "a shape on the background page",
            drawing("", vec![back(r#" Background="1""#)]),
            vec![("shape.move", json!({ "page": 1, "ids": [1], "dx": 0.5, "dy": 0.5 }))],
            1,
        ),
    ];
    let mut wrong = Vec::new();
    for (what, bytes, edits, words) in cases {
        let dir = Dir::new();
        let mut s = saved_session(&dir, &bytes);
        let first = dir.read("b.odg");
        let again = run(&mut s, "file.save", json!({}));
        assert!(!warnings(&again).is_empty(), "{what}: every save tells it");
        assert!(dir.read("b.odg") == first, "{what}: a save with no change leaves the file as it is");
        for (id, params) in edits {
            run(&mut s, id, params);
        }
        match s.execute("file.save", &json!({})) {
            Err(e) => wrong.push(format!("{what}: not saved: {e}")),
            Ok(said) => {
                let classes = said["checked"]["classes"].as_array().map_or(0, Vec::len);
                if warnings(&said).len() != words || classes != 0 {
                    wrong.push(format!("{what}: {:?} {}", warnings(&said), said["checked"]));
                }
                let mut open = pinned();
                run(&mut open, "file.open", json!({ "path": dir.path("b.odg") }));
                let shapes = |doc: &Document| doc.pages.iter().map(|p| p.shapes.len()).sum::<usize>();
                if shapes(open.document().unwrap()) != shapes(s.document().unwrap()) {
                    wrong.push(format!("{what}: the file holds {:?}", told(open.document().unwrap())));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The pages an `.odg` can hold as they are are said nothing of.
#[test]
fn a_page_an_odg_can_hold_is_told_nothing_of() {
    let trip = Trip::of(&VsdxBuilder::new().styles(&root_style("")).page(page("", &rect(1, 3.0, 5.0))).build());
    assert_eq!(warnings(&trip.said), Vec::<String>::new());
}
