//! **A part a save makes new for a master gets a row for every picture its shapes name** (a `ForeignData`'s `Rel` is an `r:id` of the
//! relationships of the part the shape is in). A drawing that came from no VSDX file (a new drawing, an `.odg`, a `.diacraft` drawing) is written from the skeleton of a new package, and a master added
//! to a drawing that was read is written by the same step; both wrote the master's shapes with no picture part and no `Rel`, so a picture on a master was lost on the save, and the instances that show
//! it showed nothing.
//!
//! The written package is read part by part through its relationships, as a reader does, and not only through our own reader. Every input is built in code.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Master, Media, RawAttrs, Shape, ShapeType};
use diacraft_opc::name::fold;
use diacraft_opc::{Package, TargetMode};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use diacraft_testkit::picture::{SVG_RED, webp_2x2};
use diacraft_vsdx::{Kind, OriginalBytes, Variant, WriteOptions, Written, write_with};

use crate::read_ok;
use crate::write::model::model_writer::{NOW, new_picture_shape, picture};

const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 1, 2, 3, 4];
const PNG_B: [u8; 8] = [0x89, b'P', b'N', b'G', 9, 8, 7, 6];
const STAND_SVG: [u8; 6] = [0x89, b'P', b'N', b'G', 5, 5];
const STAND_WEBP: [u8; 6] = [0x89, b'P', b'N', b'G', 6, 6];

/// What a part names: its `Rel`, by the part, and where the row of the id leads (`None`: the id names no row, or the row leads outside or to a part the package lacks), with the bytes there.
struct Named {
    part: String,
    id: String,
    ty: String,
    target: Option<String>,
    bytes: Option<Vec<u8>>,
}

fn options() -> WriteOptions {
    WriteOptions { now: Some(NOW), ..WriteOptions::default() }
}

/// The save of a drawing with no file to splice into.
fn write_new(doc: &Document) -> Written {
    write_with(doc, None, &options()).unwrap_or_else(|e| panic!("{e}"))
}

/// The save into `original`, the file the drawing was read from.
fn save_into(doc: &Document, original: &[u8]) -> Written {
    let original = OriginalBytes { bytes: original, baseline: None };
    write_with(doc, Some(&original), &options()).unwrap_or_else(|e| panic!("{e}"))
}

fn media(part: &str, content_type: &str, bytes: &[u8]) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(part), content_type: Arc::from(content_type), bytes: Arc::from(bytes) })
}

/// A group of `members` with the `ID` `id`.
fn group(id: u32, members: Vec<Shape>) -> Shape {
    let mut group = Shape::new(id);
    group.kind = ShapeType::Group;
    for member in members {
        group.children.push(Arc::new(member));
    }
    group
}

fn master(id: u32, name: &str, shapes: Vec<Shape>) -> Master {
    let mut master = Master { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), ..Master::default() };
    for shape in shapes {
        master.shapes.push(Arc::new(shape));
    }
    master
}

/// A drawing made new, with `masters` and on its first page an instance of each (`ID` 100 and on), which holds no picture of its own and shows its master's.
fn drawing(masters: Vec<Master>) -> Document {
    let mut doc = Document::new_blank();
    let ids: Vec<u32> = masters.iter().map(|m| m.id).collect();
    for made in masters {
        doc.add_master(made).unwrap();
    }
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for (at, id) in ids.into_iter().enumerate() {
        let mut instance = Shape::new(100 + u32::try_from(at).unwrap());
        instance.kind = ShapeType::Foreign;
        instance.master = Some(id);
        page.shapes.push(Arc::new(instance));
    }
    doc
}

/// The `Rel`s of every master part, found from the root of the package as a reader finds them: the document, its masters index, the index's rows.
fn master_rels(bytes: &[u8]) -> Vec<Named> {
    let pkg = Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let target = |source: &str, ty: &str| {
        pkg.rels(source).unwrap().items.iter().find(|r| r.ty.ends_with(ty) && r.mode != TargetMode::External).and_then(|r| r.target.clone())
    };
    let document = target("/", "/document").expect("a document part");
    let index = target(&document, "/masters").expect("a masters index");
    let mut out = Vec::new();
    for row in pkg.rels(&index).unwrap().items.iter().filter(|r| r.ty.ends_with("/master")) {
        let part = row.target.clone().expect("a master part");
        let text = String::from_utf8(pkg.part(&part).unwrap_or_else(|| panic!("no part {part}")).to_vec()).unwrap();
        let rels = pkg.rels(&part).unwrap();
        for piece in text.split("<Rel ").skip(1) {
            let id = piece.split("r:id=\"").nth(1).and_then(|p| p.split('"').next()).expect("a Rel with an id").to_owned();
            let found = rels.get(&id);
            let to = found.and_then(|r| r.target.clone()).filter(|t| pkg.part(t).is_some());
            out.push(Named {
                part: part.clone(),
                id,
                ty: found.map(|r| r.ty.clone()).unwrap_or_default(),
                bytes: to.as_ref().and_then(|t| pkg.part(t)).map(<[u8]>::to_vec),
                target: to,
            });
        }
    }
    out
}

