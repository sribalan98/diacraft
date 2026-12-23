//! The checks of a control request's params, in the words of the caller.

use std::borrow::Cow;

use serde_json::{Map, Value};

use crate::shown;

/// The most characters of a key a refusal repeats.
const MOST_KEY: usize = 64;

/// The words in which a caller of [`execute_args`] and [`only_keys`] refuses params, where the window's words and the headless server's differ.
#[derive(Debug, Clone, Copy)]
pub struct ParamWords {
    /// What `engine.execute` says `command` must be, as in "needs a `command_type` `command`".
    pub command_type: &'static str,
    /// What follows the method's name when it takes no parameter and was given one.
    pub takes_none: &'static str,
}

/// What `engine.execute` runs: the command's id and its params (`{}` when none were given), the params borrowed from the
/// request as they are: a request can be megabytes, and this runs on the thread the window is drawn by.
pub fn execute_args<'a>(params: &'a Map<String, Value>, words: &ParamWords) -> Result<(&'a str, Cow<'a, Value>), String> {
    only_keys(params, "engine.execute", &["command", "params"], words)?;
    let Some(Value::String(command)) = params.get("command") else {
        return Err(format!("`engine.execute` needs a {} `command`: the id of the command to run", words.command_type));
    };
    let command_params = match params.get("params") {
        None | Some(Value::Null) => Cow::Owned(Value::Object(Map::new())),
        Some(object @ Value::Object(_)) => Cow::Borrowed(object),
        Some(_) => return Err("`engine.execute`: `params` must be an object".to_owned()),
    };
    Ok((command, command_params))
}

/// Fails on a key the method does not take, and says what it takes.
pub fn only_keys(params: &Map<String, Value>, method: &str, allowed: &[&str], words: &ParamWords) -> Result<(), String> {
    match params.keys().find(|k| !allowed.contains(&k.as_str())) {
        None => Ok(()),
        Some(key) if allowed.is_empty() => Err(format!("unknown key `{}`; `{method}` {}", shown(key, MOST_KEY), words.takes_none)),
        Some(key) => Err(format!("unknown key `{}`; `{method}` takes: {}", shown(key, MOST_KEY), allowed.join(", "))),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/execute_args/tests.rs"]
mod tests;
