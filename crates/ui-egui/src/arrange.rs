//! Arranging the selection from the window: rotate, flip, bring to front and send to back, align.
//!
//! The window's `arrange.*` commands name the selected shapes and the page on view and send the engine's `shape.rotate`, `shape.flip`,
//! `shape.order` or `shape.align` (`docs/commands/shapes.md`). The engine has no shortcut for any of them (one command with a parameter does
//! the work of several keys), so the window maps the keys (`shortcuts.rs`): Rotate Left is a turn of 90 degrees counterclockwise and Rotate
//! Right one of -90, which is the engine's convention (a positive angle is leftward). **The first shape selected is the one the others align
//! to**, which is the order the window keeps its selection in.

use diacraft_engine::{EngineError, Result};
use serde_json::{Value, json};

use crate::app::DiacraftApp;

/// The most shapes one `connector.reverse_ends` call takes (its `ids`, as the other commands that take many).
const REVERSE_CALL: usize = 4_096;

impl DiacraftApp {
    /// `arrange.array_shapes` and `arrange.move_shapes`: open the dialog of the command `id`, or with `close` close it.
    pub(crate) fn arrange_dialog(&mut self, id: &str, close: bool) -> Result<()> {
        match (id == "arrange.array_shapes", close) {
            (true, true) => self.close_array_dialog(),
            (true, false) => self.open_array_dialog()?,
            (false, true) => self.close_move_dialog(),
            (false, false) => self.open_move_dialog()?,
        }
        Ok(())
    }

    /// `arrange.rotate`: turns the selection by `by` degrees counterclockwise (`shape.rotate`).
    pub(crate) fn arrange_rotate(&mut self, by: f64) -> Result<()> {
        let (page, ids) = self.selection_target("arrange.rotate")?;
        self.arrange("shape.rotate", &json!({"ids": ids, "by": by, "page": page}), page, &ids, true)
    }

    /// `arrange.flip`: flips the selection across `axis`, `horizontal` or `vertical` (`shape.flip`).
    pub(crate) fn arrange_flip(&mut self, axis: &str) -> Result<()> {
        let (page, ids) = self.selection_target("arrange.flip")?;
        self.arrange("shape.flip", &json!({"ids": ids, "axis": axis, "page": page}), page, &ids, true)
    }

