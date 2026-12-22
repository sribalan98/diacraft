//! What a print covers: the Print view's **Print What**.

use super::{MAX_PRINT_SHAPES, Rect, area_json};
use crate::error::{Result as CmdResult, bad};
use serde_json::{Map, Value, json};

/// What a print covers: the Print view's **Print What**.
#[derive(Clone, Debug, PartialEq)]
pub enum Pages {
    /// **Print All Pages**: every page that prints, the foreground pages, in file order, but not a page that is hidden.
    All,
    /// **Print Current Page**: this one page, whichever kind it is.
    One(u32),
    /// **Custom Print**: the pages numbered `from` to `to` among those [`Pages::All`] covers, counted from 1 (**ours**: the numbers of the pages
    /// that print, so that Custom Print from 1 to their count is Print All Pages). A number past them, or a range that runs backwards, is refused
    /// in words.
    Custom { from: u32, to: u32 },
    /// **Current View**: the part `area` of the page `page`, in its paper inches from its lower left corner (y up): what the window shows of it
    /// (`diacraft_render::print::plan_view`).
    View { page: u32, area: Rect },
    /// **Print Selection**: the shapes `shapes` of the page `page` and nothing else (no other shape, no background page), at their places on
    /// it, on the sheets of the page that what they draw reaches. A member of a group prints with its group (**ours**: the walk draws a top
    /// shape with what is in it). With no shape it is refused in words.
    Selection { page: u32, shapes: Vec<u32> },
}

impl Pages {
    /// The scope that params of `file.print` and `file.print_preview` name: `scope` (`all`, `current`, `view`, `selection` or `custom`) with
    /// the params it needs (`page`; `view` as `{left, bottom, right, top}`; `shapes`; `from` and `to`) and no other. With no `scope`, `page`
    /// alone is Print Current Page and nothing is Print All Pages, as before scopes were.
    pub(crate) fn from_params(p: &Value, cmd: &str) -> CmdResult<Pages> {
        let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
        let whole = |key: &str| -> CmdResult<Option<u32>> {
            match p.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(v) => {
                    v.as_u64().and_then(|n| u32::try_from(n).ok()).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number")))
                }
            }
        };
        let scope = match p.get("scope") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) => Some(s.as_str()),
            Some(_) => return Err(bad(cmd, "`scope` must be all, current, view, selection or custom")),
        };
        // The params each scope takes; any other is refused, so that a mistyped scope's params are not silently left out.
        let takes: &[&str] = match scope {
            None => &["page"],
            Some("all") => &[],
            Some("current") => &["page"],
            Some("view") => &["page", "view"],
            Some("selection") => &["page", "shapes"],
            Some("custom") => &["from", "to"],
            Some(_) => return Err(bad(cmd, "`scope` must be all, current, view, selection or custom")),
        };
        for key in ["page", "view", "shapes", "from", "to"] {
            if given(key) && !takes.contains(&key) {
                let which = scope.unwrap_or("left out, which prints every page or the page named,");
                return Err(bad(cmd, format!("`{key}` is not a param of the scope {which}")));
            }
        }
        let page = |what: &str| whole("page")?.ok_or_else(|| bad(cmd, format!("{what} needs `page`, the ID of the page")));
        Ok(match scope {
            None => whole("page")?.map_or(Pages::All, Pages::One),
            Some("all") => Pages::All,
            Some("current") => Pages::One(page("the scope current")?),
            Some("custom") => match (whole("from")?, whole("to")?) {
                (Some(from), Some(to)) => Pages::Custom { from, to },
                _ => return Err(bad(cmd, "the scope custom needs `from` and `to`, the first and the last page to print, counted from 1")),
            },
            Some("view") => {
                let page = page("the scope view")?;
                let Some(Value::Object(view)) = p.get("view") else {
                    return Err(bad(cmd, "the scope view needs `view`, the part in view as {left, bottom, right, top} in inches"));
                };
                let side = |key: &str| {
                    view.get(key)
                        .and_then(Value::as_f64)
                        .filter(|n| n.is_finite())
                        .ok_or_else(|| bad(cmd, format!("`view` must hold `{key}`, a number of inches from the page's lower left corner")))
                };
                if let Some(other) = view.keys().find(|k| !["left", "bottom", "right", "top"].contains(&k.as_str())) {
                    return Err(bad(cmd, format!("`view` holds left, bottom, right and top, and not `{}`", crate::shown(other, 32))));
                }
                Pages::View { page, area: Rect::new(side("left")?, side("bottom")?, side("right")?, side("top")?) }
            }
            Some(_) => {
                let page = page("the scope selection")?;
                let Some(Value::Array(items)) = p.get("shapes") else {
                    return Err(bad(cmd, "the scope selection needs `shapes`, the IDs of the shapes to print"));
                };
                if items.len() > MAX_PRINT_SHAPES {
                    return Err(bad(cmd, format!("`shapes` holds at most {MAX_PRINT_SHAPES} IDs")));
                }
                let shapes = items
                    .iter()
                    .map(|v| {
                        v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(cmd, "`shapes` must be whole numbers, the IDs of shapes"))
                    })
                    .collect::<CmdResult<Vec<u32>>>()?;
                Pages::Selection { page, shapes }
            }
        })
    }

    /// The params of `file.print` and `file.print_preview` that name this scope: what `Pages::from_params` reads back.
    pub fn params(&self) -> Map<String, Value> {
        let mut map = Map::new();
        match self {
            Pages::All => {
                map.insert("scope".to_owned(), json!("all"));
            }
            Pages::One(page) => {
                map.insert("scope".to_owned(), json!("current"));
                map.insert("page".to_owned(), json!(page));
            }
            Pages::Custom { from, to } => {
                map.insert("scope".to_owned(), json!("custom"));
                map.insert("from".to_owned(), json!(from));
                map.insert("to".to_owned(), json!(to));
            }
            Pages::View { page, area } => {
                map.insert("scope".to_owned(), json!("view"));
                map.insert("page".to_owned(), json!(page));
                map.insert("view".to_owned(), area_json(*area));
            }
            Pages::Selection { page, shapes } => {
                map.insert("scope".to_owned(), json!("selection"));
                map.insert("page".to_owned(), json!(page));
                map.insert("shapes".to_owned(), json!(shapes));
            }
        }
        map
    }

    /// The word of the scope, as `scope` and the Print view's state give it.
    pub fn word(&self) -> &'static str {
        match self {
            Pages::All => "all",
            Pages::One(_) => "current",
            Pages::Custom { .. } => "custom",
            Pages::View { .. } => "view",
            Pages::Selection { .. } => "selection",
        }
    }
}
