use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;

fn two_pages() -> diacraft_doc::Document {
    let page =
        |name: &str| PageBuilder::new().name(name).cell("PageWidth", "4").cell("PageHeight", "3").cell("PageScale", "1").cell("DrawingScale", "1");
    DocBuilder::new().page(1, page("One")).page(2, page("Two")).build()
}

#[test]
fn a_presentation_past_its_time_bound_fails_in_words_and_writes_no_bytes() {
    let doc = two_pages();
    let request = Request { pick: Pick::All, at: None, max_time: Duration::ZERO };
    match make(&doc, &mut diacraft_render::Renderer::new(), &request) {
        Err(Failure::Failed(why)) => assert!(why.contains("the presentation took more than 0 seconds"), "{why}"),
        other => panic!("expected a failure in words, got {other:?}"),
    }
}

#[test]
fn a_presentation_with_the_default_time_bound_exports_every_page() {
    assert_eq!(crate::webpage::MAX_EXPORT_TIME, Duration::from_secs(600));
    let doc = two_pages();
    let request = Request { pick: Pick::All, at: None, max_time: crate::webpage::MAX_EXPORT_TIME };
    let made = make(&doc, &mut diacraft_render::Renderer::new(), &request).expect("exports");
    assert_eq!(made.pages.len(), 2);
    assert!(made.bytes.starts_with(b"PK"));
}