    /// Whether `arrange.reverseEnds` can run: a drawing with the shapes selected, one of them a connector or a line. With no scene to ask it says yes and leaves the
    /// command to refuse.
    pub(crate) fn reverse_ends_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        if self.ui.edit.selection().is_empty() {
            return Err("nothing is selected".to_owned());
        }
        if self.selection_kinds().0 { Ok(()) } else { Err("select a connector or a line: Reverse Ends swaps its begin and end".to_owned()) }
    }

    /// `arrange.reverseEnds`: `connector.reverse_ends` of the connectors and lines among the shapes selected. The other shapes of the selection are not sent, so that
    /// a box selected with its connectors is no refusal. **A selection of more shapes than one call takes** goes in calls of one batch, one undo step. What the engine left alone
    /// (a protected end, a path it cannot reverse) is said in the status bar, in its words.
    pub(crate) fn arrange_reverse_ends(&mut self) -> Result<()> {
        let (page, _) = self.selection_target("arrange.reverseEnds")?;
        let connectors = self.selected_connectors();
        if connectors.is_empty() {
            return Err(EngineError::BadParams {
                cmd: "arrange.reverseEnds".to_owned(),
                msg: "select a connector or a line: Reverse Ends swaps its begin and end".to_owned(),
            });
        }
        // A label being typed is sent first, as for Change Shape.
        self.commit_pending_text();
        let before = self.session.revision();
        let calls = reverse_calls(&connectors, page);
        let answers: Vec<Value> = match calls.as_slice() {
            [only] => vec![self.execute("connector.reverse_ends", only)?],
            many => {
                let steps: Vec<Value> = many.iter().map(|params| json!({"command": "connector.reverse_ends", "params": params})).collect();
                let done = self.execute("command.batch", &json!({"commands": steps, "label": "Swap Ends"}))?;
                done["results"].as_array().cloned().unwrap_or_default()
            }
        };
        if self.session.revision() != before {
            self.keep_preview(page, &connectors);
        }
        // The engine's own words, when it left something as it was.
        let left_alone = |answer: &&Value| ["locked", "skipped", "geometry_kept"].iter().any(|key| answer.get(*key).is_some());
        if let Some(says) = answers.iter().find(left_alone).and_then(|answer| answer["says"].as_str()) {
            self.set_notice(says);
        }
        Ok(())
    }

    /// `arrange.order`: moves the selection in the drawing order, `front`, `back`, `forward` or `backward` (`shape.order`).
    pub(crate) fn arrange_order(&mut self, to: &str) -> Result<()> {
        let (page, ids) = self.selection_target("arrange.order")?;
        self.arrange("shape.order", &json!({"ids": ids, "to": to, "page": page}), page, &ids, false)
    }

    /// The page, the shapes and the `shape.align` params that `arrange.align` with `how` sends (the preview of the row makes the same call).
    pub(crate) fn align_call(&mut self, how: &str) -> Result<(u32, Vec<u32>, serde_json::Value)> {
        let (page, ids) = self.selection_target("arrange.align")?;
        let params = json!({"ids": ids, "how": how, "page": page});
        Ok((page, ids, params))
    }

    /// `arrange.align`: moves the shapes selected after the first to it (`shape.align`). What the engine says of the shapes their move locks held is put in the
    /// status bar once `arrange.align` has ended (`DiacraftApp::execute`), since the end of the window's command takes away the notice its `shape.align` left.
    pub(crate) fn arrange_align(&mut self, how: &str) -> Result<()> {
        let (page, ids, params) = self.align_call(how)?;
        let before = self.session.revision();
        let answer = self.execute("shape.align", &params)?;
        if self.session.revision() != before {
            self.keep_preview(page, &ids);
        }
        if let Some(says) = answer.get("says").and_then(serde_json::Value::as_str) {
            self.ui.change_note = Some(says.to_owned());
        }
        Ok(())
    }

    /// `arrange.changeShape`: `shape.change` of the selection to the master `master` (of the stencil `stencil`, if one is named). Each changed shape takes a new `ID`, and the
    /// selection takes the new ones in its order ([`renumbered_selection`]). A shape that could not be changed is said in the notice (put there once the command has ended,
    /// `DiacraftApp::execute`), with the reason the engine gave.
    pub(crate) fn arrange_change_shape(&mut self, master: &str, stencil: Option<&str>) -> Result<()> {
        let (page, ids) = self.selection_target("arrange.changeShape")?;
        let mut params = json!({"ids": ids, "master": master, "page": page});
        if let (Some(map), Some(stencil)) = (params.as_object_mut(), stencil) {
            map.insert("stencil".to_owned(), json!(stencil));
        }
        // A label being typed is sent first, as `format_shape` sends it.
        self.commit_pending_text();
        let answer = self.execute("shape.change", &params)?;
        if let Some(now) = renumbered_selection(&ids, &answer) {
            self.select(&now);
        }
        if let Some(first) = answer["skipped"].as_array().and_then(|skipped| skipped.first()) {
            let count = answer["skipped"].as_array().map_or(0, Vec::len);
            let why = first["why"].as_str().unwrap_or("");
            let more = if count > 1 { format!(" ({} more shapes were left as they are)", count - 1) } else { String::new() };
            self.ui.change_note = Some(format!("{why}{more}"));
        }
        Ok(())
    }

    /// Sends one arranging command. A command that moves shapes keeps their outlines painted at the new places until the picture shows them.
    fn arrange(&mut self, command: &str, params: &serde_json::Value, page: u32, ids: &[u32], moves: bool) -> Result<()> {
        let before = self.session.revision();
        self.execute(command, params)?;
        if moves && self.session.revision() != before {
            self.keep_preview(page, ids);
        }
        Ok(())
    }
}

/// The calls of `connector.reverse_ends` a selection goes in: its shapes in order, [`REVERSE_CALL`] to a call, each naming the page.
fn reverse_calls(ids: &[u32], page: u32) -> Vec<Value> {
    ids.chunks(REVERSE_CALL).map(|chunk| json!({"ids": chunk, "page": page})).collect()
}

/// The selection `ids` once `shape.change` answered `answer`: each shape it changed by the `ID` it has now (`renumbered`, R31: the new shapes are selected), the others as they were, in the
/// selection's order. `None` when no shape took a new `ID`.
fn renumbered_selection(ids: &[u32], answer: &serde_json::Value) -> Option<Vec<u32>> {
    let pairs: std::collections::HashMap<u32, u32> = answer["renumbered"]
        .as_array()?
        .iter()
        .filter_map(|r| Some((u32::try_from(r["was"].as_u64()?).ok()?, u32::try_from(r["now"].as_u64()?).ok()?)))
        .collect();
    if pairs.is_empty() {
        return None;
    }
    Some(ids.iter().map(|id| pairs.get(id).copied().unwrap_or(*id)).collect())
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/arrange/tests.rs"]
mod tests;