/// The parts of the package that hold exactly `content`.
fn holding(bytes: &[u8], content: &[u8]) -> Vec<String> {
    let pkg = Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    pkg.parts().filter(|n| pkg.part(n) == Some(content)).map(str::to_owned).collect()
}

fn parts(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let pkg = Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    pkg.parts().map(|p| (p.to_owned(), pkg.part(p).unwrap().to_vec())).collect()
}

/// The picture shape of the shapes of `list`, however deep it stands, as `(content type, bytes)`.
fn picture_in(list: &diacraft_doc::ShapeList) -> Option<(String, Vec<u8>)> {
    list.iter().find_map(|s| {
        let own = s.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|m| (m.content_type.to_string(), m.bytes.to_vec()));
        own.or_else(|| picture_in(&s.children))
    })
}

/// The picture master `id` of the file read back shows.
fn master_picture(bytes: &[u8], id: u32) -> (String, Vec<u8>) {
    let (back, report) = read_ok(bytes);
    assert_eq!(report.warning_count("picture_unresolved"), 0, "{:?}", report.warnings);
    let master = back.masters.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"));
    picture_in(&master.shapes).unwrap_or_else(|| panic!("master {id} shows no picture: {:?}", report.warnings))
}

/// The instance of master `master` on page 1 of the file read back is there, names it and holds no picture of its own.
fn assert_instance(bytes: &[u8], master: u32) {
    let (back, _) = read_ok(bytes);
    let page = back.pages.get(0).unwrap();
    let instance = page.shapes.iter().find(|s| s.master == Some(master)).unwrap_or_else(|| panic!("no instance of {master}"));
    assert!(instance.foreign.as_ref().and_then(|f| f.picture.as_ref()).is_none(), "an instance holds no picture of its own");
}

