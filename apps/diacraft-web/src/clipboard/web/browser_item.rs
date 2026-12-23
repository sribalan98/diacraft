//! The first item of the asynchronous clipboard.

use diacraft_clipboard::ClipboardError;
use wasm_bindgen::{JsCast as _, JsValue};
use web_sys::Blob;

use crate::clipboard::{self, MARK_SCAN, Source};
use crate::files::web::call_async;
use crate::web::describe;

use super::blob_bytes;

/// The first item of the asynchronous clipboard.
pub(super) struct BrowserItem {
    pub(super) item: JsValue,
    pub(super) types: Vec<String>,
}

impl BrowserItem {
    /// The blob of `kind`, when the item lists it.
    async fn blob(&self, kind: &str) -> Result<Option<Blob>, ClipboardError> {
        if !self.types.iter().any(|held| held == kind) {
            return Ok(None);
        }
        let blob = call_async(&self.item, "getType", &[JsValue::from_str(kind)]).await.map_err(|e| ClipboardError::Failed(describe(&e)))?;
        blob.dyn_into::<Blob>().map(Some).map_err(|_| ClipboardError::Failed("the browser gave no data".to_owned()))
    }
}

impl Source for BrowserItem {
    fn types(&self) -> Vec<String> {
        self.types.clone()
    }

    async fn load(&self, kind: &str, cap: usize) -> Result<Option<Vec<u8>>, ClipboardError> {
        match self.blob(kind).await? {
            Some(blob) => blob_bytes(&blob, cap).await.map(Some),
            None => Ok(None),
        }
    }

    async fn mark(&self) -> Option<u64> {
        let blob = self.blob("text/html").await.ok().flatten()?;
        let head = blob.slice_with_f64_and_f64(0.0, MARK_SCAN as f64).ok()?;
        let bytes = blob_bytes(&head, MARK_SCAN).await.ok()?;
        clipboard::mark_of(&String::from_utf8_lossy(&bytes))
    }
}
