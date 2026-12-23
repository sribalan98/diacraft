//! `swimlane.info`: the query answers for the shapes it is given.

use serde_json::json;

use crate::draw::container::swimlane::{ids, made};
use crate::snapshot;

#[test]
fn swimlane_info_refuses_an_id_that_names_no_shape_of_the_page() {
    let (mut s, r) = made("horizontal");
    let lane = ids(&r["lanes"])[0];
    let before = snapshot(&s);
    let e = s.execute("swimlane.info", &json!({"ids": [lane, 999_999]})).expect_err("an id that names no shape is refused");
    let words = e.to_string();
    assert!(words.contains("has no shape") && words.contains("999999"), "{words}");
    assert_eq!(snapshot(&s), before);
}
