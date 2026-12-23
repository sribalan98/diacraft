//! What has no width inside a link of a text, or inside another element round characters, is inside it after a visit through `.diacraft`, and what stands beside
//! the element stays beside it. A visit is the crate-level one of PL5, as `visit_styles.rs` makes it.

use crate::support::drawing::Drawing;
use crate::write::model::shapes_as_read::visit_styles::{assert_same, part, source_of, visit};

/// The start tag of a link to the address that ends in `to`.
fn link(to: &str) -> String {
    format!(r#"<text:a xlink:type="simple" xlink:href="http://example.org/{to}">"#)
}

fn mark(name: &str) -> String {
    format!(r#"<text:bookmark text:name="{name}"/>"#)
}

/// A drawing of one text box that holds `paragraph`, with a bold text style `T1`.
fn drawing(paragraph: &str) -> Drawing {
    Drawing::a4().auto(r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#).page(
        &format!(r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="5cm" svg:height="2cm"><draw:text-box>{paragraph}</draw:text-box></draw:frame>"#),
    )
}

/// The visit of the drawing of `paragraph` is the same content, and the paragraph is written as it was.
#[track_caller]
fn comes_back_as_it_was(what: &str, paragraph: &str) {
    let written = assert_same(what, &drawing(paragraph));
    let content = part(&written, "content.xml");
    assert!(content.contains(paragraph), "{what}: {content}");
}

#[test]
fn a_bookmark_at_the_start_in_the_middle_and_at_the_end_of_a_link_stays_inside_it() {
    comes_back_as_it_was(
        "bookmarks in a link and beside it",
        &format!(
            "<text:p>go {}{}{}to {}the quay{}</text:a>{} now</text:p>",
            mark("before"),
            link("quay"),
            mark("first"),
            mark("middle"),
            mark("last"),
            mark("after")
        ),
    );
}

#[test]
fn marks_between_two_links_stay_between_them_and_those_at_their_ends_stay_inside() {
    comes_back_as_it_was(
        "two links side by side",
        &format!("<text:p>{}one{}</text:a>{}{}{}two</text:a></text:p>", link("a"), mark("end"), mark("between"), link("b"), mark("start")),
    );
}

#[test]
fn an_empty_field_and_a_soft_page_break_at_the_ends_of_a_link_stay_inside_it() {
    let field = r#"<text:user-field-get text:name="n"></text:user-field-get>"#;
    let date = r#"<text:date text:fixed="true"></text:date>"#;
    comes_back_as_it_was("a field and a break", &format!("<text:p>a {}{field}word<text:soft-page-break/></text:a> b</text:p>", link("a")));
    comes_back_as_it_was("a date and a field", &format!("<text:p>a {}{date}word{field}</text:a> b</text:p>", link("a")));
    comes_back_as_it_was("fields beside a link", &format!("<text:p>a {field}{}word</text:a>{date} b</text:p>", link("a")));
}

#[test]
fn a_link_that_holds_no_character_keeps_the_bookmark_it_holds() {
    comes_back_as_it_was("a link of a bookmark alone", &format!("<text:p>see {}{}</text:a>here</text:p>", link("a"), mark("only")));
}

#[test]
fn a_bookmark_at_an_end_of_a_span_that_a_link_holds_stays_inside_the_link() {
    comes_back_as_it_was(
        "a link that is all one span",
        &format!(r#"<text:p>{}{}<text:span text:style-name="T1">bold</text:span>{}</text:a></text:p>"#, link("a"), mark("first"), mark("last")),
    );
    comes_back_as_it_was(
        "a link at the start of a span",
        &format!(r#"<text:p><text:span text:style-name="T1">{}{}x</text:a> more</text:span></text:p>"#, link("a"), mark("first")),
    );
}

#[test]
fn a_bookmark_at_an_end_of_an_element_that_a_link_or_a_paragraph_holds_stays_inside_it() {
    comes_back_as_it_was(
        "elements of a text's metadata in a link",
        &format!("<text:p>{}<text:meta>{}one</text:meta> two <text:meta>three{}</text:meta></text:a></text:p>", link("a"), mark("a"), mark("z")),
    );
    comes_back_as_it_was(
        "a ruby",
        &format!(
            "<text:p><text:ruby><text:ruby-base>{}base</text:ruby-base><text:ruby-text>top{}</text:ruby-text></text:ruby></text:p>",
            mark("a"),
            mark("z")
        ),
    );
}

#[test]
fn a_link_round_exactly_a_field_is_kept_round_it() {
    let number = r#"<text:page-number text:select-page="current">1</text:page-number>"#;
    let count = r#"<text:page-count>3</text:page-count>"#;
    comes_back_as_it_was("a link of a page number alone", &format!("<text:p>page {}{number}</text:a> of many</text:p>", link("a")));
    comes_back_as_it_was("two fields, each in its link", &format!("<text:p>{}{number}</text:a>/{}{count}</text:a></text:p>", link("a"), link("b")));
    comes_back_as_it_was(
        "a link of a field with bookmarks at its ends",
        &format!("<text:p>page {}{}{number}{}</text:a></text:p>", link("a"), mark("first"), mark("last")),
    );
}

#[test]
fn a_bookmark_before_the_layout_white_space_that_ends_a_paragraph_stays_inside_its_link() {
    // White space that lays the file out goes from the end of a paragraph, and a link that holds it ends where the characters do. The comparer takes
    // every blank text of a link as content, so those texts are the only differences of the visit: a mark that left its link would be one of an element.
    for (what, inside) in
        [("a bookmark before the white space", mark("end")), ("one each side of it", format!("{}\n {}", mark("first"), mark("last")))]
    {
        let read = format!("<text:p>{}the quay{inside}\n  </text:a>\n</text:p>", link("a"));
        let (written, found) = visit(&source_of(&drawing(&read))).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(!found.is_empty() && found.iter().all(|d| d.contains("/p[0]/a[0]/#text[") && d.ends_with("] Text")), "{what}: {found:#?}");
        let content = part(&written, "content.xml");
        let kept = inside.replace("\n ", "");
        assert!(content.contains(&format!("<text:p>{}the quay{kept}</text:a></text:p>", link("a"))), "{what}: {content}");
        let (again, found) = visit(&written).unwrap_or_else(|e| panic!("{what}: second visit: {e}"));
        assert!(found.is_empty() && again == written, "{what}: the second visit: {found:#?}");
    }
}
