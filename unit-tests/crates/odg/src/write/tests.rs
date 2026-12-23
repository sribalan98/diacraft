mod read_back;

use std::sync::Arc;

use super::{paragraphs::zero, save::new_index::shifted, styling::styles, *};
use diacraft_container::ContainerError;

/// The colour of the text, a formula, which the markup cannot say: the rows ride in DiaCraft's data.
const COLOUR: &str = "RGB(200,30,30)";

/// `shifted_path` is the writer's own shift (`route::shifted`), public for the fuzz target: a path moved down the page, and `None` for one that cannot be placed.
#[test]
fn shifted_path_is_the_writers_own_shift_of_a_connectors_path() {
    assert_eq!(shifted_path("M 4000 10000 v 2000", 2000.0).as_deref(), Some("M 4000 12000 v 2000"));
    assert_eq!(shifted_path("M 1 2 L 3 4", -10.0).as_deref(), Some("M 1 -8 L 3 -6"));
    assert_eq!(shifted_path("M 1 2 X", 10.0), None);
    assert_eq!(shifted_path("M 1 2", f64::NAN), None);
}

/// A cap error's numbers: which cap it names and the number.
fn limit(r: Result<(), WriteError>) -> Option<(&'static str, u64)> {
    match r {
        Err(WriteError::Limit { what, max }) => Some((what, max)),
        _ => None,
    }
}