/// Two saves of one drawing hold the same parts byte for byte; the first part that differs is told with the bytes round the place.
fn assert_same_parts(first: &[u8], second: &[u8], case: &str) {
    let (a, b) = (parts(first), parts(second));
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>(), "{case}: the parts");
    for (name, one) in &a {
        let two = &b[name];
        if one != two {
            let at = one.iter().zip(two).position(|(x, y)| x != y).unwrap_or_else(|| one.len().min(two.len()));
            let near = |v: &[u8]| String::from_utf8_lossy(&v[at.saturating_sub(60)..v.len().min(at + 60)]).into_owned();
            panic!("{case}: {name} differs first at byte {at}: {:?} against {:?}", near(one), near(two));
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ the cases

#[test]
fn a_new_drawing_writes_a_masters_picture_as_a_part_its_rel_reaches() {
    let shown = picture("art.png", &PNG);
    let doc = drawing(vec![master(4, "Art", vec![new_picture_shape(5, &shown)])]);
    let written = write_new(&doc);
    // The package: the master's part names one row, an image's, that leads to a part holding the bytes, which is typed as a PNG.
    let named = master_rels(&written.bytes);
    assert_eq!(named.len(), 1, "one Rel in the one master part");
    assert!(named[0].ty.ends_with("/image"), "the row of {} is of the type {:?}", named[0].id, named[0].ty);
    assert_eq!(named[0].bytes.as_deref(), Some(&PNG[..]), "{} {} leads to {:?}", named[0].part, named[0].id, named[0].target);
    let target = named[0].target.clone().unwrap();
    assert_eq!(holding(&written.bytes, &PNG), std::slice::from_ref(&target), "one part holds the picture");
    let pkg = Package::read(&written.bytes, &diacraft_opc::Limits::default()).unwrap();
    assert_eq!(pkg.content_type(&target), Some("image/png"), "{target}");
    let part = String::from_utf8(pkg.part(&named[0].part).unwrap().to_vec()).unwrap();
    assert!(part.contains("ForeignType=\"Bitmap\"") && part.contains("CompressionType=\"PNG\""), "{part}");
    assert!(fold(&target).contains("/media/image"), "a picture part is a part of the media folder: {target}");
    // The file reads back as the drawing: the master's picture, and the instance that shows it.
    assert_eq!(master_picture(&written.bytes, 4), ("image/png".to_owned(), PNG.to_vec()));
    assert_instance(&written.bytes, 4);
    assert!(written.read_back.warnings.is_empty(), "{:?}", written.read_back.warnings);
}

#[test]
fn a_stencil_written_new_keeps_its_masters_pictures() {
    let doc = drawing(vec![master(4, "Art", vec![new_picture_shape(5, &picture("art.png", &PNG))])]);
    let stencil = WriteOptions { variant: Some(Variant { kind: Kind::Stencil, macro_enabled: false }), ..options() };
    let written = write_with(&doc, None, &stencil).unwrap();
    let named = master_rels(&written.bytes);
    assert_eq!(named.iter().map(|n| n.bytes.as_deref()).collect::<Vec<_>>(), [Some(&PNG[..])]);
    assert_eq!(master_picture(&written.bytes, 4).1, PNG);
}

#[test]
fn a_masters_svg_and_webp_pictures_are_written_as_their_png_and_read_back_as_they_were() {
    let svg = media("a.svg", "image/svg+xml", SVG_RED);
    let webp = media("b.webp", "image/webp", &webp_2x2());
    let mut doc = drawing(vec![master(4, "Drawn", vec![new_picture_shape(5, &svg)]), master(6, "Photo", vec![new_picture_shape(7, &webp)])]);
    doc.stand_ins.insert(Arc::clone(&svg), picture("", &STAND_SVG), false);
    doc.stand_ins.insert(Arc::clone(&webp), picture("", &STAND_WEBP), false);
    let written = write_new(&doc);
    assert_eq!(written.carried.parts, 2, "each original is a part of DiaCraft's");
    let named: Vec<Vec<u8>> = master_rels(&written.bytes).into_iter().map(|n| n.bytes.expect("a row that leads to a part")).collect();
    assert_eq!(named, [STAND_SVG.to_vec(), STAND_WEBP.to_vec()], "the master parts name the PNGs that stand for the originals");
    assert_eq!(master_picture(&written.bytes, 4), ("image/svg+xml".to_owned(), SVG_RED.to_vec()));
    assert_eq!(master_picture(&written.bytes, 6), ("image/webp".to_owned(), webp_2x2()));
    let (back, _) = read_ok(&written.bytes);
    for (id, stand) in [(4, STAND_SVG), (6, STAND_WEBP)] {
        let master = back.masters.iter().find(|m| m.id == id).unwrap();
        let shown = master.shapes.get(0).and_then(|s| s.foreign.as_ref()).and_then(|f| f.picture.clone()).unwrap();
        assert_eq!(back.stand_ins.png(&shown).map(|m| m.bytes.to_vec()), Some(stand.to_vec()), "master {id}");
    }
}

#[test]
fn a_picture_in_a_group_of_a_master_and_one_that_two_masters_and_a_page_share_are_each_one_part() {
    let shared = picture("shared.png", &PNG);
    let other = picture("other.png", &PNG_B);
    let mut doc = drawing(vec![
        master(4, "Boxed", vec![group(5, vec![Shape::new(6), new_picture_shape(7, &shared)])]),
        master(8, "Twice", vec![new_picture_shape(9, &shared), new_picture_shape(10, &other)]),
    ]);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.shapes.push(Arc::new(new_picture_shape(200, &shared)));
    let written = write_new(&doc);
    assert_eq!(holding(&written.bytes, &PNG).len(), 1, "the picture that three shapes show is one part: {:?}", holding(&written.bytes, &PNG));
    assert_eq!(holding(&written.bytes, &PNG_B).len(), 1);
    let named = master_rels(&written.bytes);
    assert_eq!(named.len(), 3, "a Rel for each picture shape of a master");
    assert!(named.iter().all(|n| n.bytes.is_some()), "every Rel leads to a part");
    // Two shapes of one master with two pictures name two rows.
    let second = &named[2].part;
    let ids: Vec<&str> = named.iter().filter(|n| &n.part == second).map(|n| n.id.as_str()).collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
    assert_ne!(ids[0], ids[1]);
    assert_eq!(master_picture(&written.bytes, 4).1, PNG);
    assert_eq!(master_picture(&written.bytes, 8).1, PNG);
    let (back, report) = read_ok(&written.bytes);
    assert_eq!(report.warning_count("picture_unresolved"), 0, "{:?}", report.warnings);
    let on_page = back.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 200).unwrap();
    assert_eq!(on_page.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|m| m.bytes.to_vec()), Some(PNG.to_vec()));
}

