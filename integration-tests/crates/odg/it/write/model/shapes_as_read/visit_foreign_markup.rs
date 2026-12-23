//! **What another program puts in an `.odg` is not lost without a word by the way through a `.diacraft` file**: OpenDocument lets an element and an attribute of
//! another namespace stand in any element of a drawing, and each is in the file DiaCraft writes afterwards, where it stood, or the reports of the read and of the save say what is left out.
//!
//! One drawing holds an element of every kind a drawing is made of. Each element in turn is given an attribute, a first child and a last child of a namespace DiaCraft does not know; the drawing goes
//! through the whole-model codec (the `.diacraft` path) and is written from the model alone, and the three are looked for in the new file.

use std::sync::OnceLock;

use diacraft_container::xml::{El, Node, parse, to_bytes};
use diacraft_odg::package::Package;
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::build::{DRAWING, package};
use crate::support::drawing::{Drawing, NS};
use crate::write::model::shapes_as_read::visit_styles::through_codec;

/// The names an element is marked with: an attribute, a first child and a last child.
const MARKS: [&str; 3] = ["x:berth", "x:crane", "x:quay"];

/// The elements whose marks are in the new file and in another element than before, each with that element: what stands in a run or a field is written beside it in the paragraph, and the marks of a
/// frame that holds a table, and of a form control, are on the plain shape a copy writes in its place.
const MOVED: [(&str, &str); 4] =
    [("text:span", "text:p"), ("text:author-name", "text:p"), ("draw:frame", "draw:custom-shape"), ("draw:control", "draw:custom-shape")];

/// The namespace of the marks, which DiaCraft does not know, and those of the drawing's own markup that the tests' roots do not declare.
const X: &str = r#" xmlns:x="urn:example:harbour" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" xmlns:math="http://www.w3.org/1998/Math/MathML" xmlns:form="urn:oasis:names:tc:opendocument:xmlns:form:1.0""#;

const FONTS: &str = r#"<style:font-face style:name="F1" svg:font-family="Liberation Sans" style:font-pitch="variable"><svg:font-face-src><svg:font-face-name svg:name="Liberation Sans"/></svg:font-face-src></style:font-face>"#;

/// The common styles, a style of every family DiaCraft reads and the named definitions.
const COMMON: &str = concat!(
    r##"<draw:gradient draw:name="G1" draw:style="linear" draw:start-color="#000000" draw:end-color="#ffffff"/>"##,
    r##"<draw:hatch draw:name="H1" draw:style="single" draw:color="#000000" draw:distance="0.2cm" draw:rotation="0"/>"##,
    r##"<draw:opacity draw:name="O1" draw:style="linear" draw:start="0%" draw:end="100%"/>"##,
    r##"<draw:marker draw:name="M1" svg:viewBox="0 0 20 30" svg:d="M10 0 L0 30 L20 30 Z"/>"##,
    r##"<draw:stroke-dash draw:name="S1" draw:style="rect" draw:dots1="1" draw:dots1-length="0.2cm" draw:distance="0.1cm"/>"##,
    r##"<draw:fill-image draw:name="I1" xlink:href="Pictures/a.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"##,
    r##"<style:default-style style:family="graphic"><style:graphic-properties draw:fill="none"/><style:paragraph-properties style:tab-stop-distance="1cm"/><style:text-properties fo:font-size="12pt"/></style:default-style>"##,
    r##"<style:style style:name="Cg" style:display-name="Quay side" style:family="graphic"><style:graphic-properties draw:fill="gradient" draw:fill-gradient-name="G1" draw:stroke="dash" draw:stroke-dash="S1" draw:marker-start="M1"/>"##,
    r##"<style:paragraph-properties fo:margin-left="0.2cm"><style:tab-stops><style:tab-stop style:position="3cm"/></style:tab-stops></style:paragraph-properties><style:text-properties fo:color="#112233"/></style:style>"##,
    r##"<style:style style:name="Cp" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-weight="bold"/></style:style>"##,
    r##"<style:style style:name="Ct" style:family="text"><style:text-properties fo:font-style="italic"/></style:style>"##,
    r##"<text:list-style style:name="CL"><text:list-level-style-bullet text:level="1" text:bullet-char="*"><style:list-level-properties text:min-label-width="0.6cm"/><style:text-properties fo:color="#445566"/></text:list-level-style-bullet></text:list-style>"##,
    r##"<number:number-style style:name="CN"><number:number number:min-integer-digits="1"/></number:number-style>"##,
    r##"<style:presentation-page-layout style:name="CPL"><presentation:placeholder presentation:object="title" svg:x="1cm" svg:y="1cm" svg:width="5cm" svg:height="1cm"/></style:presentation-page-layout>"##
);

