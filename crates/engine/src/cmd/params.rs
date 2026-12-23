//! Reading the params of the editing commands (`shape.*`, `connector.*`): numbers, shape ids, pages and the ends of a connector.
//!
//! Params are hostile (`AGENTS.md`): a number is finite, an array is capped, and an object holds only the keys that are named.

use std::fmt::Display;

use diacraft_doc::Document;
use serde_json::{Map, Value};

use crate::Session;
use crate::draw::{self, End};
use crate::error::{EngineError, Result, bad, failed, shown};
use crate::formatting::Rgb;

/// Most shape ids one command takes: as many as the window reads of a page, so that a command takes a whole selection ([`draw::MAX_SHAPES_NAMED`]).
pub(super) const MAX_IDS: usize = draw::MAX_SHAPES_NAMED;

/// Refuses a key of `map` that `keys` does not name, as ``{what} has an unknown key `{key}`; {takes}``. An entry of a list and a nested object hold only the keys that are named,
/// as the call itself does.
pub(super) fn known_keys(map: &Map<String, Value>, keys: &[&str], what: impl Display, takes: impl Display, cmd: &str) -> Result<()> {
    match map.keys().find(|key| !keys.contains(&key.as_str())) {
        None => Ok(()),
        Some(unknown) => Err(bad(cmd, format!("{what} has an unknown key `{}`; {takes}", shown(unknown)))),
    }
}

/// The number `p` gives for `key`, which it must give: finite.
pub(super) fn required_number(p: &Value, key: &str, cmd: &str) -> Result<f64> {
    required_number_of(p.get(key), key, cmd)
}

/// The number a member gives for `key`, which it must give: finite.
pub(super) fn required_number_of(value: Option<&Value>, key: &str, cmd: &str) -> Result<f64> {
    number_of(value, key, cmd)?.ok_or_else(|| bad(cmd, format!("missing `{key}`")))
}

/// The number `p` gives for `key`, if it gives one: finite.
pub(super) fn optional_number(p: &Value, key: &str, cmd: &str) -> Result<Option<f64>> {
    number_of(p.get(key), key, cmd)
}

fn number_of(value: Option<&Value>, key: &str, cmd: &str) -> Result<Option<f64>> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() => Ok(Some(n)),
            _ => Err(bad(cmd, format!("`{key}` must be a number"))),
        },
    }
}

fn whole_of(value: &Value, key: &str, cmd: &str) -> Result<u32> {
    value.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number from 0 to {}", u32::MAX)))
}

/// The whole number `p` gives for `key`, if it gives one.
pub(super) fn optional_whole(p: &Value, key: &str, cmd: &str) -> Result<Option<u32>> {
    optional_whole_of(p.get(key), key, cmd)
}

/// The whole number a member gives for `key`, if it gives one.
pub(super) fn optional_whole_of(value: Option<&Value>, key: &str, cmd: &str) -> Result<Option<u32>> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(v) => whole_of(v, key, cmd).map(Some),
    }
}

/// The count `p` gives for `key`, if it gives one: a whole number no higher than `most`, which is the most the command documents.
pub(super) fn optional_count(p: &Value, key: &str, most: usize, cmd: &str) -> Result<Option<usize>> {
    let Some(given) = optional_whole(p, key, cmd)? else {
        return Ok(None);
    };
    match usize::try_from(given) {
        Ok(count) if count <= most => Ok(Some(count)),
        _ => Err(bad(cmd, format!("`{key}` must be a whole number from 0 to {most}"))),
    }
}

/// The truth `p` gives for `key`, if it gives one: `true` or `false`, and `null` is none.
pub(super) fn optional_bool(p: &Value, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// A colour as `#RRGGBB`, if `p` gives one.
pub(super) fn optional_colour(p: &Value, key: &str, cmd: &str) -> Result<Option<Rgb>> {
    let Some(text) = super::optional_text(p, key, cmd)? else { return Ok(None) };
    Rgb::parse(text).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a colour like #3C78D8; not `{}`", shown(text))))
}

/// The name of the undo step `p` gives as `label`, or `default` when it gives none: text that passes the rule for names.
pub(super) fn optional_label(p: &Value, cmd: &str, default: &str) -> Result<String> {
    match super::optional_text(p, "label", cmd)? {
        Some(given) => {
            diacraft_doc::check_text(given).map_err(|problem| bad(cmd, format!("`label` {problem}")))?;
            Ok(given.to_owned())
        }
        None => Ok(default.to_owned()),
    }
}

/// The range of characters `p` gives as `start` and `end`: both or neither, whole numbers.
pub(super) fn optional_range(p: &Value, cmd: &str) -> Result<Option<(usize, usize)>> {
    let to_usize = |n: u32| usize::try_from(n).map_err(|_| bad(cmd, "`start` and `end` are too large"));
    match (optional_whole(p, "start", cmd)?, optional_whole(p, "end", cmd)?) {
        (None, None) => Ok(None),
        (Some(start), Some(end)) => Ok(Some((to_usize(start)?, to_usize(end)?))),
        _ => Err(bad(cmd, "`start` and `end` go together: give both or neither")),
    }
}

/// The shape ids `p` gives for `key`: a non-empty array of whole numbers, at most [`MAX_IDS`].
pub(super) fn required_ids(p: &Value, key: &str, cmd: &str) -> Result<Vec<u32>> {
    let Some(Value::Array(items)) = p.get(key) else {
        return Err(bad(cmd, format!("`{key}` must be an array of shape ids")));
    };
    if items.is_empty() || items.len() > MAX_IDS {
        return Err(bad(cmd, format!("`{key}` must hold between 1 and {MAX_IDS} shape ids")));
    }
    items.iter().map(|v| whole_of(v, key, cmd)).collect()
}

/// The shape ids `p` lists under `key`, for a command that only compares them with others: none when it is left out, `null` or empty, each a whole number else. A list of more than [`MAX_IDS`]
/// is read as none, since no command of this program names so many shapes at once.
pub(super) fn listed_ids(p: &Value, key: &str, cmd: &str) -> Result<Vec<u32>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            let ids = items.iter().map(|v| whole_of(v, key, cmd)).collect::<Result<Vec<u32>>>()?;
            Ok(if ids.len() > MAX_IDS { Vec::new() } else { ids })
        }
        Some(_) => Err(bad(cmd, format!("`{key}` must be an array of shape ids"))),
    }
}

