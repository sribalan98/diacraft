//! The browser's asynchronous clipboard.

use js_sys::{Array, Object, Reflect};
use wasm_bindgen::{JsCast as _, JsValue};

use crate::clipboard::{AsyncClipboard, MAX_TYPES};
use crate::files::web::call_async;
use crate::page::web::property;
use crate::web::describe;

use super::{BrowserItem, async_clipboard, has_function, window};

/// The browser's asynchronous clipboard.
pub(super) struct Browser;

impl AsyncClipboard for Browser {
    type Item = BrowserItem;

    fn can_read(&self) -> bool {
        async_clipboard().is_some_and(|c| has_function(&c, "read"))
    }

    async fn read_granted(&self) -> bool {
        let Some(permissions) = window().and_then(|w| property(&JsValue::from(w.navigator()), "permissions")) else { return false };
        let query = Object::new();
        // `Err` only for an object that cannot be written to; this one was made here.
        let _ = Reflect::set(&query, &JsValue::from_str("name"), &JsValue::from_str("clipboard-read"));
        // A browser that has no such permission (Firefox, Safari) refuses the query: the page then asks no more than the rule says.
        match call_async(&permissions, "query", &[query.into()]).await {
            Ok(status) => property(&status, "state").and_then(|state| state.as_string()).is_some_and(|state| state == "granted"),
            Err(_) => false,
        }
    }

    async fn read(&self) -> Result<Option<BrowserItem>, String> {
        let clipboard = async_clipboard().ok_or_else(|| "this page has no clipboard to read".to_owned())?;
        let items = call_async(&clipboard, "read", &[]).await.map_err(|e| describe(&e))?;
        let Ok(items) = items.dyn_into::<Array>() else { return Err("the browser gave no list of items".to_owned()) };
        let item = items.get(0);
        if item.is_undefined() || item.is_null() {
            return Ok(None);
        }
        let types = property(&item, "types")
            .and_then(|types| types.dyn_into::<Array>().ok())
            .map(|types| types.iter().take(MAX_TYPES).filter_map(|kind| kind.as_string()).collect())
            .unwrap_or_default();
        Ok(Some(BrowserItem { item, types }))
    }
}
