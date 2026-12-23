//! The package data of a file is read with no model of its drawing: each shape of a page and of a master page is let go of once it is read, and the answer is what a read of the whole file gives.
//!
//! How much a read holds is counted in shapes ([`diacraft_odg::ReadWork::most_shapes_held`]) and told beforehand in bytes, by the figures the ordinary read of the file left
//! ([`ReadCost::package_data_bytes`]).

use diacraft_odg::{Limits, PackageData, ReadCost, ReadReport, read, read_package_data};

use crate::ext::carry::written;
use crate::ext::docfile_cost::file_of;
use crate::support::carry_model::vsdx_model;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{PNG, open, real, set_num, shape_mut};

/// The shapes [`one_of_each`] gives the model.
const KINDS: u64 = 10;

/// One of each kind of element a page holds, with styles of its own: two shapes and the connector glued to them, a group of two, a picture every `k` shows and one that no other does, an embedded
/// object, a hyperlink round a shape and a comment.
fn one_of_each(k: usize) -> String {
    format!(
        concat!(
            r##"<draw:rect draw:name="r{k}" xml:id="r{k}" draw:id="r{k}" draw:style-name="gr{k}" draw:text-style-name="P{k}" draw:layer="extra" svg:x="1cm" svg:y="1cm" svg:width="{w}cm" svg:height="1cm"><text:p text:style-name="P{k}">a<text:span text:style-name="T{k}">b</text:span></text:p></draw:rect>"##,
            r##"<draw:ellipse xml:id="e{k}" draw:id="e{k}" svg:x="9cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"##,
            r##"<draw:connector svg:x1="3cm" svg:y1="1cm" svg:x2="9cm" svg:y2="2cm" draw:start-shape="r{k}" draw:start-glue-point="1" draw:end-shape="e{k}" draw:end-glue-point="3"/>"##,
            r##"<draw:g draw:name="g{k}"><draw:rect svg:x="1cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"/><draw:ellipse svg:x="3cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"/></draw:g>"##,
            r##"<draw:frame svg:x="5cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/shown.png"/></draw:frame>"##,
            r##"<draw:frame svg:x="7cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"><draw:image xlink:href="Pictures/own{k}.png"/></draw:frame>"##,
            r##"<draw:frame svg:x="9cm" svg:y="4cm" svg:width="1cm" svg:height="1cm"><draw:object xlink:href="./Object 1"/><draw:image xlink:href="./ObjectReplacements/Object 1"/></draw:frame>"##,
            r##"<draw:a xlink:href="http://e.org/{k}"><draw:rect svg:x="1cm" svg:y="7cm" svg:width="1cm" svg:height="1cm"/></draw:a>"##,
            r##"<office:annotation svg:x="1cm" svg:y="9cm"><dc:creator>A{k}</dc:creator><dc:date>2024-05-06T07:08:09</dc:date><text:p>note</text:p></office:annotation>"##,
        ),
        k = k,
        w = k + 1
    )
}

/// The automatic styles [`one_of_each`] names.
fn styles_of(k: usize) -> String {
    format!(
        concat!(
            r##"<style:style style:name="gr{k}" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#{colour:06x}"/></style:style>"##,
            r##"<style:style style:name="P{k}" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"##,
            r##"<style:style style:name="T{k}" style:family="text"><style:text-properties style:font-name="FaceA" fo:font-size="{size}pt"/></style:style>"##,
        ),
        k = k,
        colour = k + 1,
        size = k + 8
    )
}