#[test]
fn a_second_save_of_a_drawing_with_pictures_on_its_masters_writes_the_same_bytes() {
    let svg = media("a.svg", "image/svg+xml", SVG_RED);
    let mut doc =
        drawing(vec![master(4, "Art", vec![new_picture_shape(5, &picture("art.png", &PNG))]), master(6, "Drawn", vec![new_picture_shape(7, &svg)])]);
    doc.stand_ins.insert(Arc::clone(&svg), picture("", &STAND_SVG), false);
    let first = write_new(&doc);
    // The same drawing written again, from no file.
    assert_same_parts(&first.bytes, &write_new(&doc).bytes, "written again from the model");
    // The file read back and saved into itself, with no edit.
    let (back, _) = read_ok(&first.bytes);
    let second = save_into(&back, &first.bytes);
    assert_same_parts(&first.bytes, &second.bytes, "saved into the file with no edit");
    assert_eq!(master_picture(&second.bytes, 4).1, PNG);
    assert_eq!(master_picture(&second.bytes, 6).1, SVG_RED);
}

#[test]
fn a_master_added_to_a_drawing_read_from_a_file_gets_its_picture_on_the_save_into_it() {
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shape(1, ""))).build();
    let (mut doc, _) = read_ok(&original);
    doc.add_master(master(4, "Art", vec![new_picture_shape(5, &picture("art.png", &PNG))])).unwrap();
    let mut instance = Shape::new(2);
    instance.kind = ShapeType::Foreign;
    instance.master = Some(4);
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(instance));
    let written = save_into(&doc, &original);
    let named = master_rels(&written.bytes);
    assert_eq!(named.iter().map(|n| n.bytes.as_deref()).collect::<Vec<_>>(), [Some(&PNG[..])], "the new master's part names its picture");
    assert_eq!(master_picture(&written.bytes, 4).1, PNG);
    assert_instance(&written.bytes, 4);
    // The next save has nothing to write for it.
    let (back, _) = read_ok(&written.bytes);
    assert_same_parts(&written.bytes, &save_into(&back, &written.bytes).bytes, "the save after");
}

#[test]
fn a_master_with_no_picture_has_no_relationships_of_its_own() {
    let mut plain = Shape::new(5);
    plain.kind = ShapeType::Shape;
    // A `ForeignData` that names nothing (an object with no data) is left as it is: no row, no part.
    let mut empty = Shape::new(6);
    empty.kind = ShapeType::Foreign;
    empty.foreign = Some(Arc::new(ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Object")]), ..ForeignData::default() }));
    let written = write_new(&drawing(vec![master(4, "Plain", vec![plain, empty])]));
    assert!(parts(&written.bytes).keys().all(|n| !n.contains("masters/_rels/master1")), "{:?}", parts(&written.bytes).keys().collect::<Vec<_>>());
    assert!(holding(&written.bytes, &PNG).is_empty());
}

/// A picture put on a master part the file already holds (no command makes this change) is refused in words, and not written without its `Rel`.
#[test]
fn a_picture_put_on_a_master_the_file_holds_is_refused_and_not_lost() {
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P")).master(MasterSpec::new(4, "Art").shapes(&shape(5, ""))).build();
    for added in [true, false] {
        let (mut doc, _) = read_ok(&original);
        let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
        if added {
            master.shapes.push(Arc::new(new_picture_shape(6, &picture("art.png", &PNG))));
        } else {
            master.shapes.set(0, Arc::new(new_picture_shape(5, &picture("art.png", &PNG)))).unwrap();
        }
        let refused = write_with(&doc, Some(&OriginalBytes { bytes: &original, baseline: None }), &options()).expect_err("refused");
        assert!(refused.to_string().contains("a picture new to"), "added {added}: {refused}");
    }
}
