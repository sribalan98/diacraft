//! An automatic style comes back from a visit through `.diacraft` in the part of the package it stood in (`docs/diacraft-format.md` 3.15): `styles.xml` holds
//! what the master pages name, `content.xml` what the pages name, and the two may each have a style of one name.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::package::flat::Flat;
use crate::support::drawing::Drawing;
use crate::write::model::shapes_as_read::visit_styles::{assert_same, part, source_of, through_codec, visit};

/// The two parts, `styles.xml` first.
pub(crate) const PARTS: [&str; 2] = ["styles.xml", "content.xml"];

/// A list style `name` whose bullet is `bullet`.
pub(crate) fn bullets(name: &str, bullet: char) -> String {
    format!(
        r#"<text:list-style style:name="{name}"><text:list-level-style-bullet text:level="1" text:bullet-char="{bullet}"><style:list-level-properties text:min-label-width="0.6cm"/></text:list-level-style-bullet></text:list-style>"#
    )
}

/// A date style `name` that shows `element` of the date.
fn date(name: &str, element: &str) -> String {
    format!(r#"<number:date-style style:name="{name}"><number:{element}/></number:date-style>"#)
}

/// A style `name` of `family` whose `properties` element holds `attribute`.
pub(crate) fn style(name: &str, family: &str, properties: &str, attribute: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="{family}"><style:{properties} {attribute}/></style:style>"#)
}

/// A text box on the graphic style `gr1` that holds a bullet and a date.
fn bullet_and_date(what: &str) -> String {
    format!(
        concat!(
            r#"<draw:frame draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="3cm"><draw:text-box>"#,
            r#"<text:list text:style-name="L1"><text:list-item><text:p text:style-name="P1"><text:span text:style-name="T1">{}</text:span></text:p></text:list-item></text:list>"#,
            r#"<text:p text:style-name="P1"><text:date style:data-style-name="D1" text:date-value="2026-10-31">31</text:date></text:p></draw:text-box></draw:frame>"#
        ),
        what
    )
}

/// The automatic styles of one part: each kind of style, every one of the name the other part has too. `n` tells the two apart.
fn every_kind(n: usize) -> String {
    [
        bullets("L1", ['*', '+'][n]),
        date("D1", ["day", "year"][n]),
        style("dp1", "drawing-page", "drawing-page-properties", [r##"draw:fill-color="#ff0000""##, r##"draw:fill-color="#00ff00""##][n]),
        style(
            "gr1",
            "graphic",
            "graphic-properties",
            [r#"draw:wrap-influence-on-position="iterative""#, r#"draw:wrap-influence-on-position="once-successive""#][n],
        ),
        style("P1", "paragraph", "paragraph-properties", [r#"fo:orphans="2""#, r#"fo:orphans="3""#][n]),
        style("T1", "text", "text-properties", [r#"fo:hyphenation-push-char-count="4""#, r#"fo:hyphenation-push-char-count="5""#][n]),
    ]
    .concat()
}

/// What tells the styles of [`every_kind`] of one part.
fn told(n: usize) -> [&'static str; 6] {
    [
        ["bullet-char=\"*\"", "<number:day/>", "\"#ff0000\"", "\"iterative\"", "fo:orphans=\"2\"", "push-char-count=\"4\""],
        ["bullet-char=\"+\"", "<number:year/>", "\"#00ff00\"", "\"once-successive\"", "fo:orphans=\"3\"", "push-char-count=\"5\""],
    ][n]
}

/// A drawing whose master page and whose page each hold a bullet and a date, on automatic styles of the same names in the two parts.
pub(crate) fn alike_in_name() -> Drawing {
    let mut drawing = Drawing::a4();
    drawing.ns.push_str(r#" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0""#);
    drawing.styles_auto.push_str(&every_kind(0));
    drawing.masters = drawing.masters.replace(
        r#"style:page-layout-name="PM1"/>"#,
        &format!(
            r#"style:page-layout-name="PM1" style:display-name="Default" draw:style-name="dp1">{}</style:master-page>"#,
            bullet_and_date("Berth")
        ),
    );
    drawing.auto.push_str(&every_kind(1));
    drawing.pages =
        format!(r#"<draw:page draw:name="page1" draw:style-name="dp1" draw:master-page-name="Default">{}</draw:page>"#, bullet_and_date("Crane"));
    drawing
}

/// [`alike_in_name`] with names of their own for the styles of `styles.xml`, as LibreOffice gives them.
pub(crate) fn apart_in_name() -> Drawing {
    let mut drawing = alike_in_name();
    for (from, to) in [("L1", "ML1"), ("D1", "MD1"), ("dp1", "Mdp1"), ("gr1", "Mgr1"), ("P1", "MP1"), ("T1", "MT1")] {
        let named = |xml: &str| xml.replace(&format!("\"{from}\""), &format!("\"{to}\""));
        (drawing.styles_auto, drawing.masters) = (named(&drawing.styles_auto), named(&drawing.masters));
    }
    drawing
}

/// The families and names of the kept styles of `doc` that are automatic, in order, the page layouts left out.
fn automatic(doc: &Document) -> Vec<String> {
    let styles = doc.ext.get().map(|data| data.odf.styles.clone()).unwrap_or_default();
    let said = styles.iter().filter(|s| s.family.starts_with("auto") && !s.family.ends_with(":page-layout"));
    said.map(|s| format!("{} {}", s.family, s.name)).collect()
}

#[test]
fn two_styles_of_one_name_each_come_back_in_their_own_part() {
    let written = assert_same("the parts name their styles alike", &alike_in_name());
    for (n, name) in PARTS.iter().enumerate() {
        let xml = part(&written, name);
        for (own, other) in told(n).iter().zip(told(1 - n)) {
            assert_eq!((xml.matches(own).count(), xml.matches(other).count()), (1, 0), "{name}: {own} and not {other}: {xml}");
        }
    }
}

/// The page draws its own background, not the master page's.
#[test]
fn a_page_holds_the_drawing_page_style_of_its_own_part() {
    let (doc, _) = read(&source_of(&alike_in_name()), &Limits::default()).unwrap();
    let held = doc.pages.get(0).and_then(|page| page.ext.get()).and_then(|data| data.odf.drawing_page_style.clone()).expect("the page's style");
    assert_eq!(held.children.len(), 1);
    assert!(format!("{held:?}").contains("#00ff00"), "{held:?}");
}

/// A style of `styles.xml` that says nothing the cells do not hold is told apart from the one of its name in `content.xml` that does: neither shape takes what the other's style kept.
#[test]
fn a_style_that_keeps_nothing_does_not_take_what_its_namesake_keeps() {
    for (what, of_styles, of_content) in [
        ("the page's keeps", r##"draw:fill-color="#ff0000""##, r#"draw:wrap-influence-on-position="iterative""#),
        ("the master page's keeps", r#"draw:wrap-influence-on-position="iterative""#, r##"draw:fill-color="#ff0000""##),
    ] {
        let shape = |words: &str| {
            format!(
                r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="3cm"><text:p text:style-name="P1">{words}</text:p></draw:rect>"#
            )
        };
        let paragraph = |n: usize| style("P1", "paragraph", "paragraph-properties", [r#"fo:text-align="center""#, r#"fo:orphans="3""#][n]);
        let mut drawing = Drawing::a4().page(&shape("Crane"));
        drawing.masters =
            drawing.masters.replace(r#""PM1"/>"#, &format!(r#""PM1" style:display-name="Default">{}</style:master-page>"#, shape("Berth")));
        drawing.styles_auto.push_str(&format!("{}{}", style("gr1", "graphic", "graphic-properties", of_styles), paragraph(0)));
        drawing.auto.push_str(&format!("{}{}", style("gr1", "graphic", "graphic-properties", of_content), paragraph(1)));
        let written = assert_same(what, &drawing);
        let kept = |name: &str| (part(&written, name).matches("wrap-influence").count(), part(&written, name).matches("orphans").count());
        let expected = if what.starts_with("the page's") { [(0, 0), (1, 1)] } else { [(1, 0), (0, 1)] };
        assert_eq!(PARTS.map(kept), expected, "{what}");
    }
}

/// A flat drawing has one container: a style that a master page names goes in `styles.xml` of the package, one that a page names in `content.xml`, one that both name in both, and a style that
/// another style names goes with it. One that nothing names is `content.xml`'s.
#[test]
fn the_styles_of_a_flat_drawing_go_in_the_part_of_what_names_them() {
    let list = |style: &str| format!(r#"<text:list text:style-name="{style}"><text:list-item><text:p>a</text:p></text:list-item></text:list>"#);
    let paragraph = |style: &str| format!(r#"<text:p text:style-name="{style}">b</text:p>"#);
    let boxed = |text: &str| {
        format!(r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="3cm"><draw:text-box>{text}</draw:text-box></draw:frame>"#)
    };
    let mut drawing = Drawing::a4().page(&boxed(&format!("{}{}", list("Page"), list("Both"))));
    drawing.masters = drawing.masters.replace(
        r#""PM1"/>"#,
        &format!(r#""PM1">{}</style:master-page>"#, boxed(&format!("{}{}{}", list("Master"), list("Both"), paragraph("MP1")))),
    );
    for (name, bullet) in [("Page", 'a'), ("Master", 'b'), ("Both", 'c'), ("Followed", 'd'), ("Nobody", 'e')] {
        drawing.auto.push_str(&bullets(name, bullet));
    }
    drawing.auto.push_str(r#"<style:style style:name="MP1" style:family="paragraph" style:list-style-name="Followed"/>"#);
    let flat = Flat::of(&drawing).bytes();
    let (doc, _) = read(&flat, &Limits::default()).unwrap();
    assert_eq!(
        automatic(&doc),
        [
            "auto:list-style Page",
            "auto-styles:list-style Master",
            "auto:list-style Both",
            "auto-styles:list-style Followed",
            "auto:list-style Nobody",
            "auto-styles:paragraph MP1",
            "auto-styles:list-style Both"
        ]
    );
    // In one step, and by way of a `.diacraft` file.
    let straight = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let (visited, _) = visit(&flat).unwrap();
    for (route, written) in [("saved as a package", straight), ("through .diacraft", visited)] {
        for (name, own) in PARTS.iter().zip([["Master", "Both", "Followed"], ["Page", "Both", "Nobody"]]) {
            let xml = part(&written, name);
            let defined = |style: &str| xml.contains(&format!(r#"<text:list-style style:name="{style}""#));
            let found: Vec<&str> = ["Master", "Page", "Both", "Followed", "Nobody"].into_iter().filter(|style| defined(style)).collect();
            assert!(own.iter().all(|style| defined(style)) && found.len() == own.len(), "{route}, {name}: {found:?}");
        }
        assert!(part(&written, "styles.xml").contains(r#"style:list-style-name="Followed""#), "{route}: the paragraph style names it");
    }
}

/// The flat drawing's one style of a name is each part's: the shape of the master page and the shape of the page both have what it keeps.
#[test]
fn a_style_both_a_master_page_and_a_page_of_a_flat_drawing_name_keeps_what_it_holds_in_both_parts() {
    let shape = r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="3cm"><text:p text:style-name="P1">Berth</text:p></draw:rect>"#;
    let mut drawing = Drawing::a4().page(shape);
    drawing.masters = drawing.masters.replace(r#""PM1"/>"#, &format!(r#""PM1">{shape}</style:master-page>"#));
    drawing.auto.push_str(&style("gr1", "graphic", "graphic-properties", r#"draw:wrap-influence-on-position="iterative""#));
    drawing.auto.push_str(&style("P1", "paragraph", "paragraph-properties", r#"fo:orphans="3""#));
    let (written, _) = visit(&Flat::of(&drawing).bytes()).unwrap();
    for name in PARTS {
        let xml = part(&written, name);
        assert_eq!((xml.matches("\"iterative\"").count(), xml.matches("fo:orphans=\"3\"").count()), (1, 1), "{name}: {xml}");
    }
}

/// A `.diacraft` file of DiaCraft 0.2 holds the styles of both parts under the word `auto`: its list styles go in `content.xml`, as that version read them, a master page's drawing-page style goes
/// where the master page finds it, and what the styles of the master page's shapes keep is found.
#[test]
fn a_drawing_that_holds_both_parts_styles_as_auto_opens_as_it_did() {
    let (doc, _) = read(&source_of(&apart_in_name()), &Limits::default()).unwrap();
    let mut old = through_codec(&doc);
    for kept in &mut old.ext.make_mut().odf.styles {
        if let Some(kind) = kept.family.strip_prefix("auto-styles:") {
            kept.family = Arc::from(format!("auto:{kind}"));
        }
    }
    assert_ne!(automatic(&old), automatic(&doc));
    let written = write_with(&through_codec(&old), None, &WriteOptions::default()).unwrap().bytes;
    let [styles, content] = PARTS.map(|name| part(&written, name));
    for name in ["ML1", "L1", "MD1", "D1"] {
        assert!(content.contains(&format!(r#"style:name="{name}""#)) && !styles.contains(&format!(r#"style:name="{name}""#)), "{name}: {content}");
    }
    let [mine, theirs] = [told(0), told(1)];
    for at in 2..6 {
        assert_eq!((styles.matches(mine[at]).count(), styles.matches(theirs[at]).count()), (1, 0), "{}: {styles}", mine[at]);
        assert_eq!((content.matches(mine[at]).count(), content.matches(theirs[at]).count()), (0, 1), "{}: {content}", theirs[at]);
    }
}
