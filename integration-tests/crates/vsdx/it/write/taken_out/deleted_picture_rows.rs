//! Which image rows and pictures a save into a file takes out with a deleted shape, and which stay.

use std::sync::Arc;

use diacraft_doc::{Document, Media, Text, TextPart};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, NS_2012, NS_R, OD, PageSpec, Pkg, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use crate::read_ok;

const ONE: &[u8] = b"\x89PNG the first picture";
const TWO: &[u8] = b"\x89PNG the second picture";

/// A shape that shows the picture the relationship `rel` leads to.
fn picture(id: u32, rel: &str) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Foreign"><Cell N="PinX" V="6"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="{rel}"/></ForeignData></Shape>"#
    )
}

fn square_and_picture() -> String {
    format!("{}{}", shape(6, &cell("PinX", "1")), picture(7, "rId1"))
}

/// The relationship `rel` of a page to the picture numbered `n`.
fn leading_to(page: PageSpec, rel: &str, n: u32) -> PageSpec {
    page.rel(rel, &format!("{OD}image"), &format!("../media/image{n}.png"))
}

fn pictures() -> Pkg {
    Pkg::new().part("/visio/media/image1.png", "image/png", ONE)
}

fn save(edited: &Document, original: &[u8], baseline: &Document) -> Written {
    write_with(edited, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default()).unwrap()
}

/// The names of the pictures of a package.
fn media(bytes: &[u8]) -> Vec<String> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    package.parts().filter(|part| part.contains("/media/")).map(str::to_owned).collect()
}

/// The `Id`s of the image relationships of `part`.
fn image_rows(bytes: &[u8], part: &str) -> Vec<String> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    package.rels(part).unwrap().of_type(&format!("{OD}image")).map(|r| r.id.clone()).collect()
}

/// The bytes of the picture the shape `at` of the first page of `doc` shows.
fn shows(doc: &Document, at: usize) -> Vec<u8> {
    let shape = doc.pages.get(0).and_then(|p| p.shapes.get(at)).unwrap();
    shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|m| m.bytes.to_vec()).unwrap_or_default()
}

fn take_out(doc: &mut Document, page: usize, at: usize) {
    Arc::make_mut(doc.pages.get_mut(page).unwrap()).shapes.remove(at).unwrap();
}

#[test]
fn a_row_to_a_picture_that_no_shape_named_stays_with_its_picture() {
    let page = leading_to(leading_to(PageSpec::new(1, "P").shapes(&square_and_picture()), "rId1", 1), "rId2", 2);
    let original = VsdxBuilder::new().page(page).with(pictures().part("/visio/media/image2.png", "image/png", TWO)).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    take_out(&mut edited, 0, 1);
    let written = save(&edited, &original, &doc);
    assert_eq!(media(&written.bytes), ["/visio/media/image2.png"]);
    assert_eq!(image_rows(&written.bytes, "/visio/pages/page1.xml"), ["rId2"]);
}

#[test]
fn a_picture_that_another_shape_of_the_page_shows_stays() {
    let shapes = format!("{}{}", picture(6, "rId1"), picture(7, "rId1"));
    let original = VsdxBuilder::new().page(leading_to(PageSpec::new(1, "P").shapes(&shapes), "rId1", 1)).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    take_out(&mut edited, 0, 1);
    let written = save(&edited, &original, &doc);
    assert_eq!(shows(&read_ok(&written.bytes).0, 0), ONE);
}

#[test]
fn a_picture_that_a_shape_of_another_page_shows_stays() {
    let page = |id: u32, name: &str| leading_to(PageSpec::new(id, name).shapes(&picture(7, "rId1")), "rId1", 1);
    let original = VsdxBuilder::new().page(page(1, "A")).page(page(2, "B")).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    take_out(&mut edited, 0, 0);
    let written = save(&edited, &original, &doc);
    assert_eq!(media(&written.bytes), ["/visio/media/image1.png"]);
    assert!(image_rows(&written.bytes, "/visio/pages/page1.xml").is_empty(), "the page shows no picture now");
    assert_eq!(image_rows(&written.bytes, "/visio/pages/page2.xml"), ["rId1"]);
}

#[test]
fn a_row_that_an_element_the_writer_keeps_names_stays_with_its_picture() {
    let part = format!(
        r#"<PageContents xmlns="{NS_2012}" xmlns:r="{NS_R}"><Shapes>{}</Shapes><x:keep xmlns:x="urn:x" r:id="rId1"/></PageContents>"#,
        picture(7, "rId1")
    );
    let original = VsdxBuilder::new().page(leading_to(PageSpec::new(1, "P").part(&part), "rId1", 1)).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    take_out(&mut edited, 0, 0);
    let written = save(&edited, &original, &doc);
    assert_eq!(media(&written.bytes), ["/visio/media/image1.png"]);
    assert_eq!(image_rows(&written.bytes, "/visio/pages/page1.xml"), ["rId1"]);
}

#[test]
fn an_undo_after_the_save_that_deleted_a_picture_puts_the_picture_back_in_the_file() {
    let original = VsdxBuilder::new().page(leading_to(PageSpec::new(1, "P").shapes(&square_and_picture()), "rId1", 1)).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut deleted = doc.clone();
    take_out(&mut deleted, 0, 1);
    let first = save(&deleted, &original, &doc);
    let second = save(&doc, &first.bytes, &first.document);
    assert_eq!(shows(&read_ok(&second.bytes).0, 1), ONE, "{:?}", second.warnings);
}

