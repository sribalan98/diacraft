use super::super::scan::{Ask, PartKind, scan_part_asking};
use super::*;
use crate::write::LenUnit;
use crate::write::changes::compare::Level;

const THREE: &str = r#"<draw:a xlink:href="u"><draw:rect/><draw:line/><draw:circle/></draw:a>"#;

/// A part whose one page holds `shapes`.
fn part(shapes: &str) -> String {
    format!(
        concat!(
            r#"<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="{}" xmlns:xlink="http://www.w3.org/1999/xlink">"#,
            r#"<office:body><office:drawing><draw:page draw:name="p">{}</draw:page></office:drawing></office:body></office:document-content>"#
        ),
        crate::write::markup::scan::DRAW_URI,
        shapes
    )
}

fn scanned(text: &str) -> Scan {
    match scan_part_asking(text.as_bytes(), PartKind::Content, &Ask::default(), &Limits::default(), &mut WriteWork::default()) {
        Ok(scan) => scan,
        Err(e) => panic!("the part does not scan: {e}"),
    }
}

/// The page's change that takes the shapes `deleted` out and puts those of the page into the order `now`, when it is given one.
fn change(deleted: Vec<u32>, now: Option<Vec<u32>>) -> PageDiff {
    let level = |now: Vec<u32>| {
        let mut was = now.clone();
        was.sort_unstable();
        Level { parent: 0, was, now }
    };
    PageDiff {
        page_at: 0,
        held_at: Some(0),
        source: PageSource::Page(0),
        height: 10.0,
        height_was: 10.0,
        unit: LenUnit::Cm,
        size: None,
        elements: 0,
        shapes: Vec::new(),
        deleted,
        levels: now.into_iter().map(level).collect(),
        glue: Vec::new(),
        survivors: Vec::new(),
        new: Vec::new(),
        new_connects: Vec::new(),
        line_groups: Default::default(),
        layers: Default::default(),
        unkept: Vec::new(),
        kept_frames: Default::default(),
        faces: Vec::new(),
        glued_to_groups: Vec::new(),
        target_flips: Default::default(),
        width: 0.0,
        renumber: Vec::new(),
        layer_flags: Vec::new(),
        comments: None,
        tied: Vec::new(),
        stamped: Default::default(),
        stamped_groups: Vec::new(),
        regroup: None,
    }
}

