//! Which object the copy of a page keeps when the objects of two pages show one picture.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Page, Shape};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, work, write_with};

use crate::read_ok;
use crate::write::model::model_writer::{CT_OLE, package};

const OBJECT: &str = r#"<Shape ID="1" Type="Foreign"><ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId1"/></ForeignData></Shape>"#;

/// The icon the objects of a file have between them.
const ICON: [u8; 6] = [1, 0, 0, 0, 9, 9];

/// A picture of its own that is the very icon of the objects.
const PICTURE: &str = r#"<Shape ID="1" Type="Foreign"><ForeignData ForeignType="EnhMetaFile"><Rel r:id="rId1"/></ForeignData></Shape>"#;

/// An object on a shape whose `Type` is not `Foreign`, which the reader keeps as it is written.
const KEPT: &str = r#"<Shape ID="1" Type="Shape"><ForeignData ForeignType="Object" ObjectType="2"><Rel r:id="rId1"/></ForeignData></Shape>"#;

const PATHS: [Path; 2] = [Path::Splice, Path::Model];

/// Which writer.
#[derive(Clone, Copy, Debug)]
enum Path {
    Splice,
    Model,
}

fn save(doc: &Document, original: &[u8], path: Path) -> Written {
    let opts = WriteOptions::default();
    let result = match path {
        Path::Splice => write_with(doc, Some(&OriginalBytes { bytes: original, baseline: None }), &opts),
        Path::Model => write_with(doc, None, &opts),
    };
    result.unwrap_or_else(|e| panic!("{path:?}: the save refused: {e}"))
}

/// A file of a page for each of `objects`, whose shape is `shape` and names `rId1`, the object of that number, and a last page of one box. Every object has the one icon for its picture.
fn pages_of(shape_text: &str, objects: &[u32]) -> Vec<u8> {
    let mut builder = VsdxBuilder::new();
    let mut parts = Pkg::new().part(&format!("{DIR}/media/icon.emf"), "image/x-emf", ICON);
    for (id, object) in (1u32..).zip(objects) {
        let target = format!("../embeddings/oleObject{object}.bin");
        builder = builder.page(PageSpec::new(id, &format!("P{id}")).shapes(shape_text).rel("rId1", &format!("{OD}oleObject"), &target));
    }
    for object in objects.iter().collect::<BTreeSet<_>>() {
        let part = format!("{DIR}/embeddings/oleObject{object}.bin");
        parts = parts.part(&part, CT_OLE, format!("object {object}").into_bytes()).rel(&part, "rId1", &format!("{OD}image"), "../media/icon.emf");
    }
    let last = u32::try_from(objects.len()).unwrap() + 1;
    builder.page(PageSpec::new(last, "Box").shapes(&shape(1, &cell("PinX", "1")))).with(parts).build()
}

/// A page put last that holds `count` shapes equal to the first of page `from` and sharing nothing with it, and that says nothing of where they came from. → its `ID`.
fn add_alike(doc: &mut Document, from: u32, count: u32) -> u32 {
    let source = doc.page(from).unwrap().shapes.get(0).cloned().unwrap();
    let id = doc.pages.iter().map(|p| p.id).max().unwrap() + 1;
    let mut page = Page::new(id, "Alike");
    for n in 1..=count {
        let mut copy = Shape::clone(&source);
        copy.id = n;
        copy.foreign = copy.foreign.map(|foreign| Arc::new(ForeignData::clone(&foreign)));
        copy.passthrough = diacraft_doc::Passthrough::from_nodes(copy.passthrough.iter().cloned().collect());
        page.shapes.push(Arc::new(copy));
    }
    doc.pages.push(Arc::new(page));
    id
}

fn remove_page(doc: &mut Document, id: u32) {
    let at = doc.pages.iter().position(|p| p.id == id).unwrap();
    doc.pages.remove(at).unwrap();
}

/// The last word of the type of each relationship of page `page` of a file, with the bytes of the part it leads to.
fn rows_of(bytes: &[u8], page: u32) -> Vec<(String, Vec<u8>)> {
    let (back, _) = read_ok(bytes);
    let part = back.page(page).unwrap().part_name.clone().unwrap();
    let package = package(bytes);
    let rels = package.rels(&part).unwrap();
    let ty = |row: &diacraft_opc::Rel| row.ty.rsplit('/').next().unwrap_or_default().to_owned();
    rels.items.iter().map(|row| (ty(row), package.part(row.target.as_deref().unwrap()).unwrap().to_vec())).collect()
}

/// The words of a save for the shapes of the page `Alike` it wrote without their objects.
fn without_objects(written: &Written) -> Vec<&str> {
    written.warnings.iter().map(String::as_str).filter(|w| w.contains("without")).collect()
}

