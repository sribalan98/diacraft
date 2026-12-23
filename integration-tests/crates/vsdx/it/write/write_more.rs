//! Saving, the harder inputs: a part that carries a prefix, a byte order mark and the older namespace; two pages that share a part; a
//! page of a hundred thousand shapes; groups nested to the cap; and generated edits, each written and read back as the model.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{Namespace, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteError, WriteOptions, Written, read, write_with};
use proptest::prelude::*;

use crate::read_ok;

fn save(doc: &Document, original: &[u8], baseline: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

fn part(bytes: &[u8], name: &str) -> String {
    let pkg = Package::read(bytes, &Limits::default()).unwrap();
    String::from_utf8(pkg.part(name).unwrap_or_else(|| panic!("no part {name}")).to_vec()).unwrap()
}

fn set(doc: &mut Document, page: u32, at: u32, name: &str, value: &str) {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page), at));
    doc.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(Value::from_text(value)), WriteOrigin::Drawing).unwrap();
}

fn new_shape(id: u32) -> Arc<diacraft_doc::Shape> {
    DocBuilder::new()
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(id).cell("PinX", "1").text("t")))
        .build()
        .pages
        .get(0)
        .unwrap()
        .shapes
        .get(0)
        .unwrap()
        .clone()
}

fn push_shape(doc: &mut Document, page: usize, shape: Arc<diacraft_doc::Shape>) {
    let mut p = (**doc.pages.get(page).unwrap()).clone();
    p.shapes.push(shape);
    doc.pages.set(page, Arc::new(p)).unwrap();
}

#[test]
fn a_prefixed_part_with_a_byte_order_mark_and_the_older_namespace_is_patched_in_its_own_style() {
    // A page part in the older namespace, every element prefixed `v:`, with a BOM, a declaration, CR LF line ends and a comment after the root.
    let page = "\u{FEFF}<?xml version='1.0' encoding='utf-8'?>\r\n<v:PageContents xmlns:v='http://schemas.microsoft.com/office/visio/2011/1/core' xmlns:r='http://schemas.openxmlformats.org/officeDocument/2006/relationships' xml:space='preserve'>\r\n<v:Shapes>\r\n<v:Shape ID='1'><v:Cell N='PinX' V='1'/></v:Shape>\r\n</v:Shapes>\r\n</v:PageContents>\r\n<!-- after -->";
    let original = VsdxBuilder::new().namespace(Namespace::Core2011).page(PageSpec::new(1, "A").part(page)).build();
    let (mut doc, _) = read_ok(&original);
    let baseline = doc.clone();
    set(&mut doc, 1, 0, "PinX", "9");
    push_shape(&mut doc, 0, new_shape(7));
    let written = save(&doc, &original, &baseline);
    let out = part(&written.bytes, "/visio/pages/page1.xml");
    assert!(out.starts_with("\u{FEFF}<?xml version='1.0' encoding='utf-8'?>\r\n<v:PageContents"), "the prolog is the original's: {out:?}");
    assert!(out.ends_with("</v:PageContents>\r\n<!-- after -->"), "the epilog is the original's: {out:?}");
    assert!(out.contains("<v:Cell N=\"PinX\" V=\"9\"/>"), "{out}");
    assert!(
        out.contains("<v:Shape ID=\"7\"><v:Cell N=\"PinX\" V=\"1\"/><v:Text>t</v:Text></v:Shape>"),
        "a new shape is written in the part's prefix: {out}"
    );
    // A parser reads CR LF between elements as LF (XML 1.0 section 2.11), so the white space of a part that is written again is LF; what the
    // part says outside its root (the declaration, the comment after it) is copied as it was.
    assert!(out.contains("\n</v:Shapes>"), "the white space around the shapes is the original's: {out:?}");
    // It reads back, in the same namespace, with the new shape.
    let (back, report) = read(&written.bytes, &diacraft_vsdx::Limits::default()).unwrap();
    assert_eq!(back.pages.get(0).unwrap().shapes.len(), 2);
    assert_eq!(report.namespaces.core_2011, 4, "{:?}", report.namespaces);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
}