/// What stands in the page of [`part`] once the hyperlinks are divided that `diff` needs divided; `None` when the part stays as it is.
fn divided(shapes: &str, diff: &PageDiff) -> Option<String> {
    let text = part(shapes);
    let made = match divide(text.as_bytes(), &mut scanned(&text), &[diff], &Limits::default(), &mut WriteWork::default()) {
        Ok(made) => String::from_utf8(made?).ok()?,
        Err(e) => panic!("the part is not divided: {e}"),
    };
    assert_eq!(
        scanned(&made).pages.first().map(|p| p.shapes.len()),
        scanned(&text).pages.first().map(|p| p.shapes.len()),
        "the shapes keep their numbers"
    );
    let (_, inside) = made.split_once(r#"<draw:page draw:name="p">"#)?;
    inside.split_once("</draw:page>").map(|(inside, _)| inside.to_owned())
}

#[test]
fn a_hyperlink_is_divided_only_beside_the_shape_that_goes() {
    assert_eq!(
        divided(THREE, &change(vec![1], None)).as_deref(),
        Some(r#"<draw:a xlink:href="u"><draw:rect/></draw:a><draw:a xlink:href="u"><draw:line/><draw:circle/></draw:a>"#),
        "the two that stay have one hyperlink"
    );
    assert_eq!(
        divided(THREE, &change(vec![2], None)).as_deref(),
        Some(concat!(
            r#"<draw:a xlink:href="u"><draw:rect/></draw:a><draw:a xlink:href="u"><draw:line/></draw:a>"#,
            r#"<draw:a xlink:href="u"><draw:circle/></draw:a>"#
        )),
        "the one between them stands alone"
    );
}

#[test]
fn a_hyperlink_no_change_reaches_into_keeps_its_bytes() {
    assert_eq!(divided(THREE, &change(Vec::new(), None)), None, "nothing goes or moves");
    let beside = format!("{THREE}<draw:rect/><draw:rect/>");
    assert_eq!(divided(&beside, &change(vec![5], None)), None, "a shape outside it goes");
    assert_eq!(divided(&beside, &change(Vec::new(), Some(vec![1, 2, 3, 5, 4]))), None, "two shapes outside it change places");
    let alone = r#"<draw:rect/><draw:a xlink:href="u"><draw:rect/></draw:a><draw:rect/>"#;
    assert_eq!(divided(alone, &change(vec![2], Some(vec![3, 1]))), None, "a shape alone in its hyperlink goes with it");
}

#[test]
fn a_hyperlink_is_divided_where_a_shape_of_it_changes_its_place() {
    let made = divided(&format!("{THREE}<draw:rect/>"), &change(Vec::new(), Some(vec![2, 3, 4, 1])));
    assert_eq!(
        made.as_deref(),
        Some(r#"<draw:a xlink:href="u"><draw:rect/></draw:a><draw:a xlink:href="u"><draw:line/><draw:circle/></draw:a><draw:rect/>"#),
        "the first goes behind the others, which keep one hyperlink"
    );
}

#[test]
fn every_hyperlink_round_two_shapes_is_divided_and_the_one_round_a_single_shape_stays_whole() {
    let shapes =
        r#"<draw:a xlink:href="o"><draw:a xlink:href="i"><draw:rect/><draw:line/></draw:a><draw:a xlink:href="n"><draw:circle/></draw:a></draw:a>"#;
    assert_eq!(
        divided(shapes, &change(vec![1, 2], None)).as_deref(),
        Some(concat!(
            r#"<draw:a xlink:href="o"><draw:a xlink:href="i"><draw:rect/></draw:a></draw:a>"#,
            r#"<draw:a xlink:href="o"><draw:a xlink:href="i"><draw:line/></draw:a></draw:a>"#,
            r#"<draw:a xlink:href="o"><draw:a xlink:href="n"><draw:circle/></draw:a></draw:a>"#
        ))
    );
}

#[test]
fn a_hyperlink_of_a_group_is_divided_with_the_lists_of_the_group() {
    let shapes = r#"<draw:g><draw:a xlink:href="u"><draw:rect/><draw:line/></draw:a></draw:g>"#;
    assert_eq!(
        divided(shapes, &change(vec![3], None)).as_deref(),
        Some(r#"<draw:g><draw:a xlink:href="u"><draw:rect/></draw:a><draw:a xlink:href="u"><draw:line/></draw:a></draw:g>"#)
    );
}

#[test]
fn the_ids_of_a_divided_hyperlink_stay_on_its_first_part() {
    let shapes = r#"<draw:a  xml:id="x1" draw:id="x1" xlink:href="a&gt;b" ><draw:rect/><draw:line/></draw:a>"#;
    assert_eq!(
        divided(shapes, &change(vec![2], None)).as_deref(),
        Some(r#"<draw:a  xml:id="x1" draw:id="x1" xlink:href="a&gt;b" ><draw:rect/></draw:a><draw:a xlink:href="a&gt;b" ><draw:line/></draw:a>"#)
    );
}

#[test]
fn what_stands_between_the_shapes_of_a_hyperlink_is_kept() {
    let shapes = r#"<draw:a xlink:href="u"><draw:rect/> <!-- between --><draw:line/> </draw:a>"#;
    let made = divided(shapes, &change(vec![2], None)).unwrap_or_default();
    assert_eq!(made.matches("<!-- between -->").count(), 1, "{made}");
    assert_eq!(made.matches("</draw:a>").count(), 2, "{made}");
}