/// A file with an object on each of its two pages: each page names its object `rId1`, and the two objects have one picture between them.
fn two_objects() -> Vec<u8> {
    let mut builder = VsdxBuilder::new();
    let mut parts = Pkg::new().part(&format!("{DIR}/media/icon.emf"), "image/x-emf", ICON);
    for page in 1..=2u32 {
        let object = format!("{DIR}/embeddings/oleObject{page}.bin");
        let target = format!("../embeddings/oleObject{page}.bin");
        builder = builder.page(PageSpec::new(page, &format!("P{page}")).shapes(OBJECT).rel("rId1", &format!("{OD}oleObject"), &target));
        parts = parts.part(&object, CT_OLE, format!("object {page}").into_bytes()).rel(&object, "rId1", &format!("{OD}image"), "../media/icon.emf");
    }
    builder.with(parts).build()
}

/// The drawing of [`two_objects`] with page 3, a copy of page 2, as it is once it was kept in a file of another format and opened again: the shapes of the copy are equal to those of page 2 and share
/// nothing with them.
fn with_a_copy_of_page_2() -> Document {
    let (mut doc, _) = read_ok(&two_objects());
    let mut copy = Page::clone(doc.page(2).unwrap());
    copy.id = 3;
    copy.name = Arc::from("Copy");
    copy.name_u = Some(Arc::clone(&copy.name));
    copy.leave_package();
    let mut shape = Shape::clone(copy.shapes.get(0).unwrap());
    shape.foreign = Some(Arc::new(ForeignData::clone(shape.foreign.as_ref().unwrap())));
    copy.shapes.set(0, Arc::new(shape)).unwrap();
    doc.pages.push(Arc::new(copy));
    doc
}

/// The bytes of the object the page `page` leads to in the file the model writer makes of `doc`.
fn object_of(doc: &Document, page: u32) -> String {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap();
    let (back, _) = read_ok(&written.bytes);
    let part = back.page(page).unwrap().part_name.clone().unwrap();
    let package = package(&written.bytes);
    let rels = package.rels(&part).unwrap();
    let object = rels.items.iter().find(|row| row.ty == format!("{OD}oleObject")).and_then(|row| row.target.clone()).unwrap();
    String::from_utf8(package.part(&object).unwrap().to_vec()).unwrap()
}

#[test]
fn a_copy_of_a_page_keeps_the_object_of_the_page_it_was_copied_from() {
    let doc = with_a_copy_of_page_2();
    assert_eq!(object_of(&doc, 2), "object 2");
    assert_eq!(object_of(&doc, 3), "object 2", "the copy of page 2");
}

#[test]
fn a_copy_keeps_its_object_in_every_save_when_the_pages_of_both_objects_are_taken_out() {
    let mut doc = with_a_copy_of_page_2();
    doc.pages.remove(0).unwrap();
    doc.pages.remove(0).unwrap();
    let written: BTreeSet<String> = (0..24).map(|_| object_of(&doc, 3)).collect();
    assert_eq!(written, BTreeSet::from(["object 2".to_owned()]), "the objects the copy of page 2 had in 24 saves of one drawing");
}

#[test]
fn a_shape_that_may_be_of_two_pages_with_two_objects_is_saved_with_its_picture_alone_and_the_save_says_so() {
    let bytes = pages_of(OBJECT, &[1, 2]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 2, 1);
        let written = save(&doc, &bytes, path);
        assert_eq!(
            rows_of(&written.bytes, page),
            [("image".to_owned(), ICON.to_vec())],
            "{path:?}: the shape leads to its picture, and to neither object"
        );
        let shown = read_ok(&written.bytes).0.page(page).unwrap().shapes.get(0).and_then(|s| s.foreign.clone()).unwrap();
        assert_eq!(shown.picture.as_ref().map(|media| media.bytes.to_vec()), Some(ICON.to_vec()), "{path:?}: the shape shows its picture");
        assert_eq!(
            without_objects(&written),
            [
                "1 shape of the page \"Alike\" was saved without its embedded object: more than one object fits it, and the drawing does not say which is the right one"
            ],
            "{path:?}"
        );
        for (page, object) in [(1, "object 1"), (2, "object 2")] {
            assert_eq!(rows_of(&written.bytes, page), [("oleObject".to_owned(), object.as_bytes().to_vec())], "{path:?}: page {page}");
        }
    }
}

#[test]
fn a_shape_that_may_be_of_two_pages_keeps_an_object_they_have_between_them() {
    let bytes = pages_of(OBJECT, &[1, 1]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 2, 3);
        let written = save(&doc, &bytes, path);
        assert_eq!(rows_of(&written.bytes, page), [("oleObject".to_owned(), b"object 1".to_vec())], "{path:?}");
        assert_eq!(without_objects(&written), Vec::<&str>::new(), "{path:?}");
    }
}