#[test]
fn a_cell_and_a_row_added_to_a_shape_of_a_prefixed_part_are_written_in_the_prefix_of_the_part() {
    // The part declares its namespace for `v:` alone, so an element with no prefix is in no namespace, and a program that reads the format's own skips it.
    let page = format!(
        concat!(
            "<v:PageContents xmlns:v=\"{}\"><v:Shapes><v:Shape ID=\"1\"><v:Cell N=\"PinX\" V=\"1\"/>",
            "<v:Section N=\"User\"><v:Row N=\"a\"><v:Cell N=\"Value\" V=\"1\"/></v:Row></v:Section></v:Shape></v:Shapes></v:PageContents>"
        ),
        diacraft_testkit::package::NS_2012
    );
    let original = VsdxBuilder::new().page(PageSpec::new(1, "A").part(&page)).build();
    let (mut doc, _) = read_ok(&original);
    let baseline = doc.clone();
    set(&mut doc, 1, 0, "LineWeight", "0.5");
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    let row = CellAddr::in_row("User", None, diacraft_doc::RowKey::name("b"), "Value");
    doc.write_cell(&sheet, &row, CellEdit::Value(Value::from_text("2")), WriteOrigin::Drawing).unwrap();
    let written = save(&doc, &original, &baseline);
    let out = part(&written.bytes, "/visio/pages/page1.xml");
    assert!(out.contains("LineWeight") && out.contains("N=\"b\""), "the edit is in the part: {out}");
    let bare: Vec<&str> = ["<Cell", "<Row", "<Section"].into_iter().filter(|tag| out.contains(tag)).collect();
    assert!(bare.is_empty(), "elements in no namespace, {bare:?}, in {out}");
}

#[test]
fn a_cell_added_to_a_page_sheet_of_a_prefixed_pages_part_is_written_in_the_prefix_of_the_part() {
    use diacraft_testkit::package::{NS_2012, NS_R};
    let pages = format!(
        concat!(
            "<v:Pages xmlns:v=\"{}\" xmlns:r=\"{}\"><v:Page ID=\"1\" Name=\"A\" NameU=\"A\">",
            "<v:PageSheet><v:Cell N=\"PageWidth\" V=\"8.5\"/></v:PageSheet><v:Rel r:id=\"rId1\"/></v:Page></v:Pages>"
        ),
        NS_2012, NS_R
    );
    let original = VsdxBuilder::new()
        .page(PageSpec::new(1, "A"))
        .pkg()
        .map_parts(|name, bytes| {
            if name.ends_with("pages/pages.xml") {
                *bytes = pages.clone().into_bytes();
            }
        })
        .build();
    let (mut doc, _) = read_ok(&original);
    let baseline = doc.clone();
    doc.write_cell(&SheetRef::Page(1), &CellAddr::direct("PageHeight"), CellEdit::Value(Value::from_text("11")), WriteOrigin::Drawing).unwrap();
    let written = save(&doc, &original, &baseline);
    let out = part(&written.bytes, "/visio/pages/pages.xml");
    assert!(out.contains("PageHeight"), "the edit is in the part: {out}");
    assert!(!out.contains("<Cell"), "an element in no namespace in {out}");
}

#[test]
fn a_marker_put_into_the_text_of_a_shape_of_a_prefixed_part_is_written_in_the_prefix_of_the_part() {
    let page = format!(
        "<v:PageContents xmlns:v=\"{}\"><v:Shapes><v:Shape ID=\"1\"><v:Cell N=\"PinX\" V=\"1\"/><v:Text>a</v:Text></v:Shape></v:Shapes></v:PageContents>",
        diacraft_testkit::package::NS_2012
    );
    let original = VsdxBuilder::new().page(PageSpec::new(1, "A").part(&page)).build();
    let (mut doc, _) = read_ok(&original);
    let baseline = doc.clone();
    let mut page = (**doc.pages.get(0).unwrap()).clone();
    let mut shape = (**page.shapes.get(0).unwrap()).clone();
    let parts = vec![diacraft_doc::TextPart::Cp(0), diacraft_doc::TextPart::Chars(Arc::from("b"))];
    shape.text = Some(Arc::new(diacraft_doc::Text { parts, ..Default::default() }));
    page.shapes.set(0, Arc::new(shape)).unwrap();
    doc.pages.set(0, Arc::new(page)).unwrap();
    let written = save(&doc, &original, &baseline);
    let out = part(&written.bytes, "/visio/pages/page1.xml");
    assert!(out.contains(":cp IX=\"0\"") || out.contains("<cp "), "the marker is in the part: {out}");
    assert!(!out.contains("<cp "), "an element in no namespace in {out}");
}

