//! Making a view active, opening and closing views, and stepping through them.
//!
//! Making a view active sends the text box that is open, calls off a drag under way, swaps the view's state with the window's, lets the page that is gone give
//! way to the first page, prunes the selection against the drawing as it is, and brings the view to the front. It is no undo step, moves no revision and changes nothing in the
//! drawing.

use diacraft_engine::{EngineError, Result};
use serde_json::{Map, Value};

use super::{DrawingViews, ParkedView, ViewId, no_such_view, too_many};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Runs one of the commands of the views (`window.newView`, `window.showView`, `window.nextView`, `window.previousView`, `window.closeView`).
    pub(crate) fn run_view_command(&mut self, id: &str, params: &Map<String, Value>) -> Result<()> {
        match id {
            "window.newView" => self.open_view(),
            "window.showView" => {
                let named = view_param(id, params, true)?.unwrap_or_default();
                let view =
                    known(&self.ui.drawing_views, named).ok_or_else(|| EngineError::BadParams { cmd: id.to_owned(), msg: no_such_view(named) })?;
                self.make_active(view);
                Ok(())
            }
            "window.nextView" => self.step_view(true),
            "window.previousView" => self.step_view(false),
            _ => {
                let named = view_param(id, params, false)?;
                let view = match named {
                    Some(named) => {
                        known(&self.ui.drawing_views, named).ok_or_else(|| EngineError::BadParams { cmd: id.to_owned(), msg: no_such_view(named) })?
                    }
                    None => self.ui.drawing_views.active(),
                };
                self.close_view(view)
            }
        }
    }

    /// New Window: a view of the drawing on the page on view, in front.
    fn open_view(&mut self) -> Result<()> {
        let parked = ParkedView::opened_like(&self.ui, &self.ui.drawing_views.source);
        let Some(view) = self.ui.drawing_views.add(parked) else { return Err(refused("window.newView", too_many())) };
        self.make_active(view);
        Ok(())
    }

    /// Next Window and Previous Window: the view after or before the one in front, in the order the views were opened.
    fn step_view(&mut self, forward: bool) -> Result<()> {
        let active = self.ui.drawing_views.active();
        if let Some(view) = self.ui.drawing_views.ring(active, forward) {
            self.make_active(view);
        }
        Ok(())
    }

    /// Closes the view `id` and nothing else: the drawing stays open, and the view that was in front before comes to the front when `id` was in front.
    fn close_view(&mut self, id: ViewId) -> Result<()> {
        if self.ui.drawing_views.count() < 2 {
            return Err(refused("window.closeView", super::ONLY_VIEW.to_owned()));
        }
        if id == self.ui.drawing_views.active()
            && let Some(next) = self.ui.drawing_views.behind()
        {
            self.make_active(next);
        }
        // The view's state, its picture's worker and its reader of pages go with its entry.
        self.ui.drawing_views.remove(id);
        Ok(())
    }

    /// Brings the view `id` to the front. Nothing happens when it is in front already or is not there.
    pub(super) fn make_active(&mut self, id: ViewId) {
        let outgoing = self.ui.drawing_views.active();
        if id == outgoing || !self.ui.drawing_views.contains(id) {
            return;
        }
        // The text box that is open is sent, as a change of page sends it, and a drag under way is called off, as Escape calls it off.
        self.commit_pending_text();
        self.ui.edit.call_off_drag();
        self.swap_views(outgoing, id);
        // A page that is gone gives way to the first page, and what is selected is pruned against the drawing as it is, before the ribbon is drawn.
        if let Some(page) = self.current_page() {
            self.ensure_scene(page);
        }
    }

    /// Parks the view in front as `outgoing` and puts the parked view `incoming` in the window's fields, at the front.
    fn swap_views(&mut self, outgoing: ViewId, incoming: ViewId) {
        let views = &mut self.ui.drawing_views;
        let Some(mut parked) = views.entries.iter_mut().find(|e| e.id == incoming).and_then(|e| e.parked.take()) else { return };
        // What belongs to the window and not to one view goes with the front.
        self.ui.edit.hand_over(&mut parked.edit);
        parked.swap_with(&mut self.ui);
        // The view that went to the back is not shown: it gives up its worker and keeps its last image.
        parked.pictures.rest();
        let views = &mut self.ui.drawing_views;
        views.stamp = views.stamp.saturating_add(1);
        let stamp = views.stamp;
        if let Some(entry) = views.entries.iter_mut().find(|e| e.id == outgoing) {
            entry.parked = Some(parked);
            entry.hidden_at = stamp;
        }
        views.stack.retain(|s| *s != incoming);
        views.stack.push(incoming);
        views.trim_hidden_images();
    }
}

/// The view that follows (`forward`) or precedes the view at `at` among `count`, wrapping round the ends. Always a place among `count` where there is one.
pub(super) fn ring_step(count: usize, at: usize, forward: bool) -> usize {
    let last = count.saturating_sub(1);
    if forward {
        if at >= last { 0 } else { at + 1 }
    } else if at == 0 || at > last {
        last
    } else {
        at - 1
    }
}

/// A refusal of the command `cmd` with the words of the window's limits.
fn refused(cmd: &str, reason: String) -> EngineError {
    EngineError::Disabled { cmd: cmd.to_owned(), reason }
}

/// The view a command names under `view`: `None` when it is left out and `required` is not set.
fn view_param(cmd: &str, params: &Map<String, Value>, required: bool) -> Result<Option<u64>> {
    match params.get("view") {
        None | Some(Value::Null) if !required => Ok(None),
        None | Some(Value::Null) => Err(EngineError::BadParams { cmd: cmd.to_owned(), msg: "missing `view`".to_owned() }),
        Some(value) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| EngineError::BadParams { cmd: cmd.to_owned(), msg: "`view` must be a whole number: an id of `views`".to_owned() }),
    }
}

/// The view an id names, if the window has it.
fn known(views: &DrawingViews, id: u64) -> Option<ViewId> {
    ViewId::try_from(id).ok().filter(|id| views.contains(*id))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/switch/tests.rs"]
mod tests;
