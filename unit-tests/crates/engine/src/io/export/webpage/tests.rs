use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;

fn two_pages() -> diacraft_doc::Document {
    let page =
        |name: &str| PageBuilder::new().name(name).cell("PageWidth", "4").cell("PageHeight", "3").cell("PageScale", "1").cell("DrawingScale", "1");
    DocBuilder::new().page(1, page("One")).page(2, page("Two")).build()
}

#[test]
fn a_web_page_past_its_time_bound_fails_in_words_and_writes_no_bytes() {
    let doc = two_pages();
    let request = Request { pick: Pick::All, title: "plan", details: false, text: TextMode::AsText, max_time: Duration::ZERO };
    match make(&doc, &mut diacraft_render::Renderer::new(), &request) {
        Err(Failure::Failed(why)) => assert!(why.contains("the web page took more than 0 seconds"), "{why}"),
        other => panic!("expected a failure in words, got {other:?}"),
    }
}

#[test]
fn a_web_page_with_the_default_time_bound_exports_every_page() {
    assert_eq!(MAX_EXPORT_TIME, Duration::from_secs(600));
    let doc = two_pages();
    let request = Request { pick: Pick::All, title: "plan", details: false, text: TextMode::AsText, max_time: MAX_EXPORT_TIME };
    let made = make(&doc, &mut diacraft_render::Renderer::new(), &request).expect("exports");
    assert_eq!(made.pages.len(), 2);
    let html = String::from_utf8(made.bytes).expect("UTF-8");
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert_eq!(html.matches("<section ").count(), 2);
}

#[test]
fn a_missing_page_id_is_named_in_the_order_the_caller_gave_the_ids() {
    let doc = two_pages();
    match pick_pages(&doc, Pick::Only(&[90, 80, 70])) {
        Err(Failure::Bad(why)) => assert_eq!(why, "no page has id 90"),
        other => panic!("expected a refusal naming page 90, got {other:?}"),
    }
}

#[test]
fn a_web_page_whose_drawing_met_a_bug_is_a_bug_and_not_a_page_that_could_not_be_written() {
    let bug = export_failure(&ExportError::Bug("a frame that met a bug".to_owned()), str::to_owned);
    assert_eq!(bug, Failure::Bug("drawing the page failed: a frame that met a bug".to_owned()));
    let refused = export_failure(&ExportError::NoPageSize, str::to_owned);
    assert_eq!(refused, Failure::Failed("the page has no size, so there is nothing to export".to_owned()));
}
