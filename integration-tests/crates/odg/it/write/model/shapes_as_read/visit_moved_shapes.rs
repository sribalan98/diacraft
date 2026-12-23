//! A shape copied or moved between a page and a background page names automatic styles of the part of the package it was read from. A file made from the model holds each of them in the part the
//! shape stands in now (`docs/diacraft-format.md` 3.15), and the styles read from either part stay where they were.

use std::sync::Arc;

use diacraft_container::xml::{El, parse};
use diacraft_doc::{Document, RawAttrs, Shape};
use diacraft_odg::{Limits, SaveNote, WriteOptions, Written, read, write_with};

use crate::support::drawing::Drawing;
use crate::write::model::shapes_as_read::visit_parts_of_styles::{PARTS, alike_in_name, apart_in_name, bullets, style};
use crate::write::model::shapes_as_read::visit_styles::{part, source_of, through_codec};

/// The place of the page and of the background page made of its master page.
const PAGE: usize = 0;
const BACKGROUND: usize = 1;

/// A solid on the style `Solid`, which is kept as the file had it.
const SOLID: &str = r#"<dr3d:scene draw:style-name="Scene" svg:x="12cm" svg:y="10cm" svg:width="4cm" svg:height="4cm"><dr3d:extrude draw:style-name="Solid" svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/></dr3d:scene>"#;

/// The drawing with the last shape of the page `from` on the page `to`, and on its own page too when it `stays`.
fn carried(drawing: &Drawing, (from, to): (usize, usize), stays: bool) -> Document {
    let (mut doc, _) = read(&source_of(drawing), &Limits::default()).unwrap();
    let mut on = |page: usize, change: &mut dyn FnMut(&mut diacraft_doc::Page)| change(Arc::make_mut(doc.pages.get_mut(page).expect("the page")));
    let mut shape = None;
    on(from, &mut |page| {
        let last = page.shapes.len() - 1;
        shape = if stays { page.shapes.get(last).cloned() } else { page.shapes.remove(last) };
    });
    let mut shape = Shape::clone(&shape.expect("the shape"));
    on(to, &mut |page| {
        shape.id = 100;
        page.shapes.push(Arc::new(shape.clone()));
    });
    doc
}

/// `doc` saved as a package, in one step and by way of a `.diacraft` file.
fn saved(doc: &Document) -> [Written; 2] {
    [doc.clone(), through_codec(doc)].map(|doc| write_with(&doc, None, &WriteOptions::default()).unwrap())
}

/// The two parts of a file as trees, `styles.xml` first.
fn trees(file: &Written) -> [El; 2] {
    PARTS.map(|name| parse(part(&file.bytes, name).as_bytes()).unwrap())
}

/// Every element of `el`, itself first.
fn every(el: &El) -> Vec<&El> {
    std::iter::once(el).chain(el.elements().flat_map(every)).collect()
}

/// The styles that `holder`, a child of the root, defines, each with its name.
fn defined<'a>(tree: &'a El, holder: &str) -> Vec<(&'a str, &'a El)> {
    let holder = tree.elements().find(|el| el.name == holder);
    holder.into_iter().flat_map(El::elements).filter_map(|el| Some((el.attr("style:name")?, el))).collect()
}

/// The style names a part gives that neither its automatic styles nor the common styles have: `<part> <attribute> <name>`.
fn undefined(file: &Written) -> Vec<String> {
    let trees = trees(file);
    let common = defined(&trees[0], "office:styles");
    let mut out = Vec::new();
    for (name, tree) in PARTS.iter().zip(&trees) {
        let own = defined(tree, "office:automatic-styles");
        for (key, value) in every(tree).into_iter().flat_map(|el| &el.attrs).filter(|(key, _)| key.ends_with("style-name")) {
            if !own.iter().chain(&common).any(|(have, _)| have == value) {
                out.push(format!("{name} {key} {value}"));
            }
        }
    }
    out
}

/// What the style that the list round `words` names says, in the part `tree`.
fn list_round<'a>(tree: &'a El, words: &str) -> &'a El {
    let holds = |el: &El| every(el).into_iter().any(|inner| inner.text() == words);
    let list = every(tree).into_iter().find(|el| el.name == "text:list" && holds(el)).expect("the list");
    let name = list.attr("text:style-name").expect("the name of its style");
    let mut found = defined(tree, "office:automatic-styles").into_iter().filter(|(have, _)| *have == name);
    let (_, style) = found.next().unwrap_or_else(|| panic!("{name} is not in the part"));
    assert!(found.next().is_none(), "{name} is there twice");
    style
}