#[test]
fn a_picture_brought_back_by_an_undo_shows_itself_when_another_picture_has_its_row_s_id() {
    let original = VsdxBuilder::new().page(leading_to(PageSpec::new(1, "P").shapes(&square_and_picture()), "rId1", 1)).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut deleted = doc.clone();
    take_out(&mut deleted, 0, 1);
    let first = save(&deleted, &original, &doc);
    let mut other = (**doc.pages.get(0).and_then(|p| p.shapes.get(1)).unwrap()).clone();
    other.id = 9;
    let foreign = Arc::make_mut(other.foreign.as_mut().unwrap());
    foreign.rel_id = None;
    foreign.picture = Some(Arc::new(Media { part: Arc::from(""), content_type: Arc::from("image/png"), bytes: Arc::from(TWO) }));
    let mut inserted = first.document.clone();
    Arc::make_mut(inserted.pages.get_mut(0).unwrap()).shapes.push(Arc::new(other));
    let second = save(&inserted, &first.bytes, &first.document);
    let (with_other, _) = read_ok(&second.bytes);
    let id = with_other.pages.get(0).and_then(|p| p.shapes.get(1)).and_then(|s| s.foreign.as_ref()?.rel_id.clone());
    assert_eq!(id.as_deref(), Some("rId1"), "the new picture took the row's id");
    let third = save(&doc, &second.bytes, &second.document);
    assert_eq!(shows(&read_ok(&third.bytes).0, 1), ONE, "{:?}", third.warnings);
}

#[test]
fn a_new_drawing_written_from_an_edited_one_leaves_out_the_picture_of_a_deleted_shape() {
    let original = VsdxBuilder::new().page(leading_to(PageSpec::new(1, "P").shapes(&square_and_picture()), "rId1", 1)).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    take_out(&mut edited, 0, 1);
    let written = write_with(&edited, None, &WriteOptions::default()).unwrap();
    assert!(media(&written.bytes).is_empty(), "{:?}", media(&written.bytes));
}

#[test]
fn the_picture_of_a_shape_deleted_from_a_master_goes_from_the_file() {
    let master = MasterSpec::new(1, "M").shapes(&square_and_picture()).rel("rId1", &format!("{OD}image"), "../media/image1.png");
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P")).master(master).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    Arc::make_mut(edited.masters.get_mut(0).unwrap()).shapes.remove(1).unwrap();
    let written = save(&edited, &original, &doc);
    assert!(media(&written.bytes).is_empty(), "{:?} {:?}", media(&written.bytes), written.warnings);
}

#[test]
fn a_deleted_picture_goes_when_a_text_of_the_file_holds_an_equals_sign_and_a_quote_before_it() {
    let shapes = concat!(
        "<Shape ID='6' Type='Shape'><Text>a=\"b</Text></Shape>",
        "<Shape ID='7' Type='Foreign'><Cell N='PinX' V='6'/><ForeignData ForeignType='Bitmap' CompressionType='PNG'>",
        "<Rel r:id=\"rId1\"/></ForeignData></Shape>"
    );
    let original = VsdxBuilder::new().page(leading_to(PageSpec::new(1, "P").shapes(shapes), "rId1", 1)).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    take_out(&mut edited, 0, 1);
    let written = save(&edited, &original, &doc);
    assert!(media(&written.bytes).is_empty(), "the deleted picture is still in the file");
    assert!(image_rows(&written.bytes, "/visio/pages/page1.xml").is_empty(), "the page shows no picture now");
}

#[test]
fn a_text_that_holds_an_equals_sign_and_a_quote_takes_no_picture_row_with_it() {
    let shapes = concat!(
        "<Shape ID='6' Type='Shape'><Text>plain</Text></Shape>",
        "<Shape ID='7' Type='Foreign'><Cell N='PinX' V='6'/><ForeignData ForeignType='Bitmap' CompressionType='PNG'>",
        "<Rel r:id=\"rId1\"/></ForeignData></Shape>"
    );
    let original = VsdxBuilder::new().page(leading_to(PageSpec::new(1, "P").shapes(shapes), "rId1", 1)).with(pictures()).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    let shape = Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap();
    Arc::make_mut(shape).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("a=\"b"))], ..Default::default() }));
    let written = save(&edited, &original, &doc);
    assert_eq!(image_rows(&written.bytes, "/visio/pages/page1.xml"), ["rId1"]);
    assert_eq!(shows(&read_ok(&written.bytes).0, 1), ONE);
}

#[test]
fn a_new_drawing_written_from_an_edited_one_keeps_a_row_to_a_picture_that_no_shape_named() {
    let page = leading_to(leading_to(PageSpec::new(1, "P").shapes(&square_and_picture()), "rId1", 1), "rId2", 2);
    let original = VsdxBuilder::new().page(page).with(pictures().part("/visio/media/image2.png", "image/png", TWO)).build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    take_out(&mut edited, 0, 1);
    let written = write_with(&edited, None, &WriteOptions::default()).unwrap();
    assert_eq!(media(&written.bytes), ["/visio/media/image2.png"]);
    assert_eq!(image_rows(&written.bytes, "/visio/pages/page1.xml"), ["rId2"]);
}