#[test]
fn a_shape_that_may_be_of_a_page_there_is_or_of_one_taken_out_is_given_the_object_of_neither() {
    let bytes = pages_of(OBJECT, &[1, 2]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 2, 1);
        remove_page(&mut doc, 2);
        let written = save(&doc, &bytes, path);
        assert_eq!(rows_of(&written.bytes, page), [("image".to_owned(), ICON.to_vec())], "{path:?}");
        assert_eq!(without_objects(&written).len(), 1, "{path:?}: {:?}", written.warnings);
    }
}

#[test]
fn a_shape_that_may_be_of_two_pages_taken_out_is_given_the_object_of_neither_in_every_save() {
    let bytes = pages_of(OBJECT, &[1, 2]);
    let (mut doc, _) = read_ok(&bytes);
    let page = add_alike(&mut doc, 2, 1);
    remove_page(&mut doc, 1);
    remove_page(&mut doc, 2);
    for n in 0..24 {
        let written = save(&doc, &bytes, Path::Model);
        assert_eq!(rows_of(&written.bytes, page), [("image".to_owned(), ICON.to_vec())], "save {n} of one drawing");
        assert_eq!(without_objects(&written).len(), 1, "save {n}: {:?}", written.warnings);
    }
}

#[test]
fn a_shape_of_a_page_taken_out_keeps_the_one_object_that_shows_its_picture() {
    let bytes = pages_of(OBJECT, &[1, 1]);
    let (mut doc, _) = read_ok(&bytes);
    let page = add_alike(&mut doc, 2, 2);
    remove_page(&mut doc, 1);
    remove_page(&mut doc, 2);
    let written = save(&doc, &bytes, Path::Model);
    assert_eq!(rows_of(&written.bytes, page), [("oleObject".to_owned(), b"object 1".to_vec())]);
    assert_eq!(without_objects(&written), Vec::<&str>::new());
}

#[test]
fn a_picture_of_a_page_taken_out_is_a_picture_and_not_the_object_that_shows_the_same() {
    let icon = format!("{DIR}/media/icon.emf");
    let object = format!("{DIR}/embeddings/oleObject1.bin");
    let bytes = VsdxBuilder::new()
        .page(PageSpec::new(1, "Picture").shapes(PICTURE).rel("rId1", &format!("{OD}image"), "../media/icon.emf"))
        .page(PageSpec::new(2, "Object").shapes(OBJECT).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin"))
        .page(PageSpec::new(3, "Box").shapes(&shape(1, &cell("PinX", "1"))))
        .with(Pkg::new().part(&icon, "image/x-emf", ICON).part(&object, CT_OLE, *b"object 1").rel(
            &object,
            "rId1",
            &format!("{OD}image"),
            "../media/icon.emf",
        ))
        .build();
    let (mut doc, _) = read_ok(&bytes);
    let page = add_alike(&mut doc, 1, 1);
    remove_page(&mut doc, 1);
    remove_page(&mut doc, 2);
    let written = save(&doc, &bytes, Path::Model);
    assert_eq!(rows_of(&written.bytes, page), [("image".to_owned(), ICON.to_vec())]);
    assert_eq!(without_objects(&written), Vec::<&str>::new());
}

#[test]
fn an_object_kept_as_markup_that_may_be_of_two_pages_with_two_objects_is_given_neither_and_the_save_says_so() {
    let bytes = pages_of(KEPT, &[1, 2]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 2, 2);
        let written = save(&doc, &bytes, path);
        assert_eq!(rows_of(&written.bytes, page), [], "{path:?}: a row to an object would be a guess");
        assert_eq!(
            without_objects(&written),
            [
                "2 shapes of the page \"Alike\" were saved without their embedded objects: more than one object fits each of them, and the drawing does not say which is the right one"
            ],
            "{path:?}"
        );
        assert_eq!(rows_of(&written.bytes, 2), [("oleObject".to_owned(), b"object 2".to_vec())], "{path:?}: page 2");
    }
    let bytes = pages_of(KEPT, &[1, 1]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 2, 2);
        let written = save(&doc, &bytes, path);
        assert_eq!(rows_of(&written.bytes, page), [("oleObject".to_owned(), b"object 1".to_vec())], "{path:?}: one object is the answer");
        assert_eq!(without_objects(&written), Vec::<&str>::new(), "{path:?}");
    }
}