/// The paragraphs of a text: every kind of element one holds.
const TEXT: &str = concat!(
    r##"<text:p text:style-name="P1">Berth<text:s text:c="2"/><text:tab/><text:line-break/><text:span text:style-name="T1">one <text:span>two</text:span></text:span>"##,
    r##"<text:a xlink:type="simple" xlink:href="http://example.com/quay">three</text:a><text:bookmark text:name="b1"/><text:soft-page-break/>"##,
    r##"<text:date style:data-style-name="D1" text:date-value="2026-10-31">31/2026</text:date><text:page-number text:select-page="current">1</text:page-number><text:author-name>A</text:author-name></text:p>"##,
    r##"<text:h text:outline-level="1">Crane</text:h>"##,
    r##"<text:list text:style-name="L1"><text:list-header><text:p>head</text:p></text:list-header><text:list-item><text:p><text:span>item</text:span></text:p><text:list><text:list-item><text:p>deep</text:p></text:list-item></text:list></text:list-item></text:list>"##
);

/// The parts of a drawing that are markup, by name.
type Parts = Vec<(&'static str, El)>;

/// Entries of a package.
type Files = Vec<(String, Vec<u8>)>;

/// The automatic styles of a part, whose styles have names that end in `n`. The shape's own text is on `QN`, which has no parent: a shape whose graphic style and whose paragraph style have common
/// styles of two names is refused in words.
fn automatic(n: usize) -> String {
    [
        r##"<style:style style:name="grN" style:family="graphic" style:parent-style-name="Cg"><style:graphic-properties draw:fill="solid" draw:fill-color="#336699"><style:background-image/></style:graphic-properties><style:paragraph-properties fo:text-align="end"/><style:text-properties fo:color="#ff0000"/></style:style>"##,
        r##"<style:style style:name="PN" style:family="paragraph" style:parent-style-name="Cp"><style:paragraph-properties fo:margin-left="1cm"><style:tab-stops><style:tab-stop style:position="2cm" style:type="center"/></style:tab-stops><style:drop-cap style:lines="2"/><style:background-image/></style:paragraph-properties><style:text-properties fo:font-size="14pt"/></style:style>"##,
        r##"<style:style style:name="QN" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"##,
        r##"<style:style style:name="TN" style:family="text"><style:text-properties fo:color="#00ff00" style:font-name="F1"/></style:style>"##,
        r##"<style:style style:name="dpN" style:family="drawing-page"><style:drawing-page-properties draw:fill="none"/></style:style>"##,
        r##"<style:style style:name="taN" style:family="table"><style:table-properties style:width="4cm"/></style:style>"##,
        r##"<text:list-style style:name="LN"><text:list-level-style-number text:level="1" style:num-format="1"><style:list-level-properties text:list-level-position-and-space-mode="label-alignment"><style:list-level-label-alignment text:label-followed-by="listtab" fo:margin-left="1cm"/></style:list-level-properties><style:text-properties fo:color="#0000ff"/></text:list-level-style-number></text:list-style>"##,
        r##"<number:date-style style:name="DN"><number:day/><number:text>/</number:text><number:year/></number:date-style>"##,
    ]
    .concat()
    .replace("N\"", &format!("{n}\""))
}

/// The shapes of a page: an element of every kind the reader makes a shape of, and of the kinds it keeps.
fn shapes() -> String {
    let at = |n: usize| format!(r#"svg:x="{}cm" svg:y="{}cm" svg:width="3cm" svg:height="2cm""#, 1 + 4 * (n % 5), 1 + 3 * (n / 5));
    let frame = |n: usize, inside: &str| format!(r#"<draw:frame draw:style-name="gr1" {}>{inside}</draw:frame>"#, at(n));
    [
        format!(
            concat!(
                r#"<draw:rect draw:style-name="gr1" draw:text-style-name="Q1" xml:id="s1" draw:id="s1" draw:layer="layout" {}><svg:title>Pier</svg:title><svg:desc>The pier</svg:desc>"#,
                r#"<office:event-listeners><script:event-listener script:event-name="dom:click" script:language="ooo:script" xlink:href="vnd.sun.star.script:a" xlink:type="simple"/></office:event-listeners>"#,
                r#"<draw:glue-point draw:id="5" svg:x="10%" svg:y="-20%" draw:escape-direction="auto"/>{}</draw:rect>"#
            ),
            at(0),
            TEXT
        ),
        format!(r#"<draw:ellipse draw:style-name="gr1" xml:id="s2" draw:id="s2" {}><text:p>e</text:p></draw:ellipse>"#, at(1)),
        r#"<draw:circle svg:cx="11cm" svg:cy="2cm" svg:r="1cm"/>"#.to_owned(),
        r#"<draw:line draw:style-name="gr1" svg:x1="13cm" svg:y1="1cm" svg:x2="16cm" svg:y2="3cm"><text:p>l</text:p></draw:line>"#.to_owned(),
        format!(r#"<draw:polyline {} svg:viewBox="0 0 100 100" draw:points="0,0 100,0 50,100"/>"#, at(4)),
        format!(r#"<draw:polygon {} svg:viewBox="0 0 100 100" draw:points="0,0 100,0 50,100"/>"#, at(5)),
        format!(r#"<draw:path {} svg:viewBox="0 0 100 100" svg:d="M 0 0 L 100 0 C 100 50 50 100 0 100 Z"/>"#, at(6)),
        format!(r#"<draw:regular-polygon {} draw:corners="5" draw:concave="false"/>"#, at(7)),
        r#"<draw:connector draw:style-name="gr1" draw:start-shape="s1" draw:start-glue-point="5" draw:end-shape="s2" draw:end-glue-point="3" svg:x1="2cm" svg:y1="2cm" svg:x2="5cm" svg:y2="2cm"><text:p>c</text:p></draw:connector>"#.to_owned(),
        format!(
            concat!(
                r#"<draw:custom-shape draw:style-name="gr1" {}><text:p text:style-name="P1">x</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:modifiers="5400" "#,
                r#"draw:enhanced-path="M ?f0 0 L 21600 0 21600 21600 0 21600 Z N"><draw:equation draw:name="f0" draw:formula="$0 "/><draw:handle draw:handle-position="$0 top"/></draw:enhanced-geometry></draw:custom-shape>"#
            ),
            at(8)
        ),
        frame(9, r#"<draw:text-box fo:min-height="1cm"><text:p>box</text:p><text:section text:name="Sec"><text:p>in</text:p></text:section></draw:text-box><svg:title>Box</svg:title>"#),
        frame(10, r#"<draw:text-box><text:p/></draw:text-box>"#),
        frame(
            11,
            r#"<draw:image xlink:href="Pictures/a.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"><text:p/></draw:image><svg:desc>A picture</svg:desc><draw:image-map><draw:area-rectangle svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm" xlink:href="http://example.com/" xlink:type="simple"/></draw:image-map>"#,
        ),
        frame(12, r#"<draw:object><math:math><math:mi>x</math:mi></math:math></draw:object><draw:image xlink:href="Pictures/a.png" xlink:type="simple"/>"#),
        frame(
            13,
            r#"<table:table><table:table-column/><table:table-row><table:table-cell><text:p>cell</text:p></table:table-cell></table:table-row></table:table>"#,
        ),
        format!(
            r#"<draw:g draw:name="Yard" draw:style-name="gr1"><svg:title>Yard</svg:title><draw:rect {}/><draw:g draw:name="Shed"><draw:ellipse {}/></draw:g></draw:g>"#,
            at(14),
            at(15)
        ),
        format!(r#"<draw:a xlink:type="simple" xlink:href="http://example.com/yard"><draw:rect {}><text:p>linked</text:p></draw:rect></draw:a>"#, at(16)),
        format!(r#"<draw:caption draw:style-name="gr1" {} draw:caption-point-x="-1cm" draw:caption-point-y="2cm"><text:p>callout</text:p></draw:caption>"#, at(17)),
        r#"<draw:measure draw:style-name="gr1" svg:x1="13cm" svg:y1="11cm" svg:x2="16cm" svg:y2="11cm"><text:p><text:measure text:kind="value">3</text:measure></text:p></draw:measure>"#.to_owned(),
        format!(
            r#"<dr3d:scene draw:style-name="gr1" {} dr3d:projection="parallel" dr3d:vrp="(0 0 1000)" dr3d:vpn="(0 0 1)" dr3d:vup="(0 1 0)"><dr3d:light dr3d:direction="(0 0 1)"/><dr3d:cube dr3d:min-edge="(0 0 0)" dr3d:max-edge="(100 100 100)"/></dr3d:scene>"#,
            at(19)
        ),
        format!(r#"<draw:control {} draw:control="ctl1"/>"#, at(20)),
        format!(r#"<draw:page-thumbnail {} draw:page-number="1"/>"#, at(21)),
    ]
    .concat()
}

/// The files of the drawing that holds them all, as elements: the four parts and the others.
fn base() -> &'static (Parts, Files) {
    static BASE: OnceLock<(Parts, Files)> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut drawing = Drawing::a4().common(COMMON).auto(&automatic(1));
        drawing.version = "1.4".to_owned();
        drawing.ns.push_str(X);
        drawing.fonts = FONTS.to_owned();
        drawing.styles_auto.push_str(&automatic(2));
        drawing.styles_auto = drawing.styles_auto.replace(
            "</style:page-layout>",
            "<style:header-style><style:header-footer-properties fo:min-height=\"1cm\"/></style:header-style></style:page-layout>",
        );
        drawing.masters = drawing.masters.replace(
            r#"style:page-layout-name="PM1"/>"#,
            concat!(
                r#"style:page-layout-name="PM1" draw:style-name="dp2"><draw:rect draw:style-name="gr2" svg:x="1cm" svg:y="25cm" svg:width="5cm" svg:height="1cm"><text:list text:style-name="L2"><text:list-item>"#,
                r#"<text:p text:style-name="P2">of the master <text:span text:style-name="T2">page</text:span></text:p></text:list-item></text:list></draw:rect></style:master-page>"#,
                r#"<style:master-page style:name="Bare" style:page-layout-name="PM1"><svg:title>Bare</svg:title></style:master-page>"#
            ),
        );
        drawing.pages = format!(
            concat!(
                r#"<text:sequence-decls><text:sequence-decl text:display-outline-level="0" text:name="Drawing"/></text:sequence-decls>"#,
                r#"<draw:page draw:name="page1" draw:style-name="dp1" draw:master-page-name="Default"><svg:title>Harbour</svg:title><svg:desc>All of it</svg:desc>"#,
                r#"<draw:layer-set><draw:layer draw:name="layout"/><draw:layer draw:name="mine"><svg:title>Mine</svg:title></draw:layer></draw:layer-set>"#,
                r#"<office:forms><form:form form:name="f"><form:button form:name="b" xml:id="ctl1" form:id="ctl1"/></form:form></office:forms>{}"#,
                r#"<office:annotation svg:x="1cm" svg:y="1cm"><dc:creator>A</dc:creator><dc:date>2026-10-31T10:00:00</dc:date><text:p>note</text:p></office:annotation></draw:page>"#,
                r#"<draw:page draw:name="page2" draw:master-page-name="Bare"/>"#
            ),
            shapes()
        );
        let scripts = r#"<office:scripts><office:event-listeners/></office:scripts>"#;
        let content = drawing.content_xml().replacen("<office:font-face-decls>", &format!("{scripts}<office:font-face-decls>"), 1);
        let meta = format!(
            concat!(
                "<office:document-meta {}{} office:version=\"1.4\"><office:meta><meta:generator>TestWriter/1</meta:generator><dc:title>Harbour</dc:title><meta:keyword>quay</meta:keyword>",
                "<meta:user-defined meta:name=\"Depth\" meta:value-type=\"float\">7</meta:user-defined><meta:document-statistic meta:object-count=\"3\"/></office:meta></office:document-meta>"
            ),
            NS, X
        );
        let settings = format!(
            concat!(
                "<office:document-settings {}{} office:version=\"1.4\"><office:settings><config:config-item-set config:name=\"ooo:view-settings\"><config:config-item config:name=\"VisibleAreaTop\" config:type=\"int\">0</config:config-item>",
                "<config:config-item-map-indexed config:name=\"Views\"><config:config-item-map-entry><config:config-item config:name=\"ViewId\" config:type=\"string\">view1</config:config-item></config:config-item-map-entry></config:config-item-map-indexed>",
                "</config:config-item-set></office:settings></office:document-settings>"
            ),
            NS, X
        );
        let tree = |xml: &str| parse(xml.as_bytes()).unwrap_or_else(|e| panic!("{e}: {xml}"));
        let parts = vec![
            ("content.xml", tree(&content)),
            ("styles.xml", tree(&drawing.styles_xml())),
            ("meta.xml", tree(&meta)),
            ("settings.xml", tree(&settings)),
        ];
        (parts, vec![("Pictures/a.png".to_owned(), b"\x89PNG\r\n\x1a\nharbour".to_vec())])
    })
}

/// The element numbered `at` in document order.
fn nth<'e>(el: &'e mut El, at: &mut usize) -> Option<&'e mut El> {
    if *at == 0 {
        return Some(el);
    }
    *at -= 1;
    el.children.iter_mut().filter_map(|node| if let Node::El(child) = node { Some(child) } else { None }).find_map(|child| nth(child, at))
}

fn count(el: &El) -> usize {
    1 + el.elements().map(count).sum::<usize>()
}

/// The names of the elements that hold a mark in `el`, each with the mark.
fn holders<'e>(el: &'e El, out: &mut Vec<(&'static str, &'e str)>) {
    for mark in MARKS {
        if el.attr(mark).is_some() || el.elements().any(|child| child.name == mark) {
            out.push((mark, &el.name));
        }
    }
    for child in el.elements() {
        holders(child, out);
    }
}

/// What a visit of the drawing says is left out, in the report of the read and the notes of the save, and the entries of the file written.
fn visited(parts: &[(&'static str, El)], files: &[(String, Vec<u8>)]) -> Result<(String, Files), String> {
    let mut all: Files = parts.iter().map(|(name, tree)| ((*name).to_owned(), to_bytes(tree, &[], &[], true).unwrap_or_default())).collect();
    all.extend(files.iter().cloned());
    let (doc, report) = read(&package(DRAWING, all), &Limits::default()).map_err(|e| format!("does not read: {e}"))?;
    let options = WriteOptions { content_unchanged: true, ..WriteOptions::default() };
    let written = write_with(&through_codec(&doc), None, &options).map_err(|e| format!("refused: {e}"))?;
    let made = Package::read(&written.bytes, &Limits::default()).map_err(|e| format!("does not open: {e}"))?;
    let entries = made.parts().filter_map(|name| Some((name.to_owned(), made.part(name)?.to_vec()))).collect();
    Ok((format!("{:?} {:?}", report.not_kept, written.notes), entries))
}

/// Marks every element of the part `name` in turn, those of every `of` numbered `turn`, with each mark, and looks for the mark.
#[track_caller]
fn every_mark_is_kept_or_said(name: &str, (turn, of): (usize, usize)) {
    let (parts, files) = base();
    let (said_before, _) = visited(parts, files).unwrap_or_else(|e| panic!("the drawing with no mark: {e}"));
    let part = parts.iter().position(|(n, _)| *n == name).expect("a part");
    let mut wrong: Vec<String> = Vec::new();
    // One mark in each visit, so that what is said of one does not stand for another.
    let marks = (0..count(&parts[part].1)).skip(turn).step_by(of).flat_map(|at| MARKS.iter().enumerate().map(move |(kind, mark)| (at, kind, *mark)));
    for (at, kind, mark) in marks {
        let mut marked = parts.clone();
        let el = nth(&mut marked[part].1, &mut at.clone()).expect("an element");
        let holder = el.name.clone();
        let made = || Node::El(El { name: mark.to_owned(), attrs: Vec::new(), children: Vec::new() });
        match kind {
            0 => el.attrs.push((mark.to_owned(), "7".to_owned())),
            1 => el.children.insert(0, made()),
            _ => el.children.push(made()),
        }
        let (said, entries) = match visited(&marked, files) {
            Ok(done) => done,
            Err(e) => {
                wrong.push(format!("{holder} ({at}) with {mark}: {e}"));
                continue;
            }
        };
        let trees: Vec<El> = entries.iter().filter(|(entry, _)| entry.ends_with(".xml")).filter_map(|(_, bytes)| parse(bytes).ok()).collect();
        let mut found = Vec::new();
        trees.iter().for_each(|tree| holders(tree, &mut found));
        if found.iter().any(|(_, el)| *el == holder || MOVED.contains(&(holder.as_str(), *el))) || said != said_before {
            continue;
        }
        let elsewhere: Vec<&str> = found.iter().map(|(_, el)| *el).collect();
        let carried = entries.iter().any(|(_, bytes)| String::from_utf8_lossy(bytes).contains(mark));
        wrong.push(match (elsewhere.first(), carried) {
            (Some(_), _) => format!("{holder} ({at}): {mark} is in {elsewhere:?}"),
            (None, true) => format!("{holder} ({at}): {mark} is in DiaCraft's data alone"),
            (None, false) => format!("{holder} ({at}): {mark} is lost and nothing says so"),
        });
    }
    assert!(wrong.is_empty(), "{} of {name}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn another_programs_markup_on_the_pages_is_kept_or_said_first_third() {
    every_mark_is_kept_or_said("content.xml", (0, 3));
}

#[test]
fn another_programs_markup_on_the_pages_is_kept_or_said_second_third() {
    every_mark_is_kept_or_said("content.xml", (1, 3));
}

#[test]
fn another_programs_markup_on_the_pages_is_kept_or_said_last_third() {
    every_mark_is_kept_or_said("content.xml", (2, 3));
}

#[test]
fn another_programs_markup_in_the_styles_is_kept_or_said_first_half() {
    every_mark_is_kept_or_said("styles.xml", (0, 2));
}

#[test]
fn another_programs_markup_in_the_styles_is_kept_or_said_second_half() {
    every_mark_is_kept_or_said("styles.xml", (1, 2));
}

#[test]
fn another_programs_markup_in_the_document_data_and_the_settings_is_kept_or_said() {
    every_mark_is_kept_or_said("meta.xml", (0, 1));
    every_mark_is_kept_or_said("settings.xml", (0, 1));
}

/// The attributes of a master page that holds shapes, which the writer makes anew for its background page: those of the standard and of another program come back, once each, and one whose prefix
/// the master page declares itself, whose namespace the model does not hold, is said to be left out.
#[test]
fn a_master_page_with_shapes_keeps_the_attributes_no_field_reads() {
    let (parts, files) = base();
    let (said_before, _) = visited(parts, files).unwrap();
    let with = |attrs: &[(&str, &str)]| {
        let mut marked = parts.clone();
        let styles = &mut marked.iter_mut().find(|(name, _)| *name == "styles.xml").unwrap().1;
        let at = (0..count(styles)).find(|at| nth(styles, &mut at.clone()).unwrap().name == "style:master-page").unwrap();
        nth(styles, &mut at.clone()).unwrap().attrs.extend(attrs.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())));
        let (said, entries) = visited(&marked, files).unwrap();
        let (_, bytes) = entries.into_iter().find(|(entry, _)| entry == "styles.xml").unwrap();
        (said, parse(&bytes).unwrap())
    };
    let masters = |styles: &El| -> Vec<Vec<(String, String)>> {
        let holder = styles.elements().find(|el| el.name == "office:master-styles").unwrap();
        holder
            .elements()
            .filter(|el| el.name == "style:master-page" && el.elements().any(|child| child.name.starts_with("draw:")))
            .map(|el| el.attrs.clone())
            .collect()
    };
    let (said, styles) = with(&[("style:next-style-name", "Bare"), ("x:berth", "2"), ("x:crane", "3")]);
    assert_eq!(said, said_before, "nothing is left out");
    let found = masters(&styles);
    let [master] = &found[..] else { panic!("one master page with shapes") };
    for (name, value) in [("style:name", "Default"), ("style:next-style-name", "Bare"), ("x:berth", "2"), ("x:crane", "3")] {
        let found: Vec<&str> = master.iter().filter(|(key, _)| key == name).map(|(_, value)| value.as_str()).collect();
        assert_eq!(found, [value], "{name} of {master:?}");
    }
    let (said, styles) = with(&[("xmlns:y", "urn:example:own"), ("y:berth", "1")]);
    assert!(!masters(&styles).iter().flatten().any(|(name, _)| name.starts_with("y:")));
    assert_ne!(said, said_before, "the attribute is said to be left out");
}
