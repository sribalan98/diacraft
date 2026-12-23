//! What the phases of a save of a VSDX file look at.

use serde_json::json;

use crate::tally::io::{natively_looks, reset};
use crate::{Session, memfs};

/// Files in memory for this thread, until the test ends.
struct InMemory;

impl Drop for InMemory {
    fn drop(&mut self) {
        memfs::use_on_this_thread(false);
    }
}

#[test]
fn a_save_into_its_file_looks_once_through_the_drawing_and_once_through_the_model_of_the_file() {
    memfs::use_on_this_thread(true);
    let _files = InMemory;
    let mut s = Session::isolated();
    let mut run = |id: &str, params: serde_json::Value| s.execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"));
    run("file.new", json!({}));
    run("shape.drop", json!({ "master": "rectangle", "page": 1, "x": 2.0, "y": 2.0 }));
    // A file made from the model alone has no model to compare with, and holds no part as an embedding.
    run("file.save_as", json!({ "path": "/web/1/a.vsdx" }));
    run("shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 2.0 }));
    reset();
    run("file.save", json!({}));
    assert_eq!(natively_looks(), 2);
}
