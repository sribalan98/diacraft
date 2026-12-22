//! `file.export` with a `.pptx` name: the drawing as a presentation, a slide for each page.
//!
//! The command's own half is the parameters and the write; the file is made by [`crate::presentation`], which the command line runs too. **An export changes nothing in the drawing.**

use std::path::Path;

use serde_json::Value;

use super::export_renderer;
use super::webpage::{pages_asked, refusal};
use crate::error::{bad, failed};
use crate::file::write_target;
use crate::presentation::{Request, make};
use crate::{Result, Session};

/// Whether `path` names a presentation: it ends in `.pptx`, in any case.
pub(super) fn is_presentation(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("pptx"))
}

/// Writes the presentation. The caller has judged `target` (a link is refused unless it leads to the open drawing, and the drawing's own file is never written).
pub(super) fn export(s: &Session, cmd: &str, p: &Value, path: &Path, target: &Path) -> Result<Value> {
    for key in ["title", "details", "dpi", "text", "transparent", "compressed"] {
        if p.get(key).is_some_and(|value| !value.is_null()) {
            return Err(bad(
                cmd,
                format!(
                    "`{key}` is not for a presentation: each slide is one page as a picture on white paper, and the presentation's title is the drawing's own"
                ),
            ));
        }
    }
    let asked = pages_asked(p, cmd, diacraft_pptx::MAX_SLIDES)?;
    let doc = s.document_or(cmd)?;
    let made = make(doc, &mut export_renderer(), &Request { pick: asked.pick(), at: s.now(), max_time: crate::webpage::MAX_EXPORT_TIME })
        .map_err(|e| refusal(cmd, e))?;
    write_target(target, &made.bytes).map_err(|e| failed(cmd, format!("the presentation could not be saved: {e}")))?;
    Ok(made.answer(&path.to_string_lossy()))
}