/// How often each part holds the bullets `*` and `+`, and the dates that show the day and the year.
fn told(file: &Written) -> [[usize; 4]; 2] {
    PARTS.map(|name| {
        let xml = part(&file.bytes, name);
        [r#"bullet-char="*""#, r#"bullet-char="+""#, "<number:day/>", "<number:year/>"].map(|says| xml.matches(says).count())
    })
}

/// The styles of the two parts have names of their own, as LibreOffice gives them.
#[test]
fn a_copied_shape_finds_its_list_and_its_date_in_the_part_it_is_copied_to() {
    for (what, ways, expected) in [
        ("from the page", (PAGE, BACKGROUND), [[1, 1, 1, 1], [0, 1, 0, 1]]),
        ("from the background", (BACKGROUND, PAGE), [[1, 0, 1, 0], [1, 1, 1, 1]]),
    ] {
        for file in saved(&carried(&apart_in_name(), ways, true)) {
            assert_eq!(undefined(&file), Vec::<String>::new(), "{what}");
            assert_eq!(told(&file), expected, "{what}: each style is in its own part and in that of the copy");
        }
    }
}

/// The two parts have styles of the same names that say other things: the copy takes a name of its own, and the shapes that were there keep theirs.
#[test]
fn a_copied_shape_does_not_take_the_style_of_that_name_in_the_other_part() {
    for (what, ways) in [("from the page", (PAGE, BACKGROUND)), ("from the background", (BACKGROUND, PAGE))] {
        for file in saved(&carried(&alike_in_name(), ways, true)) {
            assert_eq!(undefined(&file), Vec::<String>::new(), "{what}");
            // (`styles.xml` is the first of the parts, and the background page the second of the pages.)
            let there = 1 - ways.1;
            let tree = &trees(&file)[there];
            for (words, bullet) in [("Berth", "*"), ("Crane", "+")] {
                let level = list_round(tree, words).elements().next().expect("the level");
                assert_eq!(level.attr("text:bullet-char"), Some(bullet), "{what}: {words}");
            }
            let xml = part(&file.bytes, PARTS[there]);
            for says in
                ["\"iterative\"", "\"once-successive\"", "fo:orphans=\"2\"", "fo:orphans=\"3\"", "push-char-count=\"4\"", "push-char-count=\"5\""]
            {
                assert_eq!(xml.matches(says).count(), 1, "{what}: {says}: {xml}");
            }
        }
    }
}

/// A style names others: a numbered list the look of its numbers, a paragraph style its list. What the shape keeps as the file had it names styles too.
#[test]
fn a_copied_shape_brings_what_its_styles_name() {
    let text = r#"<text:list text:style-name="Steps"><text:list-item><text:p text:style-name="Step">One</text:p></text:list-item></text:list>"#;
    let boxed = format!(r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="3cm"><draw:text-box>{text}</draw:text-box></draw:frame>"#);
    let mut drawing = Drawing::a4().page(&format!(r#"<draw:g>{boxed}{SOLID}</draw:g>"#));
    drawing.masters =
        drawing.masters.replace(r#""PM1"/>"#, r#""PM1"><draw:rect svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/></style:master-page>"#);
    drawing.auto = [
        r#"<text:list-style style:name="Steps"><text:list-level-style-number text:level="1" text:style-name="Digit" style:num-format="1"/></text:list-style>"#,
        &bullets("Followed", 'x'),
        &style("Digit", "text", "text-properties", r#"fo:font-weight="bold""#),
        r#"<style:style style:name="Step" style:family="paragraph" style:list-style-name="Followed"><style:paragraph-properties fo:orphans="3"/></style:style>"#,
        &style("Scene", "graphic", "graphic-properties", r##"dr3d:ambient-color="#666666""##),
        &style("Solid", "graphic", "graphic-properties", r##"draw:fill="solid" draw:fill-color="#c00000""##),
    ]
    .concat();
    for stays in [true, false] {
        for file in saved(&carried(&drawing, (PAGE, BACKGROUND), stays)) {
            assert_eq!(undefined(&file), Vec::<String>::new(), "stays: {stays}");
            let styles = part(&file.bytes, "styles.xml");
            for says in ["style:num-format=\"1\"", "bullet-char=\"x\"", "\"#c00000\"", "fo:orphans=\"3\""] {
                assert_eq!(styles.matches(says).count(), 1, "stays: {stays}: {says}: {styles}");
            }
        }
    }
}

/// A style that both parts hold alike is the one the copy names, and no other is made.
#[test]
fn a_style_both_parts_hold_alike_is_not_written_again() {
    let mut drawing = alike_in_name();
    drawing.styles_auto = drawing.styles_auto.replace(&bullets("L1", '*'), &bullets("L1", '+'));
    for file in saved(&carried(&drawing, (PAGE, BACKGROUND), true)) {
        let styles = &trees(&file)[0];
        assert_eq!(list_round(styles, "Berth").attr("style:name"), list_round(styles, "Crane").attr("style:name"));
        assert_eq!(told(&file)[0][1], 1);
    }
}

/// A shape that goes to the other page leaves none of its styles behind that the save would say it left out.
#[test]
fn a_moved_shape_leaves_nothing_to_say() {
    for drawing in [apart_in_name(), alike_in_name()] {
        for ways in [(PAGE, BACKGROUND), (BACKGROUND, PAGE)] {
            for file in saved(&carried(&drawing, ways, false)) {
                let left: Vec<_> = file.notes.iter().filter(|note| matches!(note, SaveNote::DocumentDataUnwritten { .. })).collect();
                assert!(left.is_empty(), "{ways:?}: {left:?}");
                assert_eq!(undefined(&file), Vec::<String>::new(), "{ways:?}");
            }
        }
    }
}

/// Two shapes change places, on paragraph styles that both parts hold alike: each part still has the one that the shape which came to it names.
#[test]
fn shapes_that_change_places_keep_what_both_parts_hold_alike() {
    let mut drawing = alike_in_name();
    drawing.styles_auto = drawing.styles_auto.replace(r#"fo:orphans="2""#, r#"fo:orphans="3""#);
    let mut doc = carried(&drawing, (PAGE, BACKGROUND), false);
    let first = Arc::make_mut(doc.pages.get_mut(BACKGROUND).expect("the page")).shapes.remove(0).expect("the shape");
    Arc::make_mut(doc.pages.get_mut(PAGE).expect("the page")).shapes.push(first);
    for file in saved(&doc) {
        assert_eq!(undefined(&file), Vec::<String>::new());
        assert!(!file.notes.iter().any(|note| matches!(note, SaveNote::DocumentDataUnwritten { .. })), "{:?}", file.notes);
        for name in PARTS {
            let xml = part(&file.bytes, name);
            assert_eq!(xml.matches(r#"fo:orphans="3""#).count(), 1, "{name}: {xml}");
        }
    }
}

/// A style that uses a prefix which only its own part binds declares it in the other.
#[test]
fn a_style_takes_the_prefix_that_the_other_part_does_not_bind() {
    let text = r#"<text:p><text:date style:data-style-name="Day" text:date-value="2026-10-31">31</text:date></text:p>"#;
    let mut drawing = Drawing::a4()
        .page(&format!(r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="3cm"><draw:text-box>{text}</draw:text-box></draw:frame>"#));
    drawing.ns.push_str(r#" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0""#);
    drawing.masters =
        drawing.masters.replace(r#""PM1"/>"#, r#""PM1"><draw:rect svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"/></style:master-page>"#);
    drawing.auto = r#"<number:date-style style:name="Day"><number:day/></number:date-style>"#.to_owned();
    let mut doc = carried(&drawing, (PAGE, BACKGROUND), true);
    for (_, attrs) in doc.ext.make_mut().odf.roots.iter_mut().filter(|(name, _)| name.starts_with("styles.xml")) {
        *attrs = RawAttrs::from_pairs(attrs.iter().filter(|(key, _)| *key != "xmlns:number"));
    }
    for file in saved(&doc) {
        assert_eq!(undefined(&file), Vec::<String>::new());
        assert_eq!(part(&file.bytes, PARTS[0]).matches("<number:day/>").count(), 1);
    }
}

/// A `.diacraft` file of DiaCraft 0.2 says of no shape which part it was read from, and holds the styles of both parts as those of `content.xml`: the shapes of a background page find theirs.
#[test]
fn the_shapes_of_a_drawing_that_names_no_part_find_their_styles() {
    let (mut doc, _) = read(&source_of(&apart_in_name()), &Limits::default()).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(BACKGROUND).expect("the page"));
    let shape = Arc::make_mut(page.shapes.get_mut(0).expect("the shape"));
    assert!(std::mem::take(&mut shape.ext.make_mut().odf.in_styles));
    for kept in &mut doc.ext.make_mut().odf.styles {
        if let Some(kind) = kept.family.strip_prefix("auto-styles:") {
            kept.family = Arc::from(format!("auto:{kind}"));
        }
    }
    for file in saved(&doc) {
        assert_eq!(undefined(&file), Vec::<String>::new());
        assert_eq!(told(&file), [[1, 0, 1, 0], [1, 1, 1, 1]]);
    }
}
