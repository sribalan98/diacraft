//! A refusal of `page.relayout` cuts the text it repeats short.

use serde_json::json;

use crate::blank_session;
use crate::draw::shapes::edit::drop_shape;

#[test]
fn a_long_layout_choice_is_refused_in_short_words() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let long = "x".repeat(70_000);
    for params in [
        json!({"style": long.clone()}),
        json!({"style": long.clone(), "direction": "top_to_bottom"}),
        json!({"direction": long.clone()}),
        json!({"style": "hierarchy", "alignment": long}),
    ] {
        let error = s.execute("page.relayout", &params).unwrap_err().to_string();
        assert!(error.len() < 400, "{} bytes: {error}", error.len());
    }
}
