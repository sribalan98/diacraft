//! The session's history and what it tells the process it holds (`Session::set_history_limits`, `Session::publish_held`).

use serde_json::json;

use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, run};

/// **The process is told what the session holds after anything that moved the count** (`Session::publish_held`: "after anything that moved the count (an edit, an undo, a redo, a group,
/// a failed command put back, an open, a save)"). Lower limits of the history let the oldest steps go and take what they free from the count (`Session::set_history_limits`), and the
/// process must be told that too, or a read of another file is given less room than is free.
#[test]
fn lower_limits_of_the_history_tell_the_process_what_the_steps_they_let_go_of_freed() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    for k in 0..12 {
        run(&mut s, "shape.set_text", json!({ "id": id, "text": format!("{k}{}", "x".repeat(20_000)) }));
    }
    assert_eq!(s.published_held(), s.model_held().unwrap_or(0), "the process is told the count after the edits");
    let before = s.model_held().unwrap_or(0);
    s.set_history_limits(8, 0);
    assert!(s.model_held().unwrap_or(0) < before, "the steps let go of freed their texts: {before} then {:?}", s.model_held());
    assert_eq!(s.published_held(), s.model_held().unwrap_or(0), "the process is told what the history let go of");
}