/// A drawing of `n` of each kind of element, and what a package holds beside them: styles nothing names, a master page with shapes, a layer set, a marker, a face, an entry nothing reads and DiaCraft's
/// own document file with data for each group.
fn everything(n: usize) -> Drawing {
    let unused = concat!(
        r##"<style:style style:name="grUnused" style:family="graphic"><style:graphic-properties draw:fill="none"/></style:style>"##,
        r##"<style:style style:name="TUnused" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"##,
    );
    let mut d = Drawing::a4()
        .common(r##"<draw:marker draw:name="Tip" svg:viewBox="0 0 1 1" svg:d="M0 0"/>"##)
        .auto(&((0..n).map(styles_of).collect::<String>() + unused))
        .page(&(0..n).map(one_of_each).collect::<String>());
    d.fonts = r##"<style:font-face style:name="FaceA" svg:font-family="FaceA"/>"##.to_owned();
    d.masters = concat!(
        r##"<draw:layer-set><draw:layer draw:name="layout"/><draw:layer draw:name="extra"/></draw:layer-set>"##,
        r##"<style:master-page style:name="Default" style:page-layout-name="PM1"><draw:rect svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/>"##,
        r##"<draw:g><draw:rect svg:x="3cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/></draw:g></style:master-page>"##,
    )
    .to_owned();
    let entry = |k: usize| {
        format!(r##"<diacraft:group page="page1" name="g{k}"><diacraft:sheet><diacraft:Cell N="Cost" V="{k}"/></diacraft:sheet></diacraft:group>"##)
    };
    for (name, bytes) in [
        ("Pictures/shown.png", PNG.to_vec()),
        ("Object 1/content.xml", b"<office:document-content/>".to_vec()),
        ("ObjectReplacements/Object 1", PNG.to_vec()),
        ("Notes/note.txt", b"nothing reads this".to_vec()),
        ("DiaCraft/document.xml", file_of(&(0..n).map(entry).collect::<String>()).into_bytes()),
    ] {
        d.files.push((name.to_owned(), bytes));
    }
    d.files.extend((0..n).map(|k| (format!("Pictures/own{k}.png"), [&PNG[..], k.to_string().as_bytes()].concat())));
    d
}

/// `n` equal rectangles that name no style, in 20 places.
fn rectangles(n: usize) -> String {
    (0..n).map(|k| format!(r##"<draw:rect svg:x="{}cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"##, k % 20)).collect()
}

/// The package data of the file read alone, with the report of that read and the one of a read of the whole file: the two answers are one.
fn both(bytes: &[u8]) -> (PackageData, ReadReport, ReadReport) {
    let limits = Limits::default();
    let (doc, whole) = read(bytes, &limits).expect("the file reads");
    let (data, alone) = PackageData::read_reported(bytes, &limits).expect("its package data reads");
    assert!(data == PackageData::of(&doc), "the package data read alone is not the one of the whole read");
    assert!(read_package_data(bytes, &limits).expect("its package data reads") == data);
    (data, alone, whole)
}

fn cost_of(shapes: &str) -> ReadCost {
    *Drawing::a4().page(shapes).read().1.index.read_cost()
}

/// What the read of the package data holds beside the tree and the inflated parts, which every read holds.
fn beside(cost: &ReadCost) -> u64 {
    cost.package_data_bytes() - cost.transient_bytes()
}

#[test]
fn the_package_data_is_that_of_a_whole_read_and_holds_one_top_level_shape_at_a_time_whatever_the_drawing_holds() {
    let held: Vec<(u64, u64)> = [2usize, 7]
        .into_iter()
        .map(|n| {
            let d = everything(n);
            let (_, alone, whole) = both(&d.bytes());
            // The file holds what the package data depends on the shapes for: which pictures they show, which styles they name.
            let doc = d.read().0;
            let parts: Vec<&str> = doc.parts.iter().map(|part| &*part.name).collect();
            assert!(parts.contains(&"Notes/note.txt") && parts.contains(&"Object 1/content.xml"), "{parts:?}");
            assert!(!parts.contains(&"Pictures/shown.png") && !parts.contains(&"Pictures/own1.png"), "a picture is the shape's: {parts:?}");
            let odf = &doc.ext.get().expect("the slot").odf;
            assert!(odf.styles.iter().any(|style| &*style.name == "grUnused"), "a style nothing names is held");
            assert!(!odf.definitions.is_empty() && !odf.layers.is_empty());
            assert!(whole.work.most_shapes_held > KINDS * n as u64);
            assert_eq!(whole.work.most_shapes_held, whole.index.read_cost().figures.shapes, "a read that makes a model holds every shape");
            (alone.work.most_shapes_held, whole.work.most_shapes_held)
        })
        .collect();
    assert!(held[1].1 > 2 * held[0].1, "the second drawing holds many more shapes: {held:?}");
    assert_eq!([held[0].0, held[1].0], [3, 3], "a group and its two members are the most that one element of a page holds");
}

#[test]
fn a_vsdx_files_parts_come_with_the_package_data_and_no_shape_does() {
    let (data, alone, whole) = both(&written(&vsdx_model()));
    let mut doc = diacraft_doc::Document::new_blank();
    data.put(&mut doc, None);
    assert!(doc.parts.iter().any(|part| &*part.name == "/customXml/item1.xml"), "the parts DiaCraft's document file lists are there");
    assert!(whole.work.most_shapes_held > 8, "{}", whole.work.most_shapes_held);
    assert_eq!(alone.work.most_shapes_held, 3, "a group and its two members");
}

#[test]
fn a_file_the_open_refuses_is_refused_in_the_same_words() {
    let bytes = everything(3).bytes();
    let items = read(&bytes, &Limits::default()).unwrap().1.work.items;
    let tight = Limits { max_items: usize::try_from(items / 2).unwrap(), ..Limits::default() };
    let words = read(&bytes, &tight).unwrap_err().to_string();
    assert_eq!(read_package_data(&bytes, &tight).unwrap_err().to_string(), words);
}

#[test]
fn what_the_read_of_the_package_data_holds_does_not_grow_with_the_shapes_of_a_page() {
    let (small, big) = (cost_of(&rectangles(50)), cost_of(&rectangles(500)));
    for cost in [&small, &big] {
        assert!(cost.package_data_bytes() >= cost.transient_bytes(), "never less than what a read holds beside a model: {cost:?}");
        assert!(cost.package_data_bytes() < cost.transient_bytes() + cost.model_bytes(), "and less than with one: {cost:?}");
    }
    let (held, model) = (beside(&big) - beside(&small), big.model_bytes() - small.model_bytes());
    assert!(held * 20 < model, "450 rectangles more hold {held} bytes more, not under a twentieth of the {model} their model takes");
}

#[test]
fn a_group_is_held_whole_so_its_members_count() {
    let group = |n: usize| format!("<draw:g>{}</draw:g>", rectangles(n));
    let (small, big) = (cost_of(&group(50)), cost_of(&group(500)));
    let (held, model) = (beside(&big) - beside(&small), big.model_bytes() - small.model_bytes());
    assert!(held * 10 > model * 9, "450 members more hold {held} bytes more, where their model takes {model}");
    let (_, alone, whole) = both(&Drawing::a4().page(&group(50)).bytes());
    assert_eq!((alone.work.most_shapes_held, whole.work.most_shapes_held), (51, 51));
}

/// A save writes the drawing as it is, whose shapes may be grouped in another way than those of the file it read: what one of them costs is not known until the file is read again.
#[test]
fn a_drawing_that_changed_since_it_was_read_is_counted_whole() {
    let mut o = open(&Drawing::a4().page(&rectangles(40)));
    let read_as = *o.index.read_cost();
    assert!(read_as.package_data_bytes() < read_as.transient_bytes() + read_as.model_bytes());
    let id = o.doc.pages.get(0).and_then(|page| page.shapes.get(0)).map(|shape| shape.id).unwrap();
    set_num(shape_mut(&mut o.doc, 0, id), "PinX", 4.0);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let cost = saved.index.read_cost();
    assert!(saved.edited && cost.figures != cost.shape_figures, "{cost:?}");
    assert_eq!(cost.package_data_bytes(), cost.transient_bytes() + cost.model_bytes());
}
