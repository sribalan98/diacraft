//! The phases of `window.find`: reading its params, setting the dialog and running its action.

use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value};

use super::{Action, FIELD_CHARS, Mode, Scope};
use crate::app::DiacraftApp;

/// The params of `window.find`, as the command read them.
#[derive(Default)]
pub(super) struct FindParams {
    pub(super) close: bool,
    pub(super) mode: Option<Mode>,
    pub(super) scope: Option<Scope>,
    pub(super) places: Option<[bool; 4]>,
    pub(super) action: Option<Action>,
    pub(super) what: Option<String>,
    pub(super) with: Option<String>,
    pub(super) match_case: Option<bool>,
    pub(super) whole_words: Option<bool>,
}

impl DiacraftApp {
    /// Opens the dialog and sets the fields the params name.
    pub(super) fn apply_find_params(&mut self, params: FindParams) {
        let mode = match params.mode {
            Some(mode) => mode,
            None => self.ui.find.dialog.as_ref().map_or(Mode::Find, |d| d.mode),
        };
        self.open_find_dialog(mode);
        if let Some(d) = self.ui.find.dialog.as_mut() {
            d.mode = mode;
            if let Some(what) = params.what {
                d.what = what;
                d.current = None;
            }
            if let Some(with) = params.with {
                d.with = with;
            }
            if let Some(scope) = params.scope {
                d.scope = scope;
                d.current = None;
            }
            if let Some([text, data, name, user]) = params.places {
                (d.in_text, d.in_data, d.in_name, d.in_user) = (text, data, name, user);
                d.current = None;
            }
            if let Some(case) = params.match_case {
                d.match_case = case;
                d.current = None;
            }
            if let Some(whole) = params.whole_words {
                d.whole_words = whole;
                d.current = None;
            }
        }
    }

    /// Does what the action asks: Find Next, Replace or Replace All.
    pub(super) fn run_find_action(&mut self, action: Option<Action>) {
        match action {
            Some(Action::Next) => self.find_next(),
            Some(Action::Replace) => self.replace_current(),
            Some(Action::ReplaceAll) => self.replace_all(),
            None => {}
        }
    }
}

/// The params of `window.find`, or the refusal. Closing closes without reading the rest.
pub(super) fn find_params(p: &Map<String, Value>) -> Result<FindParams> {
    const ID: &str = "window.find";
    let bad = |msg: String| EngineError::BadParams { cmd: ID.to_owned(), msg };
    if matches!(p.get("close"), Some(Value::Bool(true))) {
        return Ok(FindParams { close: true, ..FindParams::default() });
    }
    let text_of = |key: &str| -> Result<Option<String>> {
        match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(s)) if s.chars().count() <= FIELD_CHARS => Ok(Some(s.clone())),
            Some(Value::String(_)) => Err(bad(format!("`{key}` must be at most {FIELD_CHARS} characters"))),
            Some(_) => Err(bad(format!("`{key}` must be text"))),
        }
    };
    let flag_of = |key: &str| -> Result<Option<bool>> {
        match p.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => Err(bad(format!("`{key}` must be true or false"))),
        }
    };
    let mode = match text_of("mode")? {
        None => None,
        Some(word) => Some(Mode::from_name(&word).ok_or_else(|| bad("`mode` must be find or replace".to_owned()))?),
    };
    let scope = match text_of("scope")? {
        None => None,
        Some(word) => Some(Scope::from_name(&word).ok_or_else(|| bad("`scope` must be selection, page or all".to_owned()))?),
    };
    let places: Option<[bool; 4]> = match p.get("in") {
        None | Some(Value::Null) => None,
        Some(Value::Array(items)) => {
            let mut on = [false; 4];
            for item in items {
                match item.as_str() {
                    Some("text") => on[0] = true,
                    Some("shape_data") => on[1] = true,
                    Some("shape_name") => on[2] = true,
                    Some("user_cell") => on[3] = true,
                    _ => return Err(bad("`in` holds text, shape_data, shape_name or user_cell".to_owned())),
                }
            }
            Some(on)
        }
        Some(_) => return Err(bad("`in` must be an array of text, shape_data, shape_name or user_cell".to_owned())),
    };
    let action = match text_of("action")? {
        None => None,
        Some(word) => Some(Action::from_name(&word).ok_or_else(|| bad("`action` must be next, replace or replace_all".to_owned()))?),
    };
    let (what, with, case, whole) = (text_of("what")?, text_of("with")?, flag_of("match_case")?, flag_of("whole_words")?);
    Ok(FindParams { close: false, mode, scope, places, action, what, with, match_case: case, whole_words: whole })
}