#[test]
fn two_pages_that_share_a_part_cannot_be_edited_in_one() {
    use diacraft_testkit::package::{CT_DRAWING, CT_PAGE, CT_PAGES, NS_2012, NS_R, VIS};
    // Two rows of the pages index with relationships to one part, built by hand.
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let pages = root("Pages", "<Page ID=\"1\" Name=\"A\"><Rel r:id=\"rId1\"/></Page><Page ID=\"2\" Name=\"B\"><Rel r:id=\"rId2\"/></Page>");
    let page = root("PageContents", &format!("<Shapes>{}</Shapes>", shape(1, &cell("PinX", "1"))));
    let original = Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part("/visio/document.xml", CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), "visio/document.xml")
        .part("/visio/pages/pages.xml", CT_PAGES, pages)
        .rel("/visio/document.xml", "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part("/visio/pages/page1.xml", CT_PAGE, page)
        .rel("/visio/pages/pages.xml", "rId1", &format!("{VIS}page"), "page1.xml")
        .rel("/visio/pages/pages.xml", "rId2", &format!("{VIS}page"), "page1.xml")
        .build();
    let (doc, _) = read_ok(&original);
    assert_eq!(doc.pages.len(), 2);
    // Nothing edited: saved as it is.
    let same = save(&doc, &original, &doc);
    assert_eq!(part(&same.bytes, "/visio/pages/page1.xml"), part(&original, "/visio/pages/page1.xml"));
    // An edit to one of the two would have to be an edit to the other: refused, and nothing is written.
    let mut edited = doc.clone();
    set(&mut edited, 1, 0, "PinX", "2");
    let error = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap_err();
    assert!(matches!(error, WriteError::Unsupported("an edit to a page whose part another page shares")), "{error}");
}

/// A drawing built by hand: the pages index with the rows `pages`, the masters index with the rows `masters`, the rows of their relationships `rels` as `(kind, Id, target)`, and the parts
/// `parts` as `(kind, file, the root's inside)`; a `kind` is `page` or `master`. A relationship may name a part that is not there.
fn by_hand(pages: &str, masters: &str, rels: &[(&str, &str, &str)], parts: &[(&str, &str, &str)]) -> Vec<u8> {
    use diacraft_testkit::package::{CT_DRAWING, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, DIR, NS_2012, NS_R, VIS};
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let document = format!("{DIR}/document.xml");
    let index = |kind: &str| format!("{DIR}/{kind}s/{kind}s.xml");
    let mut pkg = Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part("/visio/document.xml", CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part(&index("page"), CT_PAGES, root("Pages", pages))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&index("master"), CT_MASTERS, root("Masters", masters))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml");
    for (kind, file, inner) in parts {
        let (content_type, element) = if *kind == "page" { (CT_PAGE, "PageContents") } else { (CT_MASTER, "MasterContents") };
        pkg = pkg.part(&format!("{DIR}/{kind}s/{file}"), content_type, root(element, inner));
    }
    for (kind, id, target) in rels {
        pkg = pkg.rel(&index(kind), id, &format!("{VIS}{kind}"), target);
    }
    pkg.build()
}

fn page_row(id: u32, name: &str) -> String {
    format!("<Page ID=\"{id}\" Name=\"{name}\"><Rel r:id=\"rId{id}\"/></Page>")
}

fn one_shape() -> String {
    format!("<Shapes>{}</Shapes>", shape(1, &cell("PinX", "1")))
}

/// What a save of `edited` over `original` gives, with `baseline` as what the file was read as.
fn refusal(edited: &Document, original: &[u8], baseline: &Document) -> WriteError {
    write_with(edited, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default()).unwrap_err()
}