#[test]
fn shapes_that_may_be_of_many_pages_look_at_the_rows_of_each_page_once() {
    // Each shape is asked about on its own: they share no allocation, with the pages or with each other.
    let (pages, shapes) = (120u32, 400u32);
    let bytes = pages_of(OBJECT, &vec![1; pages as usize]);
    let bound = 12 * u64::from(pages + shapes);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 1, shapes);
        work::reset();
        let written = save(&doc, &bytes, path);
        let looked = match path {
            Path::Splice => work::rels_visited(),
            Path::Model => work::model_rows_walked(),
        };
        eprintln!(
            "[{path:?}] {shapes} shapes that may be of {pages} pages: {looked} rows looked at (bound {bound}, a walk for each shape {})",
            pages * shapes
        );
        assert!(looked <= bound, "{path:?}: {looked} rows looked at, against {bound}");
        assert_eq!(rows_of(&written.bytes, page), [("oleObject".to_owned(), b"object 1".to_vec())], "{path:?}");
    }
}

/// The shapes of page `page` say that their ids belong to the part `part`.
fn say(doc: &mut Document, page: u32, part: Option<&str>) {
    let at = doc.pages.iter().position(|p| p.id == page).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
    for n in 0..page.shapes.len() {
        let mut shape = Shape::clone(page.shapes.get(n).unwrap());
        shape.set_rel_source(part);
        page.shapes.set(n, Arc::new(shape)).unwrap();
    }
}

fn part_of(doc: &Document, page: u32) -> String {
    doc.page(page).unwrap().part_name.as_deref().unwrap().to_owned()
}

#[test]
fn a_shape_that_says_which_part_its_ids_belong_to_has_the_object_of_that_part() {
    for (shape_text, kept) in [(OBJECT, false), (KEPT, true)] {
        let bytes = pages_of(shape_text, &[1, 2, 3]);
        for path in PATHS {
            for (source, taken_out) in [(1, false), (2, false), (3, false), (2, true)] {
                let (mut doc, _) = read_ok(&bytes);
                let page = add_alike(&mut doc, 1, 2);
                let part = part_of(&doc, source);
                say(&mut doc, page, Some(&part));
                if taken_out {
                    (1..=3).for_each(|id| remove_page(&mut doc, id));
                }
                let written = save(&doc, &bytes, path);
                let what = format!("{path:?}: kept {kept}, page {source}, taken out {taken_out}");
                assert_eq!(rows_of(&written.bytes, page), [("oleObject".to_owned(), format!("object {source}").into_bytes())], "{what}");
                assert_eq!(without_objects(&written), Vec::<&str>::new(), "{what}");
            }
        }
    }
}

#[test]
fn a_part_that_is_not_there_is_no_answer_and_the_shape_is_one_that_says_none() {
    let bytes = pages_of(OBJECT, &[1, 2]);
    for path in PATHS {
        for part in [format!("{DIR}/pages/page77.xml"), format!("{DIR}/elsewhere.bin"), "/a".to_owned()] {
            let (mut doc, _) = read_ok(&bytes);
            let page = add_alike(&mut doc, 2, 1);
            say(&mut doc, page, Some(&part));
            let written = save(&doc, &bytes, path);
            assert_eq!(rows_of(&written.bytes, page), [("image".to_owned(), ICON.to_vec())], "{path:?}: {part}");
            assert_eq!(without_objects(&written).len(), 1, "{path:?}: {part}: {:?}", written.warnings);
        }
    }
}

#[test]
fn a_part_that_has_no_row_of_the_id_gives_the_shape_its_picture_alone() {
    // The page of the box is there, and nothing in it is an object: the shape is not given the object of a page it does not name.
    let bytes = pages_of(OBJECT, &[1, 1]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 2, 1);
        let part = part_of(&doc, 3);
        say(&mut doc, page, Some(&part));
        let written = save(&doc, &bytes, path);
        assert_eq!(rows_of(&written.bytes, page), [("image".to_owned(), ICON.to_vec())], "{path:?}");
    }
}

#[test]
fn a_shape_on_a_page_that_has_a_part_has_the_object_of_that_part_whatever_it_says() {
    let bytes = pages_of(OBJECT, &[1, 2]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let part = part_of(&doc, 1);
        say(&mut doc, 2, Some(&part));
        let written = save(&doc, &bytes, path);
        assert_eq!(rows_of(&written.bytes, 2), [("oleObject".to_owned(), b"object 2".to_vec())], "{path:?}");
    }
}

#[test]
fn what_a_shape_says_of_its_ids_is_written_in_no_part_of_the_file() {
    let bytes = pages_of(OBJECT, &[1, 2]);
    for path in PATHS {
        let (mut doc, _) = read_ok(&bytes);
        let page = add_alike(&mut doc, 2, 1);
        let part = part_of(&doc, 2);
        say(&mut doc, page, Some(&part));
        let written = save(&doc, &bytes, path);
        let package = package(&written.bytes);
        for name in package.parts() {
            let text = String::from_utf8_lossy(package.part(name).unwrap());
            assert!(!text.contains("rel-source") && !text.contains(diacraft_doc::REL_SOURCE), "{path:?}: {name}");
        }
    }
}
