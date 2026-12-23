//! What a headless backend says of params it refuses: the words a client reads.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::headless_call;

fn refusal(method: &str, params: Value) -> String {
    headless_call(&mut Session::new(), method, &params).unwrap_err()
}

#[test]
fn a_refused_engine_execute_says_what_it_needs_in_the_headless_words() {
    let needs = "`engine.execute` needs a text `command`: the id of the command to run";
    for params in [Value::Null, json!({}), json!({"command": 5})] {
        assert_eq!(refusal("engine.execute", params), needs);
    }
    assert_eq!(refusal("engine.execute", json!({"command": "page.add", "params": [1]})), "`engine.execute`: `params` must be an object");
    // A key the method does not take is told of before the command is looked at.
    assert_eq!(refusal("engine.execute", json!({"extra": 1})), "unknown key `extra`; `engine.execute` takes: command, params");
    assert_eq!(refusal("engine.execute", json!([1])), "`engine.execute`: params must be an object");
}

#[test]
fn a_method_that_takes_nothing_says_so_in_the_headless_words() {
    assert_eq!(refusal("engine.commands", json!({"extra": 1})), "unknown key `extra`; `engine.commands` takes: nothing");
    let long = "a".repeat(100);
    assert_eq!(refusal("engine.commands", json!({ long: 1 })), format!("unknown key `{}…`; `engine.commands` takes: nothing", "a".repeat(64)));
}
