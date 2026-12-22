//! The shared checks of a control request's params: what they refuse, in the caller's words, and what they hand back without copying.

use serde_json::{Value, json};

use super::{ParamWords, execute_args, only_keys};

/// Words that are neither the window's nor the headless server's, so that a text built from anything else is seen.
const WORDS: ParamWords = ParamWords { command_type: "made-up", takes_none: "wants none" };

fn refusal(params: Value) -> String {
    execute_args(params.as_object().unwrap(), &WORDS).map(|_| ()).unwrap_err()
}

#[test]
fn engine_execute_hands_back_the_command_and_the_requests_own_params() {
    let request = json!({"command": "command.batch", "params": {"commands": [{"command": "page.add"}]}});
    let map = request.as_object().unwrap();
    let (command, params) = execute_args(map, &WORDS).unwrap();
    assert_eq!(command, "command.batch");
    let params: &Value = &params;
    assert!(std::ptr::eq(params, &map["params"]), "the command's params were copied");
}

#[test]
fn absent_or_null_command_params_are_an_empty_object() {
    for request in [json!({"command": "page.add"}), json!({"command": "page.add", "params": null})] {
        let (command, params) = execute_args(request.as_object().unwrap(), &WORDS).unwrap();
        assert_eq!((command, &*params), ("page.add", &json!({})));
    }
}

#[test]
fn a_command_that_is_not_there_or_not_a_string_is_refused_in_the_callers_words() {
    let needs = "`engine.execute` needs a made-up `command`: the id of the command to run";
    for request in [json!({}), json!({"command": 5}), json!({"command": null, "params": {}})] {
        assert_eq!(refusal(request), needs);
    }
}

#[test]
fn command_params_that_are_not_an_object_are_refused() {
    for params in [json!(1), json!("x"), json!([1]), json!(true)] {
        assert_eq!(refusal(json!({"command": "page.add", "params": params})), "`engine.execute`: `params` must be an object");
    }
}

#[test]
fn a_key_engine_execute_does_not_take_is_named_before_the_command_is_looked_at() {
    assert_eq!(refusal(json!({"extra": 1})), "unknown key `extra`; `engine.execute` takes: command, params");
}

#[test]
fn a_method_says_which_keys_it_takes() {
    let request = json!({"prefix": "a", "extra": 1});
    let map = request.as_object().unwrap();
    assert_eq!(only_keys(map, "ui.elements", &["prefix", "extra"], &WORDS), Ok(()));
    assert_eq!(only_keys(map, "ui.elements", &["prefix"], &WORDS).unwrap_err(), "unknown key `extra`; `ui.elements` takes: prefix");
    assert_eq!(only_keys(map, "app.quit", &[], &WORDS).unwrap_err(), "unknown key `extra`; `app.quit` wants none");
}

#[test]
fn an_unknown_key_is_escaped_and_cut_at_64_characters() {
    let long = json!({ "a".repeat(100): 1 });
    let refused = only_keys(long.as_object().unwrap(), "app.quit", &[], &WORDS).unwrap_err();
    assert_eq!(refused, format!("unknown key `{}…`; `app.quit` wants none", "a".repeat(64)));
    let control = json!({"a\nb": 1});
    let refused = only_keys(control.as_object().unwrap(), "app.quit", &[], &WORDS).unwrap_err();
    assert_eq!(refused, "unknown key `a\\nb`; `app.quit` wants none");
}
