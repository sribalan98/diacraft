use super::*;

#[test]
fn a_background_name_avoids_a_pages_universal_name_too() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session
        .edit_if("test", |doc| {
            let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap());
            page.name_u = Some(std::sync::Arc::from("Background-1"));
            Ok(((), true))
        })
        .unwrap();
    assert_eq!(background_name(session.document().unwrap()), "Background-2");
}

#[test]
fn a_page_setup_problem_shows_its_words_and_no_debug_text() {
    let doc = diacraft_testkit::build::DocBuilder::new()
        .page(1, diacraft_testkit::build::PageBuilder::new().cell("PageWidth", "0").cell("PageHeight", "8.5"))
        .build();
    let session = diacraft_engine::Session::with_test_document(doc).unwrap();
    let mut app = DiacraftApp::new(session, None);
    let error = app.open_page_setup(DialogTab::PageProperties, Some(1)).unwrap_err().to_string();
    assert!(error.contains("the page has no size: PageWidth and PageHeight must be more than 0"), "{error}");
    assert!(!error.contains("Problem {"), "{error}");
    assert!(!error.contains("bad_params"), "{error}");
    assert!(!error.contains("code:"), "{error}");
}