/// The page a command works on: the one named, or else the first page holding every one of `ids` (the pages that are not backgrounds before the backgrounds, as the tabs show them), or else the first page that is not a background. **Each page is walked once for all the `ID`s** (`draw::page_holding`):
/// a search for each by `Document::find_shape` walks a page from the top for each, so 4,096 names on a page of 30,000 shapes are 58 million visits.
pub(super) fn page_for(doc: &Document, named: Option<u32>, ids: &[u32], cmd: &str) -> Result<u32> {
    draw::page_holding(doc, named, ids).ok_or_else(|| bad(cmd, "the document has no pages"))
}

/// The page a command works on: the one named, else the first page holding all `ids`.
pub(super) fn target_page(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document_or(cmd)?;
    page_for(doc, named, ids, cmd)
}

/// The page a command works on: the one named, else the first that is not a background.
pub(super) fn page_or_first(s: &Session, p: &Value, cmd: &str) -> Result<u32> {
    let doc = s.document_or(cmd)?;
    match optional_whole(p, "page", cmd)? {
        Some(id) if doc.page(id).is_some() => Ok(id),
        Some(id) => Err(bad(cmd, format!("there is no page {id}"))),
        None => doc.first_foreground_page().map(|page| page.id).ok_or_else(|| bad(cmd, "the document has no pages")),
    }
}

/// An end of a connector: `{id, point?}` for a shape, `{id, x, y}` for a place on a connector or a line, or `{x, y}` for a place (paper inches, turned into drawing units by `k`).
pub(super) fn end_of(p: &Value, key: &str, cmd: &str, k: f64) -> Result<End> {
    let Some(Value::Object(map)) = p.get(key) else {
        return Err(bad(
            cmd,
            format!(
                "`{key}` must be an object: {{id, point}} for a shape, {{id, x, y}} for a place on a connector or a line, or {{x, y}} for a place"
            ),
        ));
    };
    known_keys(map, &["id", "point", "x", "y"], format_args!("`{key}`"), "it takes id and point, id with x and y, or x and y", cmd)?;
    let has_shape = map.get("id").is_some_and(|v| !v.is_null());
    let has_place = map.get("x").is_some_and(|v| !v.is_null()) || map.get("y").is_some_and(|v| !v.is_null());
    let has_point = map.get("point").is_some_and(|v| !v.is_null());
    let place = || -> Result<(f64, f64)> { Ok((required_number_of(map.get("x"), "x", cmd)?, required_number_of(map.get("y"), "y", cmd)?)) };
    match (has_shape, has_place) {
        (true, false) => {
            let id = whole_of(map.get("id").unwrap_or(&Value::Null), "id", cmd)?;
            let point = map.get("point").filter(|v| !v.is_null()).map(|v| whole_of(v, "point", cmd)).transpose()?;
            Ok(End::Shape { id, point })
        }
        (true, true) if !has_point => {
            let id = whole_of(map.get("id").unwrap_or(&Value::Null), "id", cmd)?;
            let (x, y) = place()?;
            Ok(End::Along { id, x: x * k, y: y * k })
        }
        (false, true) if !map.contains_key("point") => {
            let (x, y) = place()?;
            Ok(End::Point { x: x * k, y: y * k })
        }
        _ => Err(bad(
            cmd,
            format!(
                "`{key}` must be {{id, point}} for a shape, {{id, x, y}} for a place on a connector or a line, or {{x, y}} for a place, and not a mix of them"
            ),
        )),
    }
}

/// Drawing units per paper inch on a page.
pub(super) fn units_per_inch(doc: &Document, page: u32) -> f64 {
    draw::units_per_inch(doc, page)
}

/// Drawing units per paper inch on a page.
pub(super) fn page_scale(s: &Session, page: u32) -> f64 {
    s.document().map_or(1.0, |doc| units_per_inch(doc, page))
}

/// The refusal for a file that was not read.
pub(super) fn file_problem(cmd: &str, error: crate::file::FileError) -> EngineError {
    match error {
        crate::file::FileError::NotFound | crate::file::FileError::NotAFile => bad(cmd, error.to_string()),
        other => failed(cmd, other.to_string()),
    }
}
