//! What a paste event held, taken while it lasted: its strings as the browser's own and its files as handles, so that nothing is copied into the program before a read asks for it within its cap.

use diacraft_clipboard::ClipboardError;
use js_sys::JsString;
use web_sys::File;

use crate::clipboard::Source;

use super::blob_bytes;

/// What a paste event held, taken while it lasted: its strings as the browser's own and its files as handles, so that nothing is copied into the program
/// before a read asks for it within its cap.
#[derive(Clone, Default)]
pub(super) struct Snapshot {
    pub(super) types: Vec<String>,
    pub(super) strings: Vec<(String, JsString)>,
    pub(super) files: Vec<(String, File)>,
    pub(super) mark: Option<u64>,
}

impl Source for Snapshot {
    fn types(&self) -> Vec<String> {
        self.types.clone()
    }

    async fn load(&self, kind: &str, cap: usize) -> Result<Option<Vec<u8>>, ClipboardError> {
        if let Some((_, text)) = self.strings.iter().find(|(held, _)| held == kind) {
            return string_bytes(text, cap).map(Some);
        }
        match self.files.iter().find(|(held, _)| held == kind) {
            Some((_, file)) => blob_bytes(file, cap).await.map(Some),
            None => Ok(None),
        }
    }

    async fn mark(&self) -> Option<u64> {
        self.mark
    }
}

/// The bytes of `text`, refused past `cap` before they are copied out of the browser: a character is never fewer bytes in UTF-8 than in UTF-16.
fn string_bytes(text: &JsString, cap: usize) -> Result<Vec<u8>, ClipboardError> {
    if usize::try_from(text.length()).map_or(true, |units| units > cap) {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    let text = text.as_string().ok_or_else(|| ClipboardError::Failed("the browser gave no text".to_owned()))?;
    if text.len() > cap {
        return Err(ClipboardError::TooLarge { limit: cap });
    }
    Ok(text.into_bytes())
}
