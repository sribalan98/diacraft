use super::*;

/// Two drawings with the same revision, page and selected shape id: the container view is read again for the drawing that replaced the other.
#[test]
fn the_container_view_is_read_again_when_another_drawing_has_the_same_revision_page_and_selection() {
    let drawing = |style: &str| {
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        session.execute("container.add", &json!({"style": style, "x": 4.0, "y": 3.0})).unwrap();
        session
    };
    let first = drawing("strip");
    let second = drawing("tint-strip");
    assert_eq!(first.revision(), second.revision(), "the two drawings have the same revision");
    let mut app = DiacraftApp::new(first, None);
    app.select(&[1]);
    app.refresh_container_view();
    assert_eq!(app.ui.container.containers.first().and_then(|c| c.style.as_deref()), Some("strip"));
    app.session = second;
    app.drawing_replaced();
    app.select(&[1]);
    app.refresh_container_view();
    assert_eq!(app.ui.container.containers.first().and_then(|c| c.style.as_deref()), Some("tint-strip"));
}
