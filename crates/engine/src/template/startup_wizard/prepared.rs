//! A completed File > New operation waiting for the window.

use super::Progress;
use crate::Result;
use crate::error::bad;
use serde_json::Value;
use std::sync::Arc;

/// A completed File > New operation waiting for the window. Dropping it cancels the
/// replacement. Its session accounts for the new drawing while the old one is still open.
pub struct Prepared {
    pub(crate) session: crate::Session,
    pub(crate) params: Value,
    pub(crate) result: Value,
}

impl Prepared {
    /// Execute the same command as a headless caller before touching the active session.
    pub fn create(params: Value, progress: Arc<Progress>) -> Result<Self> {
        if params.get("wizard").is_none_or(Value::is_null) {
            return Err(bad("file.new", "expected completed wizard parameters"));
        }
        let mut session = crate::Session::new();
        session.wizard_progress = Some(progress);
        if session.wizard_cancelled() {
            return Err(crate::error::failed("file.new", "Drawing creation was cancelled."));
        }
        let result = session.execute("file.new", &params)?;
        Ok(Self { session, params, result })
    }
}