/// A part of `n` automatic graphic styles `gr1` to `grN`, each with graphic properties holding `draw:fill`, and the `n` styles a save made.
fn made_styles(n: usize) -> (String, Vec<styling::styles::Written>) {
    let body: String = (1..=n)
        .map(|k| format!(r#"<style:style style:name="gr{k}" style:family="graphic"><style:graphic-properties draw:fill="solid"/></style:style>"#))
        .collect();
    let part = format!(
        r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"><office:automatic-styles>{body}</office:automatic-styles><office:body><office:drawing><draw:page/></office:drawing></office:body></office:document-content>"#
    );
    let made = (1..=n).map(|k| styles::Written { name: format!("gr{k}"), family: Fam::Graphic, attrs: vec![(Ns::Draw, "fill")], prop: 0 }).collect();
    (part, made)
}

/// A package of the two parts as given.
fn package_of(content: &str, styles: &str) -> Vec<u8> {
    use diacraft_container::zip::ArchiveWriter;
    let manifest = concat!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3">"#,
        r#"<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.graphics"/>"#,
        r#"<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>"#,
        r#"<manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/></manifest:manifest>"#
    );
    let mut w = ArchiveWriter::new();
    let parts = [
        ("mimetype", "application/vnd.oasis.opendocument.graphics", Method::Stored),
        ("content.xml", content, Method::Deflated),
        ("styles.xml", styles, Method::Deflated),
        ("META-INF/manifest.xml", manifest, Method::Deflated),
    ];
    for (name, data, method) in parts {
        assert!(w.add(name, data.as_bytes(), method).is_ok());
    }
    w.finish().unwrap_or_default()
}

/// A package of `pages` pages, page `i` on master page `M{i}` of layout `L{i}`, and `extra` more master pages and layouts no page names.
fn pages_package(pages: usize, extra: usize) -> Vec<u8> {
    use diacraft_container::zip::ArchiveWriter;
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0""#
    );
    let manifest = concat!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3">"#,
        r#"<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.graphics"/>"#,
        r#"<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>"#,
        r#"<manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/></manifest:manifest>"#
    );
    let n = pages + extra;
    let draw: String = (0..pages).map(|i| format!(r#"<draw:page draw:name="p{i}" draw:master-page-name="M{i}"/>"#)).collect();
    let content =
        format!("<office:document-content {root}><office:body><office:drawing>{draw}</office:drawing></office:body></office:document-content>");
    let layouts: String = (0..n)
        .map(|i| format!(r#"<style:page-layout style:name="L{i}"><style:page-layout-properties fo:page-width="1cm"/></style:page-layout>"#))
        .collect();
    let masters: String = (0..n).map(|i| format!(r#"<style:master-page style:name="M{i}" style:page-layout-name="L{i}"/>"#)).collect();
    let styles = format!(
        "<office:document-styles {root}><office:automatic-styles>{layouts}</office:automatic-styles><office:master-styles>{masters}</office:master-styles></office:document-styles>"
    );
    let mut w = ArchiveWriter::new();
    let parts = [
        ("mimetype", "application/vnd.oasis.opendocument.graphics", Method::Stored),
        ("content.xml", content.as_str(), Method::Deflated),
        ("styles.xml", styles.as_str(), Method::Deflated),
        ("META-INF/manifest.xml", manifest, Method::Deflated),
    ];
    for (name, data, method) in parts {
        assert!(w.add(name, data.as_bytes(), method).is_ok());
    }
    w.finish().unwrap_or_default()
}

/// The splice of one part, as the checks of the bytes made are given it: nothing but what they look at.
fn out_of(texts: Vec<PagedParas>, kid_edits: Vec<PagedAttrs>) -> PartOut {
    PartOut {
        inserted: Vec::new(),
        zero: Vec::new(),
        applied: Vec::new(),
        hrefs: Vec::new(),
        gone: HashMap::new(),
        edited: Vec::new(),
        styles: Vec::new(),
        masters_inserted: Vec::new(),
        masters_removed: Vec::new(),
        texts,
        kid_edits,
        markers: std::collections::BTreeSet::new(),
        markers_written: std::collections::BTreeSet::new(),
        markers_removed: std::collections::BTreeSet::new(),
        marker_refs: std::collections::BTreeSet::new(),
        faces: Vec::new(),
        restructured: false,
        tier2: Vec::new(),
        read_back: Vec::new(),
        glued: Vec::new(),
    }
}

/// The read-back of what a save wrote is shown to run. The paragraphs, the geometry elements and the layouts the save wrote
/// are read back in the package made, each counted; what is not as written is a refusal of the check of the bytes made, and what is, is not.
#[test]
fn the_read_back_of_the_zero_width_elements_refuses_a_paragraph_that_does_not_hold_what_was_put_in_it() {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
        r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0""#
    );
    // Paragraph 0: a bookmark in the middle; 1: a soft page break first and a field last; 2: a mark at each end.
    let content = format!(
        r#"<office:document-content {root}><office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="M0"><draw:custom-shape svg:width="1cm" svg:height="1cm"><text:p>ab<text:bookmark text:name="B"/>cd</text:p><text:p><text:soft-page-break/>ef<text:title>T</text:title></text:p><text:p><text:bookmark text:name="S"/>gh<text:bookmark text:name="E"/></text:p><draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:enhanced-path="M 0 0 L 10 10 N"/></draw:custom-shape></draw:page></office:drawing></office:body></office:document-content>"#
    );
    let styles = format!(
        r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="1cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
    );
    let bytes = package_of(&content, &styles);
    let limits = Limits::default();
    let (bookmark, soft, title) = ("<text:bookmark text:name=\"B\"/>", "<text:soft-page-break/>", "<text:title>T</text:title>");
    let (start, end) = ("<text:bookmark text:name=\"S\"/>", "<text:bookmark text:name=\"E\"/>");
    let check = |zero: Vec<paragraphs::zero::Expect>| {
        let paras = vec![(0, "abcd".to_owned()), (1, "efT".to_owned()), (2, "gh".to_owned())];
        let mut out = out_of(vec![(0, 1, paras)], Vec::new());
        out.zero = vec![(0, 1, zero)];
        let mut work = WriteWork::default();
        let r = check_made_texts(&bytes, false, &[(PartKind::Content, out)], &limits, &mut work);
        (r, work.checked_zero)
    };
    let exact =
        |index: usize, items: &[(usize, &str)]| zero::Expect::Exact { index, items: items.iter().map(|(at, s)| (*at, (*s).to_owned())).collect() };
    let edges = |index: usize, start: &[&str], end: &[&str]| paragraphs::zero::Expect::Edges {
        index,
        start: start.iter().map(|s| (*s).to_owned()).collect(),
        end: end.iter().map(|s| (*s).to_owned()).collect(),
    };
    // What is there is accepted, and each paragraph checked is counted.
    let (r, n) = check(vec![exact(0, &[(2, bookmark)]), exact(1, &[(0, soft), (2, title)]), edges(2, &[start], &[end])]);
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(n, 3, "each paragraph that took an element was read back");
    // An element at another offset, another bytes, one missing, one more than was put in: each refused.
    for (what, zero) in [
        ("another offset", exact(0, &[(1, bookmark)])),
        ("other bytes", exact(0, &[(2, "<text:bookmark text:name=\"X\"/>")])),
        ("one missing", exact(1, &[(0, soft)])),
        ("one more", exact(0, &[(2, bookmark), (3, soft)])),
        ("none where one is", exact(0, &[])),
        ("the order", exact(1, &[(2, title), (0, soft)])),
        ("a start that is not at the start", edges(2, &[end], &[])),
        ("an end that is not at the end", edges(2, &[], &[start])),
        ("a start that is not there", edges(0, &[bookmark], &[])),
        ("more at the end than there are", edges(2, &[], &[end, end])),
        ("a paragraph that is not there", exact(7, &[])),
    ] {
        let (r, _) = check(vec![zero]);
        let words = why(r);
        assert!(words.contains("zero-width elements") || words.contains("took a zero-width element is not in the part"), "{what}: {words}");
    }
}

#[test]
fn the_read_back_of_the_paragraphs_the_geometry_and_the_page_edits_runs_and_refuses_what_is_not_as_written() {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
        r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0""#
    );
    let content = format!(
        r#"<office:document-content {root}><office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="M0"><draw:custom-shape svg:width="1cm" svg:height="1cm"><text:p>hello</text:p><draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:enhanced-path="M 0 0 L 10 10 N"/></draw:custom-shape></draw:page></office:drawing></office:body></office:document-content>"#
    );
    let styles = format!(
        r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="1cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
    );
    let bytes = package_of(&content, &styles);
    let limits = Limits::default();
    read_back::the_paragraphs_read_back(&bytes, &limits);
    read_back::the_geometry_element_attributes_are_read_back(&bytes, &limits);
    let width = read_back::the_page_edits_are_read_back(&styles, &content, &limits);
    read_back::a_master_page_that_should_be_gone_and_is_not_is_refused(&styles, &content, &limits, &width);
    let steps = read_back::a_page_the_save_added_is_checked(&styles, &content, &limits);
    read_back::a_cap_one_under_the_steps_refuses(&styles, &content, &limits, steps);
}

fn bytes_for_pages(styles: &str, content: &str) -> Vec<u8> {
    package_of(content, styles)
}

#[test]
fn the_check_of_the_page_edits_is_one_look_in_an_index_of_the_master_pages_and_the_layouts_for_each_plan_and_is_charged() {
    // No plan walks every master page and every layout uncharged. The steps are two for each plan, and the same
    // whether the part holds 10 more master pages and layouts or 2,000.
    let limits = Limits::default();
    let mut steps = Vec::new();
    for extra in [10usize, 2_000] {
        let bytes = pages_package(50, extra);
        let plans = crate::write::splice::styles::pages::PagesPlan {
            plans: (0..50)
                .map(|i| crate::write::splice::styles::pages::PagePlan {
                    scan_page: Some(i),
                    made_page: i,
                    master: format!("M{i}"),
                    layout: format!("L{i}"),
                    split: None,
                    ops: Vec::new(),
                })
                .collect(),
            ..Default::default()
        };
        let mut work = WriteWork::default();
        assert!(check_pages(&bytes, false, &plans, &limits, &mut work).is_ok(), "{extra}");
        steps.push(work.scope_steps);
    }
    assert!(steps[0] >= 100, "two looks for each of 50 plans are steps: {steps:?}");
    assert_eq!(steps[0], steps[1], "the cost follows the plans and not the master pages: {steps:?}");
    // A cap under the count refuses.
    let bytes = pages_package(50, 0);
    let plans = crate::write::splice::styles::pages::PagesPlan {
        plans: (0..50)
            .map(|i| crate::write::splice::styles::pages::PagePlan {
                scan_page: Some(i),
                made_page: i,
                master: format!("M{i}"),
                layout: format!("L{i}"),
                split: None,
                ops: Vec::new(),
            })
            .collect(),
        ..Default::default()
    };
    let mut work = WriteWork { step_cap: 60, ..WriteWork::default() };
    assert!(limit(check_pages(&bytes, false, &plans, &limits, &mut work)).is_some_and(|(what, max)| what.contains("steps") && max == 60));
    // A plan whose master page is missing, or is there twice, is refused.
    let mut wrong = plans.clone();
    wrong.plans[0].master = "nowhere".to_owned();
    assert!(why(check_pages(&bytes, false, &wrong, &limits, &mut WriteWork::default())).contains("master"));
}

#[test]
fn master_pages_are_moved_on_by_the_copies_before_them_with_a_search_and_not_a_count_for_each_page() {
    let page = |k| PageShapes::new(PageSource::MasterPage(k));
    let moved = |k, inserted: &[usize]| match shifted(page(k), inserted, &[]).source {
        PageSource::MasterPage(n) => n,
        PageSource::Page(n) => n,
    };
    // A copy after master page 1 moves those after it, and two copies after it move them by two; those up to it stay.
    assert_eq!((moved(0, &[1]), moved(1, &[1]), moved(2, &[1]), moved(5, &[1, 1])), (0, 1, 3, 7));
    assert_eq!(shifted(PageShapes::new(PageSource::Page(4)), &[0], &[0]).source, PageSource::Page(4), "a page of the drawing stays");
    // A master page taken out moves those after it back by one, and a copy after one and a removal before it cancel.
    let after = |k, inserted: &[usize], removed: &[usize]| match shifted(page(k), inserted, removed).source {
        PageSource::MasterPage(n) | PageSource::Page(n) => n,
    };
    assert_eq!((after(0, &[], &[1]), after(1, &[], &[1]), after(2, &[], &[1]), after(5, &[], &[1, 3])), (0, 1, 1, 3));
    assert_eq!(after(4, &[1], &[0]), 4, "one more and one less");
    // 100,000 master pages and 50,000 copies; a count of the copies for each page is 5 * 10^9 steps, a search is
    // under a million.
    let inserted: Vec<usize> = (0..50_000).map(|i| i * 2).collect();
    let total: usize = (0..100_000).map(|k| moved(k, &inserted)).sum();
    assert!(total > 0, "100,000 pages are moved");
    // The same answers as a count, over a range.
    for k in 0..200 {
        assert_eq!(moved(k, &inserted[..20]), k + inserted[..20].iter().filter(|m| **m < k).count());
    }
}

#[test]
fn the_check_of_the_styles_made_is_one_look_in_an_index_of_the_definitions_for_each_style_and_is_charged() {
    // A walk of every definition for each style made was quadratic in them and charged no step. Chained sizes of
    // the same shape: the steps the check takes are the styles it looks up, one each, at 500, 2,000 and 8,000 (a ratio of 4, not 16).
    let limits = Limits::default();
    let mut steps = Vec::new();
    for n in [500usize, 2_000, 8_000] {
        let (part, made) = made_styles(n);
        let mut work = WriteWork::default();
        assert!(check_styles(part.as_bytes(), &made, &[], PartKind::Content, &limits, &mut work).is_ok(), "{n}");
        steps.push(work.scope_steps);
        // One step for each style made, and the few the root's declarations take.
        assert!((n as u64..n as u64 + 16).contains(&work.scope_steps), "{n} styles: {} steps", work.scope_steps);
    }
    assert!(steps[1] <= steps[0] * 4 + 16 && steps[2] <= steps[1] * 4 + 16, "{steps:?}");
    // The look is held to the cap of steps: a cap under the count refuses, and nothing is left unchecked.
    let (part, made) = made_styles(100);
    let mut work = WriteWork { step_cap: 50, ..WriteWork::default() };
    assert!(
        limit(check_styles(part.as_bytes(), &made, &[], PartKind::Content, &limits, &mut work))
            .is_some_and(|(what, max)| what.contains("steps") && max == 50)
    );
    // Styles that were written with no attribute are one look each and nothing else: the look is a step each against the cap, and it stops where the cap is
    // passed.
    let (part, mut made) = made_styles(100);
    for style in &mut made {
        style.attrs.clear();
    }
    let mut work = WriteWork { step_cap: 50, ..WriteWork::default() };
    assert!(
        limit(check_styles(part.as_bytes(), &made, &[], PartKind::Content, &limits, &mut work))
            .is_some_and(|(what, max)| what.contains("steps") && max == 50)
    );
    assert!(work.scope_steps <= 60, "{} steps taken for a cap of 50", work.scope_steps);
    // A style that is missing, one that is there twice and one of another family are each refused.
    let (part, mut made) = made_styles(3);
    made.push(styling::styles::Written { name: "gr9".to_owned(), family: Fam::Graphic, attrs: Vec::new(), prop: 0 });
    assert!(why(check_styles(part.as_bytes(), &made, &[], PartKind::Content, &limits, &mut WriteWork::default())).contains("not there once"));
    let twice = part.replace("gr3", "gr2");
    let (_, made) = made_styles(3);
    assert!(why(check_styles(twice.as_bytes(), &made, &[], PartKind::Content, &limits, &mut WriteWork::default())).contains("not there once"));
    let mut other = made_styles(3).1;
    other[0].family = Fam::Paragraph;
    assert!(why(check_styles(part.as_bytes(), &other, &[], PartKind::Content, &limits, &mut WriteWork::default())).contains("another family"));
}

/// A part that declares `n` font faces `F1` to `Fn` of the families `Family 1` to `Family n`, and the faces a save declared in it.
fn declared_faces(n: usize) -> (String, Vec<(String, String)>) {
    let decls: String = (1..=n).map(|k| format!(r#"<style:font-face style:name="F{k}" svg:font-family="'Family {k}'"/>"#)).collect();
    let part = format!(
        r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"><office:font-face-decls>{decls}</office:font-face-decls><office:automatic-styles/><office:body><office:drawing><draw:page/></office:drawing></office:body></office:document-content>"#
    );
    (part, (1..=n).map(|k| (format!("F{k}"), format!("Family {k}"))).collect())
}

#[test]
fn the_check_of_the_faces_made_looks_for_each_once_for_its_family_and_is_held_to_the_step_cap() {
    let limits = Limits::default();
    let check =
        |part: &str, faces: &[(String, String)], work: &mut WriteWork| check_styles(part.as_bytes(), &[], faces, PartKind::Content, &limits, work);
    let (part, faces) = declared_faces(50);
    let mut work = WriteWork::default();
    assert!(check(&part, &faces, &mut work).is_ok());
    // A step for each face looked for, and the few the root's declarations take.
    assert!((50..66).contains(&work.scope_steps), "{} steps for 50 faces", work.scope_steps);
    // A face declared for another family, one that is not there, and one that is there twice are each refused.
    let mut other = faces.clone();
    other[3].1 = "Family 9".to_owned();
    assert!(why(check(&part, &other, &mut WriteWork::default())).contains("font face the save declared"));
    let mut missing = faces.clone();
    missing.push(("Nowhere".to_owned(), "Nowhere".to_owned()));
    assert!(why(check(&part, &missing, &mut WriteWork::default())).contains("font face the save declared"));
    let twice = part.replace(r#"style:name="F2""#, r#"style:name="F1""#);
    assert!(why(check(&twice, &faces, &mut WriteWork::default())).contains("font face the save declared"));
    // The look is a step each against the cap, and it stops where the cap is passed: it does not go on through the rest of the faces.
    let mut work = WriteWork { step_cap: 10, ..WriteWork::default() };
    assert!(limit(check(&part, &faces, &mut work)).is_some_and(|(what, max)| what.contains("steps") && max == 10));
    assert!(work.scope_steps <= 12, "{} steps taken for a cap of 10", work.scope_steps);
}

#[test]
fn a_package_of_more_than_the_most_the_read_back_reads_is_not_read_again_and_one_of_that_many_is() {
    let limits = Limits::default();
    let mut out = out_of(Vec::new(), Vec::new());
    out.restructured = true;
    out.read_back = vec![ReadBack { page_at: 0, ordinal: 0, paragraphs: 1, written: Vec::new() }];
    let outs = [(PartKind::Content, out)];
    // One byte over the most: the checks of the scan of the part stand for it, and nothing is read.
    let mut work = WriteWork::default();
    assert!(check_read_back(&mut MadeFile::of(&vec![0u8; MOST_READ_BACK + 1]), &outs, &limits, &mut work).is_ok());
    assert_eq!(work.read_back_bytes, 0);
    // The most itself is read (here: bytes of no package, which the read refuses), and charged.
    let mut work = WriteWork::default();
    assert!(why(check_read_back(&mut MadeFile::of(&vec![0u8; MOST_READ_BACK]), &outs, &limits, &mut work)).contains("does not read again"));
    assert_eq!(work.read_back_bytes, MOST_READ_BACK as u64);
}

/// The check of tier 2 reads the file made again when it is of the most the read back reads, and leaves one byte more unchecked.
#[test]
fn a_package_of_more_than_the_most_the_read_back_reads_is_not_checked_for_tier_2_and_one_of_that_many_is() {
    let limits = Limits::default();
    let mut out = out_of(Vec::new(), Vec::new());
    out.tier2 = vec![(0, 0, Arc::new(crate::ext::payload::Tier2::default()))];
    let outs = [(PartKind::Content, out)];
    let mut work = WriteWork::default();
    assert!(check_tier2(&mut MadeFile::of(&vec![0u8; MOST_READ_BACK + 1]), &outs, &limits, &mut work).is_ok());
    assert_eq!(work.read_back_bytes, 0);
    let mut work = WriteWork::default();
    assert!(why(check_tier2(&mut MadeFile::of(&vec![0u8; MOST_READ_BACK]), &outs, &limits, &mut work)).contains("does not read again"));
    assert_eq!(work.read_back_bytes, MOST_READ_BACK as u64);
}

/// The check of tier 2 refuses a shape whose `ID` is written twice: the second shape that holds an `ID` is read as a copy of the
/// first, with none of its own data, whatever the edit wrote. The check of the `ID` by itself: what is carried holds nothing but the `ID` (no cell, so that the
/// comparison of the cells cannot be what refuses it).
#[test]
fn an_id_written_twice_is_refused_by_the_check_of_tier_2_and_the_same_file_with_the_ids_told_apart_is_not() {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
        r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" "#,
        r#"xmlns:diacraft="urn:app.diacraft:extension""#
    );
    let package = |second_id: u32| {
        let style = |name: &str, id: u32| {
            format!(
                r#"<style:style style:name="{name}" style:family="graphic"><style:graphic-properties diacraft:version="1" diacraft:id="{id}"/></style:style>"#
            )
        };
        let shape = |name: &str, style: &str| {
            format!(
                r#"<draw:custom-shape draw:name="{name}" draw:style-name="{style}" svg:width="1cm" svg:height="1cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:enhanced-path="M 0 0 L 10 10 N"/></draw:custom-shape>"#
            )
        };
        let content = format!(
            r#"<office:document-content {root}><office:automatic-styles>{}{}</office:automatic-styles><office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="M0">{}{}</draw:page></office:drawing></office:body></office:document-content>"#,
            style("gr1", 5),
            style("gr2", second_id),
            shape("a", "gr1"),
            shape("b", "gr2")
        );
        let styles = format!(
            r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="1cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
        );
        package_of(&content, &styles)
    };
    let limits = Limits::default();
    // The second shape is element 2; its tier 2 holds the `ID` 7 and nothing else.
    let outs = || {
        let mut out = out_of(Vec::new(), Vec::new());
        out.tier2 = vec![(0, 2, Arc::new(crate::ext::payload::Tier2 { id: Some(7), ..crate::ext::payload::Tier2::default() }))];
        [(PartKind::Content, out)]
    };
    // `ID` 7 on the second style: it is read with it, and the check passes.
    assert!(check_tier2(&mut MadeFile::of(&package(7)), &outs(), &limits, &mut WriteWork::default()).is_ok());
    // `ID` 5 on both: the second is a copy, numbered by the reader, and not read with the `ID` that was written.
    assert!(why(check_tier2(&mut MadeFile::of(&package(5)), &outs(), &limits, &mut WriteWork::default())).contains("another ID"));
}

/// The read-back through the reader, each check by itself: the number of paragraphs the shape reads as is the
/// model's, and each paragraph the save wrote reads as the text the model has. Deleting either check leaves the rest of the suite passing, since the scan
/// of the part made refuses the same faults first.
#[test]
fn the_read_back_through_the_reader_refuses_a_count_of_paragraphs_and_a_text_that_are_not_the_models() {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
        r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0""#
    );
    let content = format!(
        r#"<office:document-content {root}><office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="M0"><draw:custom-shape svg:width="1cm" svg:height="1cm"><text:p>one</text:p><text:p>two</text:p><draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:enhanced-path="M 0 0 L 10 10 N"/></draw:custom-shape></draw:page></office:drawing></office:body></office:document-content>"#
    );
    let styles = format!(
        r#"<office:document-styles {root}><office:automatic-styles><style:page-layout style:name="L0"><style:page-layout-properties fo:page-width="1cm"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="M0" style:page-layout-name="L0"/></office:master-styles></office:document-styles>"#
    );
    let bytes = package_of(&content, &styles);
    let limits = Limits::default();
    let outs = |paragraphs: usize, written: Vec<(usize, String)>| {
        let mut out = out_of(Vec::new(), Vec::new());
        out.restructured = true;
        out.read_back = vec![ReadBack { page_at: 0, ordinal: 1, paragraphs, written }];
        [(PartKind::Content, out)]
    };
    let check = |paragraphs, written| check_read_back(&mut MadeFile::of(&bytes), &outs(paragraphs, written), &limits, &mut WriteWork::default());
    // The paragraphs the model has are the two the file reads as, and the ones written read as they are.
    assert!(check(2, vec![(0, "one".to_owned()), (1, "two".to_owned())]).is_ok());
    assert!(check(2, Vec::new()).is_ok());
    // Another number of paragraphs, either way.
    assert!(why(check(3, Vec::new())).contains("another number of paragraphs"));
    assert!(why(check(1, Vec::new())).contains("another number of paragraphs"));
    // Another text, or a paragraph the shape does not have.
    assert!(why(check(2, vec![(1, "twp".to_owned())])).contains("another text"));
    assert!(why(check(2, vec![(0, "two".to_owned())])).contains("another text"));
    assert!(why(check(2, vec![(5, String::new())])).contains("another text"));
}

#[test]
fn the_read_of_the_file_again_is_held_to_what_the_models_leave_of_the_memory_a_save_may_hold() {
    // A cost of 1,000 items of 64 bytes (54 before) and a tree and parts of 10,000 bytes: the model weighs 64,000, a read holds 10,000 beside it,
    // and a save needs the model twice and that: 138,000.
    let cost = ReadCost { items: 1_000, media_bytes: 0, tree_nodes: 40, inflated_bytes: 1_600, ..ReadCost::default() };
    assert_eq!((cost.model_bytes(), cost.transient_bytes(), cost.save_bytes()), (64_000, 10_000, 138_000));
    let memory = |max_write_memory: u64| Limits { max_write_memory, ..Limits::default() };
    // At the estimate the save is let be, one byte under it refused, with the cap in the words; and nothing is lowered for a cost of nothing.
    let none = Beside::default();
    assert!(check_memory(&cost, &none, &memory(138_000)).is_ok());
    assert_eq!(
        limit(check_memory(&cost, &none, &memory(137_999))),
        Some(("bytes of memory a save holds (the model and the file read again beside it)", 137_999))
    );
    assert_eq!(
        limit(save_limits(&memory(137_999), &cost, &none).map(|_| ())),
        Some(("bytes of memory a save holds (the model and the file read again beside it)", 137_999))
    );
    assert!(check_memory(&ReadCost::default(), &none, &memory(0)).is_ok());
    // The items the read may take are what is left of the memory once the model and the read's own parts are taken from it, in items: here
    // (200,000 - 64,000 - 10,000) / 64, and never more than the caller's own cap.
    let lowered = save_limits(&memory(200_000), &cost, &none).map(|l| l.max_items);
    assert_eq!(lowered.as_ref().ok(), Some(&((200_000 - 64_000 - 10_000) / 64)));
    let capped = Limits { max_write_memory: 200_000, max_items: 100, ..Limits::default() };
    assert_eq!(save_limits(&capped, &cost, &none).map(|l| l.max_items).ok(), Some(100), "a cap the caller lowered is kept");
    // Everything else the caller set is kept.
    let others = Limits { max_write_memory: 200_000, max_shapes: 77, max_write_steps: 5, ..Limits::default() };
    assert_eq!(save_limits(&others, &cost, &none).map(|l| (l.max_shapes, l.max_write_steps, l.max_write_memory)).ok(), Some((77, 5, 200_000)));
}

#[test]
fn a_refusal_of_the_items_a_save_lowered_is_the_saves_memory_and_any_other_is_the_readers() {
    let (kept, lowered) = (Limits::default(), Limits { max_items: 10, ..Limits::default() });
    let items = || OdgError::Limit { kind: LimitKind::Items, max: 10 };
    assert!(matches!(baseline_error(items(), &lowered, &kept), WriteError::Limit { .. }), "the items cap was lowered by the save");
    assert!(matches!(baseline_error(items(), &kept, &kept), WriteError::Original(_)), "the caller's own cap, not lowered");
    assert!(matches!(baseline_error(OdgError::Limit { kind: LimitKind::Cells, max: 1 }, &lowered, &kept), WriteError::Original(_)));
    assert!(matches!(baseline_error(OdgError::EncryptedPackage, &lowered, &kept), WriteError::Original(_)));
}

#[test]
fn the_words_a_harness_compares_are_each_their_own() {
    let notes = [
        (SaveNote::SignatureStale, "signature_stale"),
        (SaveNote::ShearDropped { page: 0, shape: 2 }, "shear_dropped"),
        (SaveNote::RouteNotWritten { page: 0, shape: 2 }, "route_not_written"),
        (SaveNote::MetaNotUpdated, "meta_not_updated"),
        (SaveNote::NewShapeUnwritten { page: 0, shape: 4, attributes: 2, elements: 1, data: true, foreign: true }, "new_shape_unwritten"),
        (SaveNote::FieldWritten { page: 0, shape: 3, element: "author-name" }, "field_written"),
        (SaveNote::RouteDroppedForVersion { page: 2, shape: 7 }, "route_dropped_for_version"),
    ];
    for (note, word) in &notes {
        assert_eq!(note.class(), *word);
        assert!(note.to_string().len() > 20, "{word}: {note}");
    }
    assert!(notes[1].0.to_string().contains("shape 2 on page 1"), "the numbers are in the words");
    assert!(notes[2].0.to_string().contains("connector 2 on page 1"));
    let dropped = notes[6].0.to_string();
    for said in ["connector 7 on page 3", "ODF 1.0 or 1.1", "no version", "ends", "path and skew"] {
        assert!(dropped.contains(said), "{said}: {dropped}");
    }
    let field = notes[5].0.to_string();
    for said in ["text:author-name", "shape 3 on page 1", "plain text"] {
        assert!(field.contains(said), "{said}: {field}");
    }
    let unwritten = notes[4].0.to_string();
    for said in ["shape 4 on page 1", "2 attributes", "1 element", "shape data", "foreign"] {
        assert!(unwritten.contains(said), "{said}: {unwritten}");
    }
    let one = SaveNote::NewShapeUnwritten { page: 0, shape: 9, attributes: 1, elements: 0, data: false, foreign: false }.to_string();
    assert!(one.contains("1 attribute") && !one.contains("attributes") && !one.contains("element") && !one.contains("data"), "{one}");
    // What a shape does not hold is not in the words, each kind by itself.
    let elements = SaveNote::NewShapeUnwritten { page: 0, shape: 9, attributes: 0, elements: 2, data: false, foreign: false }.to_string();
    assert!(elements.contains("2 elements") && !elements.contains("attribute") && !elements.contains("data"), "{elements}");
    let data = SaveNote::NewShapeUnwritten { page: 0, shape: 9, attributes: 0, elements: 0, data: true, foreign: false }.to_string();
    assert!(data.contains("shape data") && !data.contains("foreign") && !data.contains("attribute") && !data.contains("element"), "{data}");
    let foreign = SaveNote::NewShapeUnwritten { page: 0, shape: 9, attributes: 0, elements: 0, data: false, foreign: true }.to_string();
    assert!(foreign.contains("foreign data") && !foreign.contains("shape data") && !foreign.contains("attribute"), "{foreign}");
    let errors = [
        (WriteError::Unsupported("a thing"), "write_unsupported", "a thing"),
        (WriteError::Mismatch("a mismatch"), "write_mismatch", "a mismatch"),
        (WriteError::Limit { what: "bytes", max: 7 }, "write_limit", "more than 7 bytes"),
        (WriteError::Thumbnail("a picture"), "write_thumbnail", "a picture"),
        (WriteError::SelfCheck("why".to_owned()), "write_self_check", "why"),
        (WriteError::Package(ContainerError::TooManyParts { limit: 3 }), "too_many_parts", "the file cannot be made"),
    ];
    for (error, word, said) in &errors {
        assert_eq!(error.class(), *word);
        assert!(error.to_string().contains(said), "{word}: {error}");
    }
    let written =
        Written { bytes: vec![0; 5], index: ShapeIndex::default(), notes: vec![SaveNote::SignatureStale], edited: true, work: WriteWork::default() };
    let shown = format!("{written:?}");
    assert!(shown.contains("Written") && shown.contains("bytes: 5") && shown.contains("SignatureStale") && shown.contains("edited: true"), "{shown}");
}

/// A package of one page that holds `body`, made by the container's writer.
fn package(body: &str) -> Vec<u8> {
    package_with(body, true)
}

/// As [`package`], with `styles.xml` left out when `styles_part` is false.
fn package_with(body: &str, styles_part: bool) -> Vec<u8> {
    package_bound(body, styles_part, markup::scan::SVG_URI)
}

/// As [`package_with`], with the prefix `svg` bound to `svg_uri`.
fn package_bound(body: &str, styles_part: bool, svg_uri: &str) -> Vec<u8> {
    use diacraft_container::zip::ArchiveWriter;
    let root = format!(
        concat!(
            r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
            r#"xmlns:svg="{}" office:version="1.3""#
        ),
        svg_uri
    );
    let content = format!(
        "<?xml version=\"1.0\"?><office:document-content {root}><office:body><office:drawing><draw:page draw:name=\"p\" draw:master-page-name=\"Default\">{body}</draw:page></office:drawing></office:body></office:document-content>"
    );
    let styles = format!(
        "<?xml version=\"1.0\"?><office:document-styles {root}><office:automatic-styles><style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/></office:master-styles></office:document-styles>"
    );
    let manifest = concat!(
        r#"<?xml version="1.0"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3">"#,
        r#"<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.graphics"/>"#,
        r#"<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>"#,
        r#"<manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml"/></manifest:manifest>"#
    );
    let mut w = ArchiveWriter::new();
    let parts = [("mimetype", "application/vnd.oasis.opendocument.graphics", Method::Stored), ("content.xml", content.as_str(), Method::Deflated)];
    for (name, data, method) in parts {
        assert!(w.add(name, data.as_bytes(), method).is_ok());
    }
    if styles_part {
        assert!(w.add("styles.xml", styles.as_bytes(), Method::Deflated).is_ok());
    }
    assert!(w.add("META-INF/manifest.xml", manifest.as_bytes(), Method::Deflated).is_ok());
    w.finish().unwrap_or_default()
}

#[test]
fn the_bytes_just_made_are_checked_against_the_index_one_difference_at_a_time() {
    let limits = Limits::default();
    let bytes = package(r#"<draw:rect svg:width="1cm" svg:height="1cm"/><draw:rect svg:width="2cm" svg:height="1cm"/><ex:n xmlns:ex="urn:x"/>"#);
    let Ok((_, report)) = read(&bytes, &limits) else { panic!("the package did not read") };
    let Some(page) = report.index.page(0) else { panic!("no page") };
    assert!(
        self_check(&bytes, false, &report.index, &[], &limits, &mut WriteWork::default()).is_ok(),
        "the index of the file's own read agrees with it"
    );
    let ordinals = page.ordinal_map().clone();
    assert_eq!(ordinals.len(), 2);
    let mut fewer = ordinals.clone();
    fewer.retain(|id, _| *id == 1);
    let mut more_kept = page.kept().to_vec();
    more_kept.push(99);
    let pages = |p: PageShapes| ShapeIndex::from_pages(vec![p], ReadCost::default());
    let variants = [
        ("one shape fewer modelled", pages(PageShapes::from_parts(page.source, fewer, page.kept().to_vec(), page.elements(), page.high_water()))),
        (
            "another number of elements",
            pages(PageShapes::from_parts(page.source, ordinals.clone(), page.kept().to_vec(), page.elements() + 1, page.high_water())),
        ),
        ("another number of kept elements", pages(PageShapes::from_parts(page.source, ordinals, more_kept, page.elements(), page.high_water()))),
        ("another number of pages", ShapeIndex::default()),
    ];
    for (what, index) in variants {
        assert!(matches!(self_check(&bytes, false, &index, &[], &limits, &mut WriteWork::default()), Err(WriteError::SelfCheck(_))), "{what}");
    }
    // Bytes that do not read are refused, with the reader's class in the words.
    let Err(WriteError::SelfCheck(why)) = self_check(b"not a package", false, &report.index, &[], &limits, &mut WriteWork::default()) else {
        panic!("bytes that do not read were accepted")
    };
    assert!(why.contains("not_zip"), "{why}");
}

/// A `content.xml` of one page holding `body`, with `s2` and `w3` bound to the SVG namespaces (ODF's own and the W3C's, which the reader reads
/// as one).
fn content_part(body: &str) -> String {
    format!(
        concat!(
            r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:s2="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:w3="http://www.w3.org/2000/svg" xmlns:w4="http://www.w3.org/2000/svg">"#,
            r#"<office:body><office:drawing><draw:page>{}</draw:page></office:drawing></office:body></office:document-content>"#
        ),
        body
    )
}

/// The check of the tags written on, for attributes `(element ordinal, namespace, name)` of the first page of a part holding `body`.
fn checked(body: &str, written: &[(u32, Ns, &'static str)]) -> Result<(), WriteError> {
    let part = content_part(body);
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let Ok(mut scan) = scan_part(part.as_bytes(), PartKind::Content, &limits, &mut work) else { panic!("the part did not scan") };
    let tags: Vec<EditedTag> =
        written.iter().map(|(ordinal, ns, local)| EditedTag { kind: PartKind::Content, page: 0, ordinal: *ordinal, ns: *ns, local }).collect();
    check_edited_tags(part.as_bytes(), &mut scan, &tags, &limits, &mut work)
}

/// The words of a refusal of the check.
fn why(r: Result<(), WriteError>) -> String {
    match r {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("expected a refusal of the check, got {other:?}"),
    }
}

#[test]
fn the_tags_a_save_wrote_on_are_read_back_for_repeated_names_and_for_values_the_reader_refuses() {
    let (x, y) = ((1, Ns::Svg, "x"), (1, Ns::Svg, "y"));
    // What is well made: every attribute written is there, once, and read; a reference in the value is resolved first.
    assert!(checked(r#"<draw:rect svg:x="1cm" svg:y="2cm"/>"#, &[x, y]).is_ok());
    assert!(checked(r#"<draw:rect svg:x="1&#99;m"/>"#, &[x]).is_ok(), "the value is read as the reader reads it, references resolved");
    // An attribute in no namespace is another from one in the SVG's, and a declaration is no attribute.
    assert!(checked(r#"<draw:rect svg:x="1cm" x="oops" xmlns:q="urn:q"/>"#, &[x]).is_ok());
    assert!(checked(r#"<draw:rect svg:x="1cm" x="oops" xmlns:x="urn:q" xmlns="urn:d"/>"#, &[x]).is_ok(), "`xmlns:x` is not the attribute `x`");
    // Names of the file's own that read alike are the file's: two prefixes bound to nothing both read as no namespace (the fuzz target found a
    // file of them, and a check that looked for every name twice refused its save), and a name the save did not write is not looked for twice.
    assert!(checked(r#"<draw:rect qvg:x="1cm" ssvg:x="1cm" svg:y="1cm"/>"#, &[y]).is_ok(), "two prefixes bound to nothing");
    assert!(checked(r#"<draw:rect svg:x="1cm" s2:x="2cm" svg:y="1cm"/>"#, &[y]).is_ok(), "a repeat the save did not write");
    // A name twice: by the same name, and by two prefixes of one namespace URI.
    for (what, tag) in [
        ("the same name", r#"<draw:rect svg:x="1cm" svg:x="2cm"/>"#),
        ("two prefixes of one namespace", r#"<draw:rect svg:x="1cm" s2:x="2cm"/>"#),
        ("two prefixes of the W3C's namespace", r#"<draw:rect w3:x="1cm" w4:x="2cm" svg:y="1cm"/>"#),
    ] {
        assert!(why(checked(tag, &[x])).contains("twice"), "{what}");
    }
    // `svg:x` and an `x` in the W3C's SVG namespace are two names in two URIs, though the reader folds them into one: no repeat. Both
    // are read back, so one the reader refuses is found.
    assert!(checked(r#"<draw:rect svg:x="1cm" w3:x="2cm"/>"#, &[x]).is_ok(), "ODF's own and the W3C's");
    assert!(checked(r#"<draw:rect w3:x="2cm" svg:x="1cm"/>"#, &[x]).is_ok(), "the other way round");
    assert!(why(checked(r#"<draw:rect svg:x="1cm" w3:x="wide"/>"#, &[x])).contains("does not read what the save wrote as x"));
    // A value the reader refuses: a length without its unit, a transform that is not closed, an integer that is not one.
    assert!(why(checked(r#"<draw:rect svg:x="wide"/>"#, &[x])).contains("does not read what the save wrote as x"));
    assert!(why(checked(r#"<draw:rect draw:transform="rotate(0.5"/>"#, &[(1, Ns::Draw, "transform")])).contains("transform"));
    assert!(why(checked(r#"<draw:rect draw:z-index="1.5"/>"#, &[(1, Ns::Draw, "z-index")])).contains("z-index"));
    // One bad attribute among several written on a tag is found, and so is one that is not there.
    assert!(why(checked(r#"<draw:rect svg:x="1cm" svg:y="soon"/>"#, &[x, y])).contains("as y"));
    assert!(why(checked(r#"<draw:rect svg:x="1cm"/>"#, &[x, y])).contains("not on its tag"));
    // Only the elements written on are read back, and each by its own ordinal: the second is bad and the first is the one named.
    let two = r#"<draw:rect svg:x="1cm"/><draw:rect svg:x="bad"/>"#;
    assert!(checked(two, &[x]).is_ok());
    assert!(why(checked(two, &[x, (2, Ns::Svg, "x")])).contains("as x"));
    assert!(why(checked(two, &[(3, Ns::Svg, "x")])).contains("not in the part"));
    assert!(why(checked(two, &[(0, Ns::Svg, "x")])).contains("not in the part"));
}

#[test]
fn the_check_of_the_bytes_made_reads_the_tags_by_the_part_they_are_in() {
    let limits = Limits::default();
    let bytes = package(r#"<draw:rect svg:width="1cm" svg:height="1cm"/>"#);
    let Ok((_, report)) = read(&bytes, &limits) else { panic!("the package did not read") };
    let tag = |kind, ordinal, local| EditedTag { kind, page: 0, ordinal, ns: Ns::Svg, local };
    let run = |tags: &[EditedTag]| self_check(&bytes, false, &report.index, tags, &limits, &mut WriteWork::default());
    assert!(run(&[tag(PartKind::Content, 1, "width"), tag(PartKind::Content, 1, "height")]).is_ok());
    assert!(why(run(&[tag(PartKind::Content, 1, "x")])).contains("not on its tag"), "an attribute the element does not have");
    // A tag in `styles.xml` is looked for there: its master page holds no shape element.
    assert!(why(run(&[tag(PartKind::Styles, 1, "width")])).contains("not in the part"));
}

#[test]
fn an_edit_that_writes_a_value_the_reader_refuses_or_a_name_twice_is_not_kept() {
    // The faults injected through `crate::fault`: the same save is made without one, and with each it is refused by the check of the bytes made, in
    // words that say which (and not by the scan of tags, which sees neither).
    use diacraft_doc::Value;
    let limits = Limits::default();
    let bytes = package(
        r#"<draw:rect draw:name="a" svg:x="1cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/><draw:rect svg:x="3cm" svg:y="3cm" svg:width="1cm" svg:height="1cm"/>"#,
    );
    let Ok((mut doc, report)) = read(&bytes, &limits) else { panic!("the package did not read") };
    {
        let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
        let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        let Some(cell) = sheet.cells.get_mut("PinX") else { panic!("no PinX") };
        let before = cell.value.as_ref().and_then(Value::number).unwrap_or(0.0);
        cell.value = Value::from_number(before + 0.5);
    }
    let save = |fault: crate::fault::Fault| {
        crate::fault::arm_fault(fault);
        let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
        crate::fault::arm_fault(crate::fault::Fault::Off);
        saved
    };
    assert!(save(crate::fault::Fault::Off).is_ok_and(|w| w.edited), "the move is saved when nothing is wrong");
    let unreadable = save(crate::fault::Fault::Unreadable);
    assert!(why(unreadable.map(|_| ())).contains("the reader does not read what the save wrote as"), "a value the reader refuses");
    let repeated = save(crate::fault::Fault::Repeated);
    assert!(why(repeated.map(|_| ())).contains("twice"), "an attribute written twice");
}

/// The check of the bytes made saw neither a tag that declares a prefix twice (it skips `xmlns` attributes) nor any tag the save wrote nothing on by name.
/// A shape of a file that binds `svg` to the W3C namespace is moved, and its `svg:x` and `svg:y` are added under `svg1`, declared on the tag; with the declaration written twice
/// (the injected fault), the save is refused in words and no file is made.
#[test]
fn a_tag_that_declares_a_prefix_twice_is_not_kept_though_it_scans() {
    use diacraft_doc::Value;
    let limits = Limits::default();
    let bytes = package_bound(r#"<draw:rect draw:name="a" svg:width="1cm" svg:height="1cm"/>"#, true, "http://www.w3.org/2000/svg");
    let Ok((mut doc, report)) = read(&bytes, &limits) else { panic!("the package did not read") };
    {
        let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
        let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        let Some(cell) = sheet.cells.get_mut("PinX") else { panic!("no PinX") };
        let before = cell.value.as_ref().and_then(Value::number).unwrap_or(0.0);
        cell.value = Value::from_number(before + 0.5);
    }
    let save = |fault: crate::fault::Fault| {
        crate::fault::arm_fault(fault);
        let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
        crate::fault::arm_fault(crate::fault::Fault::Off);
        saved
    };
    let made = save(crate::fault::Fault::Off).unwrap_or_else(|e| panic!("the move was refused: {e}"));
    assert!(made.edited);
    let content =
        crate::package::Package::read(&made.bytes, &limits).ok().and_then(|p| p.part("content.xml").map(<[u8]>::to_vec)).unwrap_or_default();
    let content = String::from_utf8(content).unwrap_or_default();
    assert_eq!(content.matches("xmlns:svg1=").count(), 1, "{content}");
    assert!(content.contains("svg1:x=") && content.contains("svg1:y="), "{content}");
    let twice = why(save(crate::fault::Fault::DeclaredTwice).map(|_| ()));
    assert!(twice.contains("content.xml") && twice.contains("declares one namespace prefix twice"), "{twice}");
}

/// The same for a flat document: the document made is looked through for a tag that declares a prefix twice, and the refusal says "the document".
#[test]
fn a_flat_document_with_a_tag_that_declares_a_prefix_twice_is_not_kept_though_it_scans() {
    use diacraft_doc::Value;
    let limits = Limits::default();
    let bytes = concat!(
        r#"<?xml version="1.0"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="http://www.w3.org/2000/svg" "#,
        r#"office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics"><office:automatic-styles><style:page-layout style:name="PM1">"#,
        r#"<style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout></office:automatic-styles>"#,
        r#"<office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles>"#,
        r#"<office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="Default"><draw:rect draw:name="a" svg:width="1cm" svg:height="1cm"/>"#,
        r#"</draw:page></office:drawing></office:body></office:document>"#
    )
    .as_bytes()
    .to_vec();
    let Ok((mut doc, report)) = read(&bytes, &limits) else { panic!("the flat document did not read") };
    {
        let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
        let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        let Some(cell) = sheet.cells.get_mut("PinX") else { panic!("no PinX") };
        let before = cell.value.as_ref().and_then(Value::number).unwrap_or(0.0);
        cell.value = Value::from_number(before + 0.5);
    }
    let save = |fault: crate::fault::Fault| {
        crate::fault::arm_fault(fault);
        let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
        crate::fault::arm_fault(crate::fault::Fault::Off);
        saved
    };
    let made = save(crate::fault::Fault::Off).unwrap_or_else(|e| panic!("the move was refused: {e}"));
    let text = String::from_utf8(made.bytes).unwrap_or_default();
    assert_eq!(text.matches("xmlns:svg1=").count(), 1, "{text}");
    assert!(text.contains("svg1:x=") && text.contains("svg1:y="), "{text}");
    let twice = why(save(crate::fault::Fault::DeclaredTwice).map(|_| ()));
    assert!(twice.contains("the document has an element") && twice.contains("declares one namespace prefix twice"), "{twice}");
}

/// A flat drawing of one rectangle with the word `one`.
fn one_word_flat() -> Vec<u8> {
    concat!(
        r#"<?xml version="1.0"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" "#,
        r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
        r#"office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics"><office:automatic-styles><style:page-layout style:name="PM1">"#,
        r#"<style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout></office:automatic-styles>"#,
        r#"<office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM1"/></office:master-styles>"#,
        r#"<office:body><office:drawing><draw:page draw:name="p" draw:master-page-name="Default">"#,
        r#"<draw:rect draw:name="a" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="1cm"><text:p>one</text:p></draw:rect>"#,
        r#"</draw:page></office:drawing></office:body></office:document>"#
    )
    .as_bytes()
    .to_vec()
}

/// The shape's words, typed again.
fn retype_words(doc: &mut Document, text: &str) {
    use diacraft_doc::{Text, TextPart};
    let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
    let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
    Arc::make_mut(shape).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
}

fn colour_words(doc: &mut Document) {
    use diacraft_doc::{Cell, CellName, Row, Section};
    let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
    let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
    let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Color"), Cell::read(Some(COLOUR), Some("#c81e1e"), None, None, &mut 1_000));
    let mut character = Section::new("Character", None);
    character.rows.push(Arc::new(row));
    sheet.sections.retain(|s| s.name.as_str() != "Character");
    sheet.sections.push(Arc::new(character));
}

/// The flat drawing after a save that colours the words and one that changes the shape's data: its rows are stamped with the formatting of the markup, so a save that types the words again makes a second pass.
fn stamped_words_flat() -> Vec<u8> {
    use diacraft_doc::{Cell, CellName};
    let limits = Limits::default();
    let bytes = one_word_flat();
    let Ok((mut doc, report)) = read(&bytes, &limits) else { panic!("the flat document did not read") };
    colour_words(&mut doc);
    let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
    let first = saved.unwrap_or_else(|e| panic!("not saved: {e}")).bytes;
    let Ok((mut doc, report)) = read(&first, &limits) else { panic!("the first save did not read") };
    let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
    let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
    let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
    sheet.cells.insert(CellName::new("Comment"), Cell::constant(diacraft_doc::Value::from_text("noted")));
    let saved = write_with(&doc, Some(&OriginalPackage { bytes: &first, index: &report.index }), &WriteOptions::default());
    saved.unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

/// The most of a save's byte counters, each held to `max_write_bytes` on its own.
fn most_bytes(work: &WriteWork) -> u64 {
    work.scan_bytes.max(work.bytes_copied).max(work.attribute_bytes).max(work.checked_name_bytes)
}

/// The checks of CodeRabbit s3-05 #10 and #12, on a save that makes a second pass to stamp the words: `save` makes it under the options given and adds what it cost to the work.
fn the_second_pass_spends_what_the_first_left(save: &dyn Fn(&WriteOptions, &mut WriteWork) -> Result<Written, WriteError>) {
    let stamped = |w: &Written| {
        // A flat drawing is one part, its bytes.
        let part = crate::package::Package::read(&w.bytes, &Limits::default()).ok().and_then(|p| p.part("content.xml").map(<[u8]>::to_vec));
        String::from_utf8_lossy(part.as_deref().unwrap_or(&w.bytes)).contains("fp-format")
    };
    // One pass: the read of what it wrote is refused, so no second pass is made.
    crate::fault::arm_refuse_next_formats(true);
    let mut one = WriteWork::default();
    let first = save(&WriteOptions::default(), &mut one).unwrap_or_else(|e| panic!("one pass: {e}"));
    assert!(!crate::fault::refuse_next_formats() && !stamped(&first), "one pass and no stamp");
    // Room for 1.8 passes of bytes: the second pass cannot be made, the first file is kept, and the two passes together stay within the cap. (Not 1.5: a save that lowers the second pass's cap by the
    // bytes of start tags the first looked at would hide the fault at that figure.)
    let cap = most_bytes(&one) + most_bytes(&one) * 4 / 5;
    let tight = WriteOptions { limits: Limits { max_write_bytes: cap, ..Limits::default() }, ..WriteOptions::default() };
    let mut work = WriteWork::default();
    let kept = save(&tight, &mut work).unwrap_or_else(|e| panic!("never a refusal: {e}"));
    assert!(!stamped(&kept), "the second pass is past the cap, so the first file is kept");
    assert!(most_bytes(&work) <= cap, "{} within {cap}", most_bytes(&work));
    assert!(
        work.steps_used() > one.steps_used() || work.scan_bytes > one.scan_bytes,
        "what the refused pass took stays counted: {} {}",
        work.steps_used(),
        work.scan_bytes
    );
    // Both passes: what the second took is added to what the first took (at least a quarter more of each counter: the model writer's first pass holds the making of its package too, which the second does not repeat).
    let mut both = WriteWork::default();
    let second = save(&WriteOptions::default(), &mut both).unwrap_or_else(|e| panic!("two passes: {e}"));
    assert!(stamped(&second), "two passes stamp the words");
    let more = |a: u64, b: u64| a >= b + b / 4;
    assert!(
        more(both.scan_bytes, one.scan_bytes) && more(both.bytes_copied, one.bytes_copied) && more(both.steps_used(), one.steps_used()),
        "two passes {} {} {} against one {} {} {}",
        both.scan_bytes,
        both.bytes_copied,
        both.steps_used(),
        one.scan_bytes,
        one.bytes_copied,
        one.steps_used()
    );
}

/// **A save into a file whose second pass stamps the words spends in it only what the first left of the caps** (CodeRabbit s3-05 #10), and what a refused second pass took is not forgotten.
#[test]
fn the_second_pass_of_a_save_into_a_file_spends_what_the_first_left_of_the_caps() {
    let first = stamped_words_flat();
    the_second_pass_spends_what_the_first_left(&|options, work| {
        let Ok((mut doc, report)) = read(&first, &Limits::default()) else { panic!("the first save did not read") };
        retype_words(&mut doc, "one and a half");
        write_counted(&doc, Some(&OriginalPackage { bytes: &first, index: &report.index }), options, work)
    });
}

/// The same for the model writer, which writes a drawing that has no file (CodeRabbit s3-05 #12).
#[test]
fn the_second_pass_of_the_model_writer_spends_what_the_first_left_of_the_caps() {
    let Ok((mut doc, _)) = read(&one_word_flat(), &Limits::default()) else { panic!("the flat document did not read") };
    colour_words(&mut doc);
    the_second_pass_spends_what_the_first_left(&|options, work| write_counted(&doc, None, options, work));
}

/// The read of the first file is held to the share of memory in its XML bytes too, not in its items, nodes and pictures alone (CodeRabbit s3-05 #13).
#[test]
fn the_read_for_the_formatting_holds_the_xml_it_parses_to_its_share_of_memory() {
    let (limits, share) = (Limits::default(), 4_096);
    let held = formats_limits(&limits, share);
    assert!(held.max_xml_bytes <= share && held.max_small_part_bytes <= share && held.max_manifest_bytes <= share, "{held:?}");
    // A larger share leaves the caller's limits as they are.
    let roomy = formats_limits(&limits, u64::MAX);
    assert_eq!(
        (roomy.max_xml_bytes, roomy.max_small_part_bytes, roomy.max_manifest_bytes),
        (limits.max_xml_bytes, limits.max_small_part_bytes, limits.max_manifest_bytes)
    );
}

/// A first pass that cannot be read for the formatting of the words it wrote leaves the file that pass made: no fingerprint, the rows taken as they are, and never a refusal. A pass
/// that can be read stamps the words.
#[test]
fn a_first_pass_that_cannot_be_read_keeps_the_rows_and_refuses_nothing() {
    use diacraft_doc::{Cell, CellName};
    let limits = Limits::default();
    let bytes = one_word_flat();
    let words = retype_words;
    // The shape is given rows the markup cannot say: a colour that is a formula.
    let (first, formula) = {
        let Ok((mut doc, report)) = read(&bytes, &limits) else { panic!("the flat document did not read") };
        colour_words(&mut doc);
        let saved = write_with(&doc, Some(&OriginalPackage { bytes: &bytes, index: &report.index }), &WriteOptions::default());
        (saved.unwrap_or_else(|e| panic!("not saved: {e}")).bytes, COLOUR)
    };
    // **Rows the file holds no fingerprint for cost no second pass**: nothing is read for their formatting (the hook is left set).
    {
        assert!(!String::from_utf8_lossy(&first).contains("fp-format"), "rows added by a save have none");
        let Ok((mut doc, report)) = read(&first, &limits) else { panic!("the first save did not read") };
        words(&mut doc, "one and a half");
        crate::fault::arm_refuse_next_formats(true);
        let saved = write_with(&doc, Some(&OriginalPackage { bytes: &first, index: &report.index }), &WriteOptions::default());
        assert!(saved.is_ok() && crate::fault::refuse_next_formats(), "one pass, and no read for the formatting");
    }
    // A save that changes the shape's data and not its words stamps the rows with the formatting of the markup.
    let first = {
        let Ok((mut doc, report)) = read(&first, &limits) else { panic!("the first save did not read") };
        let Some(page) = doc.pages.get_mut(0) else { panic!("no page") };
        let Some(shape) = Arc::make_mut(page).shapes.get_mut(0) else { panic!("no shape") };
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        sheet.cells.insert(CellName::new("Comment"), Cell::constant(diacraft_doc::Value::from_text("noted")));
        let saved = write_with(&doc, Some(&OriginalPackage { bytes: &first, index: &report.index }), &WriteOptions::default());
        saved.unwrap_or_else(|e| panic!("not saved: {e}")).bytes
    };
    assert!(String::from_utf8_lossy(&first).contains("fp-format"), "the rows are stamped");
    // What a save of the retyped words costs, to give one no room to read what it made.
    let retype = |options: &WriteOptions, work: &mut WriteWork| {
        let Ok((mut doc, report)) = read(&first, &limits) else { panic!("the first save did not read") };
        words(&mut doc, "one and a half");
        write_counted(&doc, Some(&OriginalPackage { bytes: &first, index: &report.index }), options, work)
    };
    let mut cost = WriteWork::default();
    let made = retype(&WriteOptions::default(), &mut cost).unwrap_or_else(|e| panic!("not saved: {e}"));
    let tight = WriteOptions {
        limits: Limits { max_write_memory: cost.estimated_memory.saturating_add(10 * made.bytes.len() as u64), ..Limits::default() },
        ..WriteOptions::default()
    };
    for (case, refuse, options, stamped) in [
        ("a first pass that cannot be read", true, &WriteOptions::default(), false),
        ("no room left for the read", false, &tight, false),
        ("a first pass that is read", false, &WriteOptions::default(), true),
    ] {
        crate::fault::arm_refuse_next_formats(refuse);
        let saved = retype(options, &mut WriteWork::default()).unwrap_or_else(|e| panic!("{case}: {e}"));
        assert!(!crate::fault::refuse_next_formats(), "{case}: the first pass was read for its formatting");
        let text = String::from_utf8_lossy(&saved.bytes).into_owned();
        assert_eq!(text.contains("fp-format"), stamped, "{case}: {text}");
        let Ok((back, _)) = read(&saved.bytes, &limits) else { panic!("{case}: the save did not read") };
        let held = back
            .pages
            .get(0)
            .and_then(|p| p.shapes.get(0))
            .and_then(|s| s.sheet.sections.iter().find(|x| x.name.as_str() == "Character"))
            .and_then(|x| x.rows.first())
            .and_then(|r| r.cells.get("Color"))
            .and_then(|c| c.formula.text().map(str::to_owned));
        assert_eq!(held.as_deref(), Some(formula), "{case}: the formula rides on");
    }
}

#[test]
fn an_attribute_written_is_placed_by_the_element_it_is_on_and_the_ordinal_that_element_has_after_the_save() {
    let shape = |at: usize| {
        let (kind, end) = (markup::scan::Kind::Rect, at + 5);
        markup::scan::ScanShape { kids: (0, 0), kind, open: (at, end), close_start: end, end, lead: at, link: None, parent: 0, scope: 0 }
    };
    let pages = [
        markup::scan::ScanPage { close_start: 90, end: 100, shapes: vec![shape(10), shape(30), shape(50)], ..Default::default() },
        markup::scan::ScanPage { close_start: 190, end: 200, shapes: vec![shape(110), shape(130)], ..Default::default() },
    ];
    // Page 0 reorders its elements (1, 2, 3 become 2, 3, 1); on page 1 the first is gone and the second is the first's place.
    let new_ords: HashMap<usize, Vec<u32>> = HashMap::from([(0, vec![0, 2, 3, 1]), (1, vec![0, 0, 1])]);
    let at = |tag_start, ns, local| splice::WrittenAttr { tag_start, ns, local };
    let written = [at(10, Ns::Svg, "x"), at(30, Ns::Draw, "transform"), at(50, Ns::Svg, "y"), at(110, Ns::Svg, "x"), at(130, Ns::Svg, "width")];
    let Ok(placed) = place_written(&written, &pages, &new_ords, PartKind::Content) else { panic!("the attributes were not placed") };
    let wanted = |page, ordinal, ns, local| EditedTag { kind: PartKind::Content, page, ordinal, ns, local };
    assert_eq!(
        placed,
        [wanted(0, 2, Ns::Svg, "x"), wanted(0, 3, Ns::Draw, "transform"), wanted(0, 1, Ns::Svg, "y"), wanted(1, 1, Ns::Svg, "width")],
        "an element that is gone is not placed"
    );
    // A tag that no element of the page starts at is a fault, not a thing to skip.
    assert!(matches!(place_written(&[at(12, Ns::Svg, "x")], &pages, &new_ords, PartKind::Content), Err(WriteError::Mismatch(_))));
    assert!(matches!(place_written(&[at(500, Ns::Svg, "x")], &pages, &new_ords, PartKind::Content), Err(WriteError::Mismatch(_))));
}

#[test]
fn what_a_save_holds_is_the_read_and_the_edit_together_and_an_index_no_read_made_is_refused() {
    // The read: 2 x the model (6,400) and what it holds beside it (1,000), the file (100), the part's text (50) and 2 shapes' walks; the edit on
    // top: the part twice and the package made twice.
    let cost = ReadCost { items: 100, media_bytes: 0, tree_nodes: 0, inflated_bytes: 1_000, ..ReadCost::default() };
    assert_eq!((cost.model_bytes(), cost.save_bytes()), (6_400, 13_800));
    let beside = Beside { file: 100, part: 50, shapes: 2, grown: 0 };
    assert_eq!(beside.holds(&cost), 13_800 + 100 + 50 + 2 * WALK_BYTES + 2 * 50 + 2 * 100);
    assert_eq!(Beside::default().holds(&ReadCost::default()), 0);
    // The gate is at the figure and not beside it.
    let memory = |max_write_memory: u64| Limits { max_write_memory, ..Limits::default() };
    let held = beside.holds(&cost);
    assert!(check_memory(&cost, &beside, &memory(held)).is_ok());
    assert!(check_memory(&cost, &beside, &memory(held - 1)).is_err());
    // An index the reader made, and the ways it can be wrong.
    let limits = Limits::default();
    let bytes = package(r#"<draw:rect svg:width="1cm" svg:height="1cm"/>"#);
    let Ok((mut doc, report)) = read(&bytes, &limits) else { panic!("the package did not read") };
    assert!(check_index(&doc, &report.index, &limits).is_ok());
    assert!(matches!(check_index(&doc, &ShapeIndex::default(), &limits), Err(WriteError::Mismatch(_))), "no cost: no read made it");
    let mut other = doc.clone();
    other.pages = diacraft_doc::SharedVec::new();
    // Other pages than the index's are pages added, taken away or moved, which a save writes (`structure`): the gate does not refuse them, and does refuse more than a drawing
    // may hold, before the file is read.
    assert!(check_index(&other, &report.index, &limits).is_ok(), "other pages than the index's");
    assert!(
        matches!(
            check_index(&doc, &report.index, &Limits { max_pages: 0, ..Limits::default() }),
            Err(WriteError::Limit { what: "pages in the drawing", max: 0 })
        ),
        "more pages than a drawing may hold"
    );
    if let Some(page) = doc.pages.get_mut(0) {
        Arc::make_mut(page).shapes.push(Arc::new(diacraft_doc::Shape::new(99)));
    }
    assert!(
        check_index(&doc, &report.index, &limits).is_ok(),
        "a shape the index does not hold is a new shape, which a save writes: its growth is charged by the walk of the model"
    );
}

#[test]
fn what_a_save_holds_beside_the_models_is_taken_from_the_sizes_the_archive_states() {
    use diacraft_container::zip::ArchiveWriter;
    // A package whose biggest entry is a picture, which is not a part a save inflates, and whose biggest part is `styles.xml`.
    let root = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0""#;
    let content =
        format!("<office:document-content {root}><office:body><office:drawing><draw:page/></office:drawing></office:body></office:document-content>");
    let styles =
        format!("<office:document-styles {root}><office:master-styles>{}</office:master-styles></office:document-styles>", " ".repeat(3_000));
    let picture = vec![7u8; 9_000];
    let mut w = ArchiveWriter::new();
    let manifest = r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"/>"#;
    let parts: [(&str, &[u8], Method); 5] = [
        ("mimetype", b"application/vnd.oasis.opendocument.graphics", Method::Stored),
        ("content.xml", content.as_bytes(), Method::Deflated),
        ("styles.xml", styles.as_bytes(), Method::Deflated),
        ("Pictures/big.bin", &picture, Method::Stored),
        ("META-INF/manifest.xml", manifest.as_bytes(), Method::Deflated),
    ];
    for (name, data, method) in parts {
        assert!(w.add(name, data, method).is_ok());
    }
    let bytes = w.finish().unwrap_or_default();
    let Ok(opened) = crate::package::open(&bytes, &Limits::default(), &mut Work::default()) else { panic!("the package did not open") };
    let index = ShapeIndex::default();
    let beside = Beside::of(&bytes, &opened, &index, 7);
    assert_eq!(beside, Beside { file: bytes.len() as u64, part: styles.len() as u64, shapes: 0, grown: 7 });
}

#[test]
fn what_the_caller_s_model_has_grown_by_is_charged_by_the_cells_shapes_and_text_it_gained() {
    use crate::figures::Figures;
    let (then, now) = (
        Figures { shapes: 10, cells: 100, nodes: 20, text_bytes: 1_000, media_bytes: 10, steps: 0 },
        Figures { shapes: 12, cells: 130, nodes: 25, text_bytes: 5_000, media_bytes: 100, steps: 0 },
    );
    let shape = crate::read::cost::SHAPE as u64 * ITEM_BYTES;
    assert_eq!(growth(&now, &then), 30 * CELL_ITEMS * ITEM_BYTES + 2 * shape + 5 * NODE_ITEMS * ITEM_BYTES + 4_000 + 90);
    assert_eq!(growth(&then, &then), 0);
    assert_eq!(growth(&then, &now), 0, "a model that shrank grew by nothing");
    // The growth is charged once, on top of what the read and the edit hold, and is taken from the room the read may use.
    let cost = ReadCost { items: 100, tree_nodes: 0, inflated_bytes: 1_000, ..ReadCost::default() };
    let (plain, grown) = (Beside { file: 100, part: 50, shapes: 2, grown: 0 }, Beside { file: 100, part: 50, shapes: 2, grown: 9_999 });
    assert_eq!(grown.holds(&cost), plain.holds(&cost) + 9_999);
    let memory = Limits { max_write_memory: plain.holds(&cost), ..Limits::default() };
    assert!(check_memory(&cost, &plain, &memory).is_ok());
    assert!(check_memory(&cost, &grown, &memory).is_err(), "the growth alone puts a save past its memory");
    let room = |b: &Beside| save_limits(&Limits { max_write_memory: 1_000_000, ..Limits::default() }, &cost, b).map(|l| l.max_items).ok();
    // Each room is the bytes left over the bytes of an item, rounded down, so the two differ by the growth in items rounded down or up.
    let fewer = room(&plain).zip(room(&grown)).map(|(a, b)| a - b);
    assert!(
        fewer.is_some_and(|n| n == 9_999 / ITEM_BYTES as usize || n == 9_999u64.div_ceil(ITEM_BYTES) as usize),
        "the read's items are what is left: {fewer:?}"
    );
}

#[test]
fn the_read_back_of_the_tags_is_held_to_the_caps_of_the_save_it_checks() {
    let part = content_part(r#"<draw:rect svg:x="1cm" svg:y="2cm"/>"#);
    let limits = Limits::default();
    let tags: Vec<EditedTag> = [("x", 1), ("y", 1)]
        .iter()
        .map(|(local, ordinal)| EditedTag { kind: PartKind::Content, page: 0, ordinal: *ordinal, ns: Ns::Svg, local })
        .collect();
    let run = |mut work: WriteWork| {
        let Ok(mut scan) = scan_part(part.as_bytes(), PartKind::Content, &limits, &mut WriteWork::default()) else { panic!("the part did not scan") };
        let result = check_edited_tags(part.as_bytes(), &mut scan, &tags, &limits, &mut work);
        (result, work)
    };
    let (result, work) = run(WriteWork::default());
    assert!(result.is_ok(), "{result:?}");
    // What it looked at is counted: the bytes of the one tag, and the attributes it holds (the two written and nothing else).
    assert_eq!((work.checked_tag_bytes, work.checked_attributes), (r#"<draw:rect svg:x="1cm" svg:y="2cm"/>"#.len() as u64, 2));
    // The caps the save runs under are the check's: bytes of start tags looked at, and steps of looking prefixes up.
    let (refused, _) = run(WriteWork { byte_cap: 10, ..WriteWork::default() });
    assert!(limit(refused).is_some_and(|(what, max)| what.contains("start tags") && max == 10));
    let (refused, _) = run(WriteWork { step_cap: 1, ..WriteWork::default() });
    assert!(limit(refused).is_some_and(|(what, max)| what.contains("steps") && max == 1));
    // A declaration on the tag is no attribute and costs no step: one prefix looked up, and three declarations beside it, are one step.
    let declared = content_part(r#"<draw:rect svg:x="1cm" xmlns:a="urn:a" xmlns:b="urn:b" xmlns:c="urn:c"/>"#);
    let Ok(mut scan) = scan_part(declared.as_bytes(), PartKind::Content, &limits, &mut WriteWork::default()) else { panic!("the part did not scan") };
    let mut work = WriteWork { step_cap: 1, ..WriteWork::default() };
    let x = [EditedTag { kind: PartKind::Content, page: 0, ordinal: 1, ns: Ns::Svg, local: "x" }];
    assert!(check_edited_tags(declared.as_bytes(), &mut scan, &x, &limits, &mut work).is_ok(), "declarations cost no step");
}

#[test]
fn an_attribute_written_in_a_part_the_package_does_not_hold_is_a_fault() {
    let limits = Limits::default();
    let bytes = package_with(r#"<draw:rect svg:width="1cm" svg:height="1cm"/>"#, false);
    let Ok((_, report)) = read(&bytes, &limits) else { panic!("the package did not read") };
    let run = |tags: &[EditedTag]| self_check(&bytes, false, &report.index, tags, &limits, &mut WriteWork::default());
    assert!(run(&[]).is_ok(), "nothing written there, nothing to find");
    let tag = EditedTag { kind: PartKind::Styles, page: 0, ordinal: 1, ns: Ns::Svg, local: "width" };
    assert!(why(run(&[tag])).contains("does not hold"));
}

#[test]
fn a_file_the_manifest_omitted_gets_the_media_type_its_extension_says() {
    for (name, media) in [
        ("Pictures/a.png", "image/png"),
        ("Pictures/a.PNG", "image/png"),
        ("Pictures/a.jpg", "image/jpeg"),
        ("Pictures/a.jpeg", "image/jpeg"),
        ("Pictures/a.gif", "image/gif"),
        ("Pictures/a.svg", "image/svg+xml"),
        ("Object 1/content.xml", "text/xml"),
        ("Pictures/a.bmp", ""),
        ("Pictures/no_extension", ""),
        ("a.tar.png", "image/png"),
    ] {
        assert_eq!(media_for(name), media, "{name}");
    }
}

/// The decodes of the tier 2 that styles carry share one budget over the save, the items a read of the drawing has.
#[test]
fn the_decodes_of_a_save_share_one_budget_of_items_and_a_charge_past_it_is_refused_and_not_taken() {
    let limits = Limits { max_items: 100, ..Limits::default() };
    let mut work = WriteWork::default();
    assert_eq!(work.tier2_room(&limits), 100);
    assert!(work.charge_tier2(60, &limits).is_ok());
    assert_eq!(work.tier2_room(&limits), 40);
    assert_eq!(limit(work.charge_tier2(41, &limits)).map(|(_, max)| max), Some(100));
    assert_eq!(work.tier2_items, 60, "a charge that is refused is not taken");
    assert!(work.charge_tier2(40, &limits).is_ok(), "exactly what is left");
    assert_eq!(work.tier2_room(&limits), 0);
    assert!(work.charge_tier2(1, &limits).is_err());
}

/// The steps of a loop are charged before it runs, and the save is refused past the step cap.
#[test]
fn the_steps_of_a_loop_are_charged_before_it_runs_and_refused_past_the_cap() {
    let mut work = WriteWork { step_cap: 10, ..WriteWork::default() };
    assert!(work.charge_steps(7).is_ok());
    assert_eq!(work.steps_used(), 7);
    assert!(work.charge_steps(3).is_ok(), "exactly the cap");
    assert!(work.charge_steps(1).is_err(), "one past it");
}

#[test]
fn the_step_cap_holds_at_exactly_the_cap() {
    let mut work = WriteWork { step_cap: 10, ..WriteWork::default() };
    work.shapes_compared = 4;
    work.cells_compared = 3;
    work.scope_steps = 3;
    assert_eq!(work.steps_used(), 10);
    assert!(work.check_steps().is_ok(), "ten steps of a cap of ten");
    assert!(!work.step(), "the eleventh step is past it");
    assert_eq!(limit(work.check_steps()), Some(("steps of looking namespace prefixes up and of comparing the drawing with the file", 10)));
    // `step` itself: taken while within the cap, and counted either way.
    let mut work = WriteWork { step_cap: 2, ..WriteWork::default() };
    assert!(work.step() && work.step() && !work.step());
    assert_eq!(work.scope_steps, 3);
}

#[test]
fn each_charge_refuses_past_its_cap_and_not_at_it() {
    let limits = Limits { max_write_bytes: 10, max_write_attributes: 2, max_write_steps: 5, ..Limits::default() };
    // Scanned bytes: 10 of 10 pass and are counted, one more is refused and is not counted.
    let mut work = WriteWork::default();
    assert!(work.charge_scan(6, &limits).is_ok() && work.charge_scan(4, &limits).is_ok());
    assert_eq!(limit(work.charge_scan(1, &limits)), Some(("bytes of parts scanned", 10)));
    assert_eq!(work.scan_bytes, 10);
    // Copied bytes, the same.
    let mut work = WriteWork::default();
    assert!(work.charge_copy(10, &limits).is_ok());
    assert_eq!(limit(work.charge_copy(1, &limits)), Some(("bytes copied", 10)));
    assert_eq!(work.bytes_copied, 10);
    // Start tags looked at, against the work's own byte cap.
    let mut work = WriteWork { byte_cap: 10, ..WriteWork::default() };
    assert!(work.charge_attribute_bytes(10).is_ok());
    assert_eq!(limit(work.charge_attribute_bytes(1)), Some(("bytes of start tags looked at", 10)));
    assert_eq!(work.attribute_bytes, 10, "a refused charge is not counted");
    let mut work = WriteWork { byte_cap: 10, ..WriteWork::default() };
    assert_eq!(limit(work.charge_attribute_bytes(11)), Some(("bytes of start tags looked at", 10)));
    assert_eq!(work.attribute_bytes, 0);
    // Attributes written: two of two, then refused.
    let mut work = WriteWork::default();
    assert!(work.charge_attribute(&limits).is_ok() && work.charge_attribute(&limits).is_ok());
    assert_eq!(limit(work.charge_attribute(&limits)), Some(("attributes written", 2)));
    assert_eq!(work.attributes_written, 2);
    // Shapes compared: five steps of five pass, the sixth is refused; the steps of cells and declarations count with them.
    let mut work = WriteWork::default();
    for _ in 0..5 {
        assert!(work.charge_compared(&limits).is_ok());
    }
    assert_eq!(limit(work.charge_compared(&limits)), Some(("steps of comparing the drawing with the file", 5)));
    let mut work = WriteWork { cells_compared: 4, scope_steps: 0, ..WriteWork::default() };
    assert!(work.charge_compared(&limits).is_ok(), "one shape and four cells make five");
    assert!(work.charge_compared(&limits).is_err());
    // A walk past the step cap stops a charge for an attribute too (the cap is held from inside the loops that cannot return an error).
    let mut work = WriteWork { step_cap: 1, scope_steps: 2, ..WriteWork::default() };
    assert!(limit(work.charge_attribute(&limits)).is_some());
    assert_eq!(work.attributes_written, 0);
}

/// The read-back of the markers a save wrote looks in `styles.xml` for what that part's splice wrote, and refuses a marker that is not there; the numbers the
/// styles of `content.xml` name are `styles.xml`'s to write, and are not looked for in it by this check.
#[test]
fn the_read_back_of_the_markers_a_save_wrote_refuses_one_that_is_not_in_styles_xml() {
    let root = concat!(
        r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
        r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#
    );
    let content = format!(r#"<office:document-content {root}><office:body><office:drawing/></office:body></office:document-content>"#);
    let styles = |inner: &str| format!(r#"<office:document-styles {root}><office:styles>{inner}</office:styles></office:document-styles>"#);
    let four = crate::write::splice::styles::markers::Key { number: 4, band: 0 };
    let art = crate::write::splice::styles::markers::art(four, &mut 0).unwrap_or_else(|e| panic!("{e}"));
    let marker = crate::write::splice::styles::markers::element(four, &art, "draw", "svg", "");
    let outs = |kind: PartKind, numbers: &[u32]| {
        let mut out = out_of(Vec::new(), Vec::new());
        out.markers = numbers
            .iter()
            .map(|n| crate::write::splice::styles::markers::Def::Marker(crate::write::splice::styles::markers::Key { number: *n, band: 0 }))
            .collect();
        out.markers_written = out.markers.clone();
        vec![(kind, out)]
    };
    let limits = Limits::default();
    let check = |styles: &str, outs: Vec<(PartKind, PartOut)>| {
        check_made_markers(&package_of(&content, styles), false, &outs, &limits, &mut WriteWork::default())
    };
    assert!(check(&styles(&marker), outs(PartKind::Styles, &[4])).is_ok(), "the marker is there");
    assert!(matches!(check(&styles(""), outs(PartKind::Styles, &[4])), Err(WriteError::SelfCheck(_))), "the marker is not there");
    assert!(check(&styles(""), outs(PartKind::Content, &[4])).is_ok(), "the numbers of `content.xml` are not looked for");
    assert!(check(&styles(""), outs(PartKind::Styles, &[])).is_ok(), "no marker was written");
}

/// Memory held for a time is taken from what a save may hold, refused as a limit in the words asked when there is not that much, and given back
/// by `release`; what is kept for good is taken from the room by hand and never given back.
#[test]
fn memory_held_for_a_time_is_taken_from_the_room_refused_past_it_and_given_back() {
    let mut work = WriteWork { memory_cap: 1_000, memory_room: 600, ..WriteWork::default() };
    work.hold(250, "the words").expect("held");
    assert_eq!(work.memory_room, 350, "taken");
    work.release(250);
    assert_eq!(work.memory_room, 600, "and given back");
    // Not enough: refused in the words with the cap, and nothing is taken.
    assert!(matches!(work.hold(601, "the words"), Err(WriteError::Limit { what: "the words", max: 1_000 })));
    assert_eq!(work.memory_room, 600);
    // Exactly what is left is held, and the room is nothing.
    work.hold(600, "the words").expect("all of it");
    assert_eq!(work.memory_room, 0);
    assert!(matches!(work.hold(1, "the words"), Err(WriteError::Limit { .. })));
    work.release(600);
    assert_eq!(work.memory_room, 600);
    // What is kept for good (taken from the room by hand, while something is held) stays taken.
    work.hold(100, "the words").expect("held");
    work.memory_room -= 50;
    work.release(100);
    assert_eq!(work.memory_room, 550);
    // A save with no limit (`u64::MAX`) holds and gives back to the same.
    let mut free = WriteWork::default();
    free.hold(1 << 40, "the words").expect("held");
    free.release(1 << 40);
    assert_eq!(free.memory_room, u64::MAX);
}

/// What a part may still grow by is the reader's limit on items less what the file read cost; a copy is charged against it before it is made,
/// refused in words (with the limit) past it with nothing taken, and given back when it was not made.
#[test]
fn the_room_for_a_tree_is_the_readers_limit_less_what_the_file_cost_and_a_charge_is_taken_from_it_and_given_back() {
    let limits = Limits { max_read_xml_nodes: 1_000, ..Limits::default() };
    let mut work = WriteWork::default();
    assert_eq!(work.tree_room, u64::MAX, "no room is set until the file is read");
    work.set_tree_room(&crate::index::ReadCost { tree_nodes: 300, ..crate::index::ReadCost::default() }, &limits);
    assert_eq!(work.tree_room, 700, "the limit less the items of the tree the read parsed");
    work.charge_tree_items(500, &limits).expect("room for 500");
    assert_eq!((work.tree_room, work.copied_items), (200, 500));
    // Past the room: refused in words with the reader's limit, and nothing is taken.
    let refused = work.charge_tree_items(201, &limits).expect_err("past the room");
    assert!(matches!(&refused, WriteError::Limit { what, max: 1_000 } if what.contains("items in a part")), "{refused:?}");
    assert_eq!((work.tree_room, work.copied_items), (200, 500), "nothing taken");
    // Exactly what is left is taken.
    work.charge_tree_items(200, &limits).expect("all of it");
    assert_eq!((work.tree_room, work.copied_items), (0, 700));
    assert!(work.charge_tree_items(1, &limits).is_err());
    // A copy that was not made gives its charge back.
    work.refund_tree_items(200);
    assert_eq!((work.tree_room, work.copied_items), (200, 500));
    // A file that read more than the limit leaves no room (and the subtraction does not wrap).
    work.set_tree_room(&crate::index::ReadCost { tree_nodes: 5_000, ..crate::index::ReadCost::default() }, &limits);
    assert_eq!(work.tree_room, 0);
}

/// The reader's cap on a tree is the **lesser** of `max_read_xml_nodes` and `container.xml.max_nodes` (`read::mod`), and so is the room a save has for
/// copies, and the cap a refusal names.
#[test]
fn the_room_for_a_tree_is_held_to_the_lesser_of_the_two_caps_the_reader_has() {
    let cost = crate::index::ReadCost { tree_nodes: 300, ..crate::index::ReadCost::default() };
    for (read_cap, container_cap, lesser) in [(1_000usize, 400usize, 400u64), (400, 1_000, 400), (700, 700, 700), (1_000, 1_000, 1_000)] {
        let mut limits = Limits { max_read_xml_nodes: read_cap, ..Limits::default() };
        limits.container.xml.max_nodes = container_cap;
        let mut work = WriteWork::default();
        work.set_tree_room(&cost, &limits);
        assert_eq!(work.tree_room, lesser - 300, "{read_cap} and {container_cap}");
        let refused = work.charge_tree_items(lesser - 300 + 1, &limits).expect_err("one past the room");
        assert!(
            matches!(&refused, WriteError::Limit { max, .. } if *max == lesser),
            "{read_cap} and {container_cap}: the cap named is the lesser: {refused:?}"
        );
        work.charge_tree_items(lesser - 300, &limits).expect("exactly the room");
    }
    // A file that read more than the lesser cap leaves no room, whichever cap it is.
    let mut limits = Limits { max_read_xml_nodes: 1_000, ..Limits::default() };
    limits.container.xml.max_nodes = 200;
    let mut work = WriteWork::default();
    work.set_tree_room(&cost, &limits);
    assert_eq!(work.tree_room, 0);
}

/// A shape with `id`, and the members `children` (each a group's member).
fn shape_with(id: u32, name: &str, children: Vec<Arc<diacraft_doc::Shape>>) -> Arc<diacraft_doc::Shape> {
    let mut shape = diacraft_doc::Shape::new(id);
    shape.name = Some(Arc::from(name));
    shape.children = diacraft_doc::ShapeList::from_vec(children);
    Arc::new(shape)
}

/// The shapes of a page by `ID` are those `Document::find_shape` finds: members of a group included, the first of an `ID` in document order (a group's
/// members after the group and before the next shape), and none deeper than it searches; and each shape visited is a step.
#[test]
fn the_shapes_of_a_page_by_id_are_the_first_of_each_id_in_document_order_down_to_the_depth_searched() {
    let name_of = |page: &diacraft_doc::Page, id: u32| {
        let held = shapes_by_id(page, 0, &mut WriteWork::default(), &Limits::default()).expect("made");
        held.get(&id).and_then(|s| s.name.as_deref().map(str::to_owned))
    };
    let mut page = diacraft_doc::Page::new(1, "p");
    // `a` holds `c` (ID 3), `d` and another with ID 3; then `b`; then another shape with ID 3 and another with ID 1; `e` is inside `d`.
    let e = shape_with(5, "e", Vec::new());
    let d = shape_with(4, "d", vec![e]);
    let c = shape_with(3, "c", Vec::new());
    let a = shape_with(1, "a", vec![c, d, shape_with(3, "second c", Vec::new())]);
    for shape in [a, shape_with(2, "b", Vec::new()), shape_with(3, "second 3", Vec::new()), shape_with(1, "second 1", Vec::new())] {
        page.shapes.push(shape);
    }
    // The group's members come after the group and before the next shape, so the member `c` is the first with ID 3, and `a` the first with ID 1.
    assert_eq!(name_of(&page, 1).as_deref(), Some("a"));
    assert_eq!(name_of(&page, 3).as_deref(), Some("c"));
    assert_eq!(name_of(&page, 2).as_deref(), Some("b"));
    assert_eq!(name_of(&page, 4).as_deref(), Some("d"));
    assert_eq!(name_of(&page, 5).as_deref(), Some("e"), "a member of a member");
    assert_eq!(name_of(&page, 6), None);
    // Each of the eight shapes is a step, the room is made for what was asked, and the lookup agrees with the model's own for every `ID`.
    let mut work = WriteWork::default();
    let held = shapes_by_id(&page, 8, &mut work, &Limits::default()).expect("made");
    assert_eq!((work.order_steps, held.len()), (8, 5));
    let mut doc = diacraft_doc::Document::empty();
    doc.pages.push(Arc::new(page.clone()));
    for id in 1..=6 {
        let owner = diacraft_doc::Owner::Page(doc.pages.get(0).map_or(0, |p| p.id));
        let found = doc.find_shape(owner, id).and_then(|at| doc.shape(&at)).map(|s| s.name.clone());
        assert_eq!(held.get(&id).map(|s| s.name.clone()), found, "ID {id}");
    }
    // The depth: a chain of MAX_SHAPE_DEPTH shapes is searched to its last, one more is not (the model's search stops where this does).
    let mut deep = shape_with(1_000, "bottom", Vec::new());
    let mut page = diacraft_doc::Page::new(1, "deep");
    for level in (1..=diacraft_doc::MAX_SHAPE_DEPTH).rev() {
        let id = u32::try_from(level).unwrap_or(1);
        deep = shape_with(id, "link", vec![deep]);
    }
    page.shapes.push(deep);
    let held = shapes_by_id(&page, 0, &mut WriteWork::default(), &Limits::default()).expect("made");
    assert!(held.contains_key(&u32::try_from(diacraft_doc::MAX_SHAPE_DEPTH).unwrap_or(0)), "the last level searched is there");
    assert!(!held.contains_key(&1_000), "the shape one level deeper is not");
    let mut doc = diacraft_doc::Document::empty();
    doc.pages.push(Arc::new(page));
    let owner = diacraft_doc::Owner::Page(doc.pages.get(0).map_or(0, |p| p.id));
    assert!(doc.find_shape(owner, 1_000).is_none(), "and the model's own search agrees");
}