#[test]
fn an_edit_to_a_page_whose_part_is_not_in_the_file_is_refused_in_words() {
    let original = by_hand(&page_row(1, "A"), "", &[("page", "rId1", "page9.xml")], &[]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    push_shape(&mut edited, 0, new_shape(7));
    let error = refusal(&edited, &original, &doc);
    assert!(matches!(error, WriteError::Unsupported("an edit to a page whose part is not in the file")), "{error}");
}

#[test]
fn an_edit_to_a_master_whose_part_is_not_in_the_file_is_refused_in_words() {
    let row = "<Master ID=\"1\" Name=\"M\" NameU=\"M\"><Rel r:id=\"rId1\"/></Master>";
    let original = by_hand("", row, &[("master", "rId1", "master9.xml")], &[]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    let mut master = (**edited.masters.get(0).unwrap()).clone();
    master.shapes.push(new_shape(7));
    edited.masters.set(0, Arc::new(master)).unwrap();
    let error = refusal(&edited, &original, &doc);
    assert!(matches!(error, WriteError::Unsupported("an edit to a master whose part is not in the file")), "{error}");
}

/// Page 1 has a part that holds no `Shapes`, pages 2 and 3 share a part: the baseline gives page 1 a shape the part lacks, so that its patch fails.
fn pages_in_trouble(order: [u32; 3]) -> (Vec<u8>, Document) {
    let rows: String = order.iter().map(|id| page_row(*id, &format!("P{id}"))).collect();
    let original = by_hand(
        &rows,
        "",
        &[("page", "rId1", "page1.xml"), ("page", "rId2", "page2.xml"), ("page", "rId3", "page2.xml")],
        &[("page", "page1.xml", ""), ("page", "page2.xml", &one_shape())],
    );
    let (mut doc, _) = read_ok(&original);
    let at = order.iter().position(|id| *id == 1).unwrap();
    push_shape(&mut doc, at, new_shape(5));
    (original, doc)
}

#[test]
fn a_patch_that_fails_before_a_refused_page_is_the_error_given() {
    let (original, baseline) = pages_in_trouble([1, 2, 3]);
    let mut edited = baseline.clone();
    push_shape(&mut edited, 0, new_shape(7));
    push_shape(&mut edited, 1, new_shape(8));
    let error = refusal(&edited, &original, &baseline);
    assert!(matches!(error, WriteError::Mismatch("a part lacks the shapes the model was read from")), "{error}");
}

#[test]
fn a_refused_page_stops_the_walk_before_the_pages_after_it() {
    let (original, baseline) = pages_in_trouble([2, 3, 1]);
    let mut edited = baseline.clone();
    push_shape(&mut edited, 0, new_shape(8));
    push_shape(&mut edited, 2, new_shape(7));
    let error = refusal(&edited, &original, &baseline);
    assert!(matches!(error, WriteError::Unsupported("an edit to a page whose part another page shares")), "{error}");
}

#[test]
fn a_page_of_a_hundred_thousand_shapes_is_patched_in_time_and_the_rest_is_kept() {
    let mut xml = String::new();
    for id in 1..=100_000u32 {
        xml.push_str(&shape(id, &format!("{}{}", cell("PinX", &id.to_string()), cell("PinY", "1"))));
    }
    let original =
        VsdxBuilder::new().page(PageSpec::new(1, "Big").shapes(&xml)).page(PageSpec::new(2, "Small").shapes(&shape(1, &cell("PinX", "1")))).build();
    let (mut doc, _) = read_ok(&original);
    let baseline = doc.clone();
    set(&mut doc, 1, 54_321, "PinX", "-1");
    push_shape(&mut doc, 0, new_shape(100_001));
    let written = save(&doc, &original, &baseline);
    let out = part(&written.bytes, "/visio/pages/page1.xml");
    assert_eq!(out.matches("<Shape ").count(), 100_001);
    assert!(out.contains("V=\"-1\""));
    assert_eq!(part(&written.bytes, "/visio/pages/page2.xml"), part(&original, "/visio/pages/page2.xml"));
    assert_eq!(written.document.pages.get(0).unwrap().shapes.len(), 100_001);
}

#[test]
fn groups_nested_as_deep_as_xml_allows_are_written_and_deeper_ones_are_refused_not_overflowed() {
    // A group costs two levels of XML (`Shape` and `Shapes`) and the reader's cap on XML depth is 200, so about 98 levels of groups read. The model
    // allows 200, which no file can hold: the writer's own recursion is bounded by that, and what is deeper than a file can hold is refused by the
    // check that reads the file just made, and never returned.
    let nested = |levels: u32| {
        let mut leaf = ShapeBuilder::new(5000).cell("PinX", "1");
        for id in (1..=levels).rev() {
            leaf = ShapeBuilder::new(id).group().child(leaf);
        }
        DocBuilder::new().page(1, PageBuilder::new().shape(leaf)).build()
    };
    let handle = std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(move || {
            let written = write_with(&nested(95), None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(written.read_back.stats.max_shape_depth, 96);
            let error = write_with(&nested(120), None, &WriteOptions::default()).unwrap_err();
            assert!(matches!(error, WriteError::SelfCheck(_)), "{error}");
            let error = write_with(&nested(250), None, &WriteOptions::default()).unwrap_err();
            assert!(matches!(error, WriteError::Limit(_)), "{error}");
        })
        .unwrap();
    handle.join().unwrap();
}

#[test]
fn a_shape_with_thousands_of_cells_and_a_section_of_thousands_of_rows_round_trips() {
    let mut s = ShapeBuilder::new(1);
    for i in 0..3000 {
        s = s.cell(&format!("User.Cell{i:05}"), &i.to_string());
    }
    for i in 0..20_000u32 {
        s = s.row_cell("Geometry", Some(0), diacraft_doc::RowKey::Ix(i + 1), "X", &i.to_string());
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(s)).build();
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(written.document.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.len(), 3000);
    // Edit one row in the middle: patched through the row table, not a scan of 20,000.
    let mut edited = written.document.clone();
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    let addr = CellAddr::in_row("Geometry", Some(0), diacraft_doc::RowKey::Ix(10_000), "X");
    edited.write_cell(&sheet, &addr, CellEdit::Value(Value::from_text("-5")), WriteOrigin::Drawing).unwrap();
    let again = save(&edited, &written.bytes, &written.document);
    assert_eq!(part(&again.bytes, "/visio/pages/page1.xml").matches("V=\"-5\"").count(), 1);
}

// ----------------------------------------------------------------------------------------------------------------- generated

fn arb_text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            Just('&'),
            Just('<'),
            Just('>'),
            Just('"'),
            Just('\''),
            Just('\n'),
            Just('\t'),
            Just(' '),
            Just('1'),
            Just('.'),
            Just('#'),
            any::<char>().prop_filter("xml char", |c| matches!(*c, '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}'))
        ],
        0..10,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Any values, formulas, names and texts: a new drawing writes and reads back as the model; the same drawing edited and written
    /// again reads back as the edited model, and a cell nobody wrote keeps the text it had.
    #[test]
    fn generated_drawings_and_edits_round_trip(
        values in proptest::collection::vec(arb_text(), 1..6),
        formulas in proptest::collection::vec(arb_text(), 1..4),
        title in "[A-Za-z0-9 &<>]{0,12}",
        extra in 0usize..4,
        change in arb_text(),
    ) {
        let mut shape = ShapeBuilder::new(1).named(&values[0], &values[0]);
        for (i, v) in values.iter().enumerate() {
            shape = shape.cell(&format!("User.V{i}"), v);
        }
        for (i, f) in formulas.iter().enumerate() {
            shape = shape.formula(&format!("User.F{i}"), f, "1");
        }
        shape = shape.text(&format!("t{}", values[0]));
        let mut doc = DocBuilder::new().page(1, PageBuilder::new().name("P").shape(shape)).build();
        doc.title = Arc::from(title.as_str());
        let written = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
        prop_assert_eq!(written.document.pages.get(0).unwrap().shapes.get(0).unwrap(), doc.pages.get(0).unwrap().shapes.get(0).unwrap());
        prop_assert_eq!(&written.document.title, &doc.title);
        // Edit: a cell, and some more shapes.
        let mut edited = written.document.clone();
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
        edited.write_cell(&sheet, &CellAddr::direct("User.V0"), CellEdit::Value(Value::from_text(&change)), WriteOrigin::Drawing).unwrap();
        for i in 0..extra {
            push_shape(&mut edited, 0, new_shape(10 + i as u32));
        }
        let again = save(&edited, &written.bytes, &written.document);
        let page = again.document.pages.get(0).unwrap();
        prop_assert_eq!(page.shapes.len(), 1 + extra);
        let first = page.shapes.get(0).unwrap();
        prop_assert_eq!(first.sheet.cells.get("User.V0").unwrap().value.as_ref().unwrap().text(), change.as_str());
        if values.len() > 1 {
            // The cells nobody wrote are as they were, to the character.
            prop_assert_eq!(first.sheet.cells.get("User.V1"), written.document.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get("User.V1"));
        }
    }
}
