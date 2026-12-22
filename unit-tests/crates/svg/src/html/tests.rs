use diacraft_render::export::export_limits;

use super::*;
use crate::html::html_options::MAX_EXPORT_TIME;

#[test]
fn an_address_is_taken_only_of_the_schemes_a_click_follows_and_the_anchors_of_the_file() {
    for yes in ["https://example.org/a?b=1&c=2", "http://x.y", "ftp://h/f", "FTPS://h/f", "mailto:a@b.c?subject=hi", "#page-3", "#shape-3-17"] {
        assert!(allowed_href(yes), "{yes}");
    }
    for no in [
        "",
        "#",
        "javascript:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "//host/x",
        "https://",
        "https://a b",
        "https://a\"b",
        "https://a<b",
        "https://a\\b",
        "https://a\u{7}b",
        "#a b",
        "#page_3",
        "mailto:",
    ] {
        assert!(!allowed_href(no), "{no:?}");
    }
    assert!(!allowed_href(&format!("https://{}", "a".repeat(9_000))));
}

#[test]
fn a_language_is_a_tag_of_letters_digits_and_hyphens() {
    assert_eq!(lang_attr(Some("pt-BR")), Some("pt-BR"));
    assert_eq!(lang_attr(Some(" en ")), Some("en"));
    let long = "a".repeat(40);
    for bad in ["", "9x", "en\"onload=1", "en US", long.as_str()] {
        assert_eq!(lang_attr(Some(bad)), None, "{bad:?}");
    }
    assert_eq!(lang_attr(None), None);
}

#[test]
fn a_long_cell_is_cut_where_a_character_ends() {
    let long = "é".repeat(MAX_CELL_CHARS + 5);
    let cut = cell(&long);
    assert_eq!(cut.chars().count(), MAX_CELL_CHARS + 1);
    assert!(cut.ends_with('…'));
    assert_eq!(cell("short"), "short");
}

fn two_pages() -> (Document, Vec<HtmlPage>) {
    let page = |name: &str| {
        diacraft_testkit::build::PageBuilder::new()
            .name(name)
            .cell("PageWidth", "4")
            .cell("PageHeight", "3")
            .cell("PageScale", "1")
            .cell("DrawingScale", "1")
    };
    let doc = diacraft_testkit::build::DocBuilder::new().page(1, page("One")).page(2, page("Two")).build();
    let pages = vec![HtmlPage { id: 1, name: "One".to_owned(), data: Vec::new() }, HtmlPage { id: 2, name: "Two".to_owned(), data: Vec::new() }];
    (doc, pages)
}

#[test]
fn a_web_page_past_its_time_bound_fails_in_words_and_writes_no_bytes() {
    let (doc, pages) = two_pages();
    let options = HtmlOptions { max_time: std::time::Duration::ZERO, ..HtmlOptions::default() };
    match export_html(&mut Renderer::new(), &doc, &pages, &Arc::new(HtmlLinks::new()), &options, export_limits()) {
        Err(ExportError::TooLarge(why)) => assert!(why.contains("the web page took more than 0 seconds"), "{why}"),
        other => panic!("expected TooLarge, got {other:?}"),
    }
}

#[test]
fn a_web_page_with_the_default_time_bound_exports_every_page() {
    assert_eq!(HtmlOptions::default().max_time, MAX_EXPORT_TIME);
    assert_eq!(MAX_EXPORT_TIME, std::time::Duration::from_secs(600));
    let (doc, pages) = two_pages();
    let made =
        export_html(&mut Renderer::new(), &doc, &pages, &Arc::new(HtmlLinks::new()), &HtmlOptions::default(), export_limits()).expect("exports");
    let html = String::from_utf8(made.bytes).expect("UTF-8");
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert_eq!(html.matches("<section ").count(), 2);
}
