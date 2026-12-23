//! The objects a copied page holds, through the files a person saves (`docs/diacraft-format.md` 3.4 and 5.5): a drawing of two pages whose objects show one picture and have one relationship id, a
//! page copied in it, and the copy's own objects in the `.odg` file and in a VSDX file made from the `.diacraft` file, whether or not the page copied is still in the drawing.

use std::sync::Arc;

use diacraft_doc::{Document, RawNode, Shape};
use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::paste_from;
use crate::io::across::across::png;
use crate::support::native_common::{Dir, opened, pinned};
use crate::{check_session, run};

const CT_OLE: &str = "application/vnd.openxmlformats-officedocument.oleObject";

/// The size of each page: an ODG file needs one.
const SIZE: &str = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;

/// The objects of page `P1`: that of its shape of `Type` `Foreign`, and that of its shape that keeps one as markup.
const FIRST: [Option<u8>; 2] = [Some(1), Some(2)];

/// The objects of page `P2`.
const SECOND: [Option<u8>; 2] = [Some(3), Some(4)];

/// A compound file whose class ends in `number`, by which the tests tell one object from another.
fn object(number: u8) -> Vec<u8> {
    let mut bytes = vec![0u8; 1536];
    bytes[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    bytes[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    bytes[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    bytes[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    bytes[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    bytes[1024 + 0x42] = 5;
    bytes[1024 + 0x50..1024 + 0x60].copy_from_slice(&[0xDE, 0xC0, 0xA0, 0xD1, 1, 0, 0, 0x40, 0x80, 0, 0, 0, 0, 0, 0xBE, number]);
    bytes
}

fn placed(id: u32, x: u32, kind: &str) -> String {
    let cells = format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="3"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#);
    let data = r#"<ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="RID"/></ForeignData>"#.replace("RID", &format!("rId{id}"));
    format!(r#"<Shape ID="{id}" Type="{kind}">{cells}{data}</Shape>"#)
}

/// A VSDX file of the pages `P1` and `P2` and a page of one box. Each of the two holds an object (shape 1, `rId1`), an object that a shape of `Type` `Shape` keeps as it is written (shape 2,
/// `rId2`) and a box (shape 3), at the same places on both, and every object has the one picture.
fn two_pages_of_objects() -> Vec<u8> {
    let icon = format!("{DIR}/media/icon.png");
    let mut builder = VsdxBuilder::new();
    let mut parts = Pkg::new().part(&icon, "image/png", png(60));
    for (page, objects) in [(1u32, FIRST), (2, SECOND)] {
        let shapes = [placed(1, 2, "Foreign"), placed(2, 5, "Shape"), shape(3, r#"<Cell N="PinX" V="7"/><Cell N="PinY" V="3"/>"#)].concat();
        let mut spec = PageSpec::new(page, &format!("P{page}")).sheet(SIZE).shapes(&shapes);
        for (id, number) in (1u32..).zip(objects.into_iter().flatten()) {
            spec = spec.rel(&format!("rId{id}"), &format!("{OD}oleObject"), &format!("../embeddings/oleObject{number}.bin"));
            let part = format!("{DIR}/embeddings/oleObject{number}.bin");
            parts = parts.part(&part, CT_OLE, object(number)).rel(&part, "rId1", &format!("{OD}image"), "../media/icon.png");
        }
        builder = builder.page(spec);
    }
    builder.page(PageSpec::new(3, "Last").sheet(SIZE).shapes(&shape(1, r#"<Cell N="PinX" V="1"/>"#))).with(parts).build()
}

fn doc(s: &Session) -> &Document {
    s.document().unwrap()
}

fn page_id(s: &Session, name: &str) -> u32 {
    doc(s).pages.iter().find(|p| &*p.name == name).unwrap_or_else(|| panic!("no page {name}")).id
}

fn delete_pages(s: &mut Session, names: &[&str]) {
    for name in names {
        let id = page_id(s, name);
        run(s, "page.delete", json!({ "id": id }));
    }
}

/// The drawing of [`two_pages_of_objects`] opened from its file, with a copy of `P2` named `Copy`.
fn with_a_copy(dir: &Dir) -> Session {
    let mut s = opened(&dir.write("objects.vsdx", &two_pages_of_objects()));
    copy_page(&mut s, "P2", "Copy");
    s
}

fn copy_page(s: &mut Session, from: &str, name: &str) {
    let source = page_id(s, from);
    let made = run(s, "page.duplicate", json!({ "id": source }));
    run(s, "page.rename", json!({ "id": made["id"], "name": name }));
}

fn save_as(s: &mut Session, path: &str) -> Value {
    run(s, "file.save_as", json!({ "path": path }))
}

/// The relationship id that the kept markup of `shape` names.
fn kept_id(shape: &Shape) -> Option<&str> {
    shape.passthrough.iter().find_map(|placed| match &placed.node {
        RawNode::Element(data) if &*data.name == "ForeignData" => data.children.iter().find_map(|child| match child {
            RawNode::Element(rel) if &*rel.name == "Rel" => rel.attrs.get("r:id"),
            _ => None,
        }),
        _ => None,
    })
}

/// The objects that the shapes 1 and 2 of the page `name` of a VSDX file lead to, each by its number. A shape that leads to its picture, or to nothing, has none.
fn objects_of(bytes: &[u8], name: &str) -> [Option<u8>; 2] {
    let (doc, _) = diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).unwrap();
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let page = doc.pages.iter().find(|p| &*p.name == name).unwrap_or_else(|| panic!("no page {name}"));
    let rels = package.rels(page.part_name.as_deref().unwrap()).unwrap();
    [1u32, 2].map(|id| {
        let shape = page.shapes.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("the page {name} has no shape {id}"));
        let row = rels.get(shape.foreign.as_ref().and_then(|f| f.rel_id.as_deref()).or_else(|| kept_id(shape))?)?;
        let part = package.part(row.target.as_deref()?)?;
        row.ty.ends_with("/oleObject").then(|| part[1024 + 0x5F])
    })
}

/// The words of a save about objects it could not write.
fn words_of_objects(saved: &Value) -> Vec<String> {
    let words = saved["warnings"].as_array().unwrap().iter().filter_map(Value::as_str);
    words.filter(|w| w.contains("object")).map(str::to_owned).collect()
}

#[test]
fn a_copied_page_has_its_own_objects_in_a_vsdx_file_made_from_the_diacraft_file() {
    let dir = Dir::new();
    let mut s = with_a_copy(&dir);
    save_as(&mut s, &dir.path("a.diacraft"));
    let mut again = opened(&dir.path("a.diacraft"));
    let saved = save_as(&mut again, &dir.path("out.vsdx"));
    assert_eq!(words_of_objects(&saved), Vec::<String>::new(), "{saved}");
    let bytes = dir.read("out.vsdx");
    assert_eq!([objects_of(&bytes, "P1"), objects_of(&bytes, "P2"), objects_of(&bytes, "Copy")], [FIRST, SECOND, SECOND]);
    check_session(&again).unwrap();
}

#[test]
fn a_copied_page_keeps_its_objects_when_the_page_it_was_copied_from_is_taken_out() {
    let dir = Dir::new();
    // The pages are taken out before the `.diacraft` file is made.
    let mut s = with_a_copy(&dir);
    delete_pages(&mut s, &["P1", "P2"]);
    save_as(&mut s, &dir.path("before.diacraft"));
    let mut before = opened(&dir.path("before.diacraft"));
    // And after it is opened.
    let mut s = with_a_copy(&dir);
    save_as(&mut s, &dir.path("after.diacraft"));
    let mut after = opened(&dir.path("after.diacraft"));
    delete_pages(&mut after, &["P1", "P2"]);
    for (session, what) in [(&mut before, "before"), (&mut after, "after")] {
        let saved = save_as(session, &dir.path("out.vsdx"));
        assert_eq!(words_of_objects(&saved), Vec::<String>::new(), "{what}: {saved}");
        assert_eq!(objects_of(&dir.read("out.vsdx"), "Copy"), SECOND, "{what}");
    }
}

#[test]
fn the_copy_of_a_copy_has_the_objects_of_the_page_copied_first() {
    let dir = Dir::new();
    let mut s = with_a_copy(&dir);
    delete_pages(&mut s, &["P2"]);
    save_as(&mut s, &dir.path("a.diacraft"));
    let mut again = opened(&dir.path("a.diacraft"));
    copy_page(&mut again, "Copy", "Second copy");
    delete_pages(&mut again, &["Copy"]);
    save_as(&mut again, &dir.path("b.diacraft"));
    let mut last = opened(&dir.path("b.diacraft"));
    let saved = save_as(&mut last, &dir.path("out.vsdx"));
    assert_eq!(words_of_objects(&saved), Vec::<String>::new(), "{saved}");
    assert_eq!(objects_of(&dir.read("out.vsdx"), "Second copy"), SECOND);
}

/// The drawing of [`with_a_copy`] as a version of DiaCraft that knew no source of an object wrote it.
fn without_sources(doc: &Document) -> Document {
    let mut old = doc.clone();
    let at = old.pages.iter().position(|p| &*p.name == "Copy").unwrap();
    let page = Arc::make_mut(old.pages.get_mut(at).unwrap());
    for n in 0..page.shapes.len() {
        let mut shape = Shape::clone(page.shapes.get(n).unwrap());
        shape.set_rel_source(None);
        page.shapes.set(n, Arc::new(shape)).unwrap();
    }
    old
}

#[test]
fn a_file_that_does_not_say_where_the_objects_of_a_copied_page_are_opens_and_a_save_as_vsdx_gives_the_copy_none_and_says_so() {
    let dir = Dir::new();
    let s = with_a_copy(&dir);
    let old = without_sources(doc(&s));
    let bytes = diacraft_native::write(&old, &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap().bytes;
    let mut again = opened(&dir.write("old.diacraft", &bytes));
    let saved = save_as(&mut again, &dir.path("out.vsdx"));
    let words = words_of_objects(&saved);
    assert_eq!(words.len(), 1, "{saved}");
    assert!(words[0].starts_with("2 shapes of the page \"Copy\" were saved without their embedded objects"), "{words:?}");
    let out = dir.read("out.vsdx");
    assert_eq!([objects_of(&out, "P1"), objects_of(&out, "P2"), objects_of(&out, "Copy")], [FIRST, SECOND, [None, None]]);
    let back = opened(&dir.path("out.vsdx"));
    let page = page_id(&back, "Copy");
    let shown = doc(&back).page(page).unwrap().shapes.iter().find(|s| s.id == 1).and_then(|s| s.foreign.clone()).unwrap();
    assert_eq!(shown.picture.as_ref().map(|media| media.bytes.to_vec()), Some(png(60)), "the shape shows its picture");
}

#[test]
fn a_drawing_says_the_later_version_of_the_format_only_while_a_copied_page_holds_an_object() {
    let dir = Dir::new();
    let path = dir.write("objects.vsdx", &two_pages_of_objects());
    let mut plain = opened(&path);
    let saved = save_as(&mut plain, &dir.path("plain.diacraft"));
    assert_eq!(saved["format"], "1.1", "no page is a copy");
    let mut s = opened(&path);
    copy_page(&mut s, "P2", "Copy");
    copy_page(&mut s, "Last", "Box copy");
    assert_eq!(save_as(&mut s, &dir.path("a.diacraft"))["format"], "1.2");
    let mut again = Session::isolated();
    let answer = run(&mut again, "file.open", json!({ "path": dir.path("a.diacraft") }));
    assert_eq!((&answer["file"]["format"], &answer["file"]["warning_count"]), (&json!("1.2"), &json!(0)), "{answer}");
    // The copy with the objects is taken out again: the copy of the page of a box needs nothing new.
    delete_pages(&mut s, &["Copy"]);
    assert_eq!(save_as(&mut s, &dir.path("b.diacraft"))["format"], "1.1");
}

/// The object that the object frame of the page `name` of a drawing opened from an ODG file names, by its number.
fn framed_object(doc: &Document, name: &str) -> Option<u8> {
    let page = doc.pages.iter().find(|p| &*p.name == name).unwrap_or_else(|| panic!("no page {name}"));
    let href = page.shapes.iter().find_map(|shape| {
        shape.ext.get()?.odf.kept.kept.iter().find_map(|placed| match &placed.node {
            RawNode::Element(e) if &*e.name == "draw:object-ole" => e.attrs.get("xlink:href").map(str::to_owned),
            _ => None,
        })
    })?;
    let entry = doc.parts.iter().find(|p| Some(&*p.name) == href.strip_prefix("./"))?;
    entry.bytes.get(1024 + 0x5F).copied()
}

/// The ODG file holds the object of the copy's shape of `Type` `Foreign` as an object frame, and that of its other shape as DiaCraft data. The first is asked for in the ODG file alone: a VSDX file
/// made from that file shows the picture of an object frame that was made from a VSDX object, on every page.
#[test]
fn a_copied_page_has_its_own_objects_in_the_odg_file_and_what_that_carries_in_a_vsdx_file_made_from_it() {
    let dir = Dir::new();
    for taken_out in [&[][..], &["P1", "P2"][..]] {
        let mut s = with_a_copy(&dir);
        delete_pages(&mut s, taken_out);
        save_as(&mut s, &dir.path("a.odg"));
        let mut again = opened(&dir.path("a.odg"));
        assert_eq!(framed_object(doc(&again), "Copy"), SECOND[0], "without {taken_out:?}");
        let saved = save_as(&mut again, &dir.path("out.vsdx"));
        assert_eq!(objects_of(&dir.read("out.vsdx"), "Copy")[1], SECOND[1], "without {taken_out:?}: {saved}");
    }
}

#[test]
fn a_save_into_the_vsdx_file_itself_writes_nothing_of_where_the_objects_came_from() {
    let dir = Dir::new();
    let mut s = with_a_copy(&dir);
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(words_of_objects(&saved), Vec::<String>::new(), "{saved}");
    save_as(&mut s, &dir.path("a.diacraft"));
    let mut again = opened(&dir.path("a.diacraft"));
    save_as(&mut again, &dir.path("model.vsdx"));
    for name in ["objects.vsdx", "model.vsdx"] {
        let bytes = dir.read(name);
        assert_eq!(objects_of(&bytes, "Copy"), SECOND, "{name}");
        let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
        for part in package.parts() {
            let text = String::from_utf8_lossy(package.part(part).unwrap());
            assert!(!text.contains("rel-source"), "{name}: {part}");
        }
    }
}

#[test]
fn an_object_of_a_copied_page_that_is_pasted_in_another_drawing_is_a_picture_that_names_no_part() {
    let dir = Dir::new();
    let mut s = with_a_copy(&dir);
    let copy = page_id(&s, "Copy");
    run(&mut s, "edit.copy", json!({ "ids": [1], "page": copy }));
    let bytes = s.clipboard_fragment().unwrap().unwrap().fragment;
    let mut other = pinned();
    paste_from(&mut other, &bytes);
    let shapes: Vec<Arc<Shape>> = doc(&other).pages.iter().flat_map(|p| p.shapes.iter().cloned().collect::<Vec<_>>()).collect();
    assert_eq!(shapes.len(), 1);
    assert_eq!(shapes[0].rel_source(), None);
    assert!(shapes[0].foreign.as_ref().is_some_and(|f| f.rel_id.is_none() && f.picture.is_some()), "{:?}", shapes[0].foreign);
    assert_eq!(save_as(&mut other, &dir.path("other.diacraft"))["format"], "1.1");
}
