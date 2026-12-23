//! The preview of a menu row or a gallery tile: when it shows, and what a press on it would run.
//!
//! The pointer must move onto the row and rest there for [`REST`], so that a menu opened by the keys under a still pointer previews nothing and a
//! pointer passing over the rows draws nothing. What is shown is made by the engine from the call the press itself makes, so the two cannot differ.

use std::time::Duration;

use egui::{Context, Id, Response, Vec2};
use serde_json::{Map, Value};

use crate::app::DiacraftApp;

/// How long the pointer rests on a row before its preview shows.
pub(crate) const REST: Duration = Duration::from_millis(100);

/// What the pointer is over: the row, when it moved onto it, and the pass it was last seen in.
#[derive(Default)]
pub(crate) struct Pointing {
    at: Option<At>,
}

struct At {
    widget: Id,
    /// When the pointer first moved while over the row; `None` while it has lain still there.
    moved: Option<Duration>,
    pass: u64,
}

/// What the pointer over a row asks for.
#[derive(Debug, PartialEq, Eq)]
enum Ready {
    Show,
    /// Not yet: look again after this long.
    Wait(Duration),
    /// The pointer has not moved onto the row.
    Still,
}

impl Pointing {
    /// The pointer is over `widget` in pass `pass` at time `now`, and `moving` says whether it moved in this pass.
    fn over(&mut self, widget: Id, pass: u64, moving: bool, now: Duration) -> Ready {
        let held = self.at.take().filter(|at| at.widget == widget && pass <= at.pass.saturating_add(1));
        let moved = held.and_then(|at| at.moved).or(moving.then_some(now));
        self.at = Some(At { widget, moved, pass });
        match moved {
            None => Ready::Still,
            Some(since) => match REST.checked_sub(now.saturating_sub(since)) {
                None | Some(Duration::ZERO) => Ready::Show,
                Some(left) => Ready::Wait(left),
            },
        }
    }
}

impl DiacraftApp {
    /// The row or tile `resp` offers the preview of the window command `command` with `params` (asked for only when the pointer is on the row). A row that
    /// is greyed, pressed, or whose command has no preview offers none, and neither does any while a text is open (a press would keep it first).
    pub(crate) fn offer_preview(&mut self, ctx: &Context, resp: &Response, enabled: bool, command: &str, params: impl FnOnce() -> Value) {
        if !enabled || !resp.hovered() || resp.clicked() || ctx.input(|i| i.pointer.any_down()) || self.ui.edit.editing_text() {
            return;
        }
        let moving = ctx.input(|i| i.pointer.delta() != Vec2::ZERO);
        let now = self.clock.now();
        match self.ui.theme_preview.pointing.over(resp.id, ctx.cumulative_pass_nr(), moving, now) {
            Ready::Show => {
                if let Some((engine, call)) = self.preview_call(command, &params()) {
                    self.ask_command_preview(engine, call);
                }
            }
            Ready::Wait(left) => ctx.request_repaint_after(left),
            Ready::Still => {}
        }
    }

    /// The engine command and params that a press on a control running the window command `command` with `params` would send, `None` for a
    /// command that previews nothing or that would refuse.
    fn preview_call(&mut self, command: &str, params: &Value) -> Option<(&'static str, Value)> {
        let word = |key: &str| params.get(key).and_then(Value::as_str);
        let empty = Map::new();
        let given = params.as_object().unwrap_or(&empty);
        match command {
            "arrange.align" => self.align_call(word("how")?).ok().map(|(.., call)| ("shape.align", call)),
            "arrange.distribute" => {
                let guides = params.get("guides").and_then(Value::as_bool).unwrap_or(false);
                self.distribute_call(word("how")?, guides).ok().map(|call| ("shape.distribute", call))
            }
            "window.autoSpace" | "window.autoAlign" | "window.autoAlignAndSpace" => {
                self.space_call(command).ok().map(|(engine, .., call)| (engine, call))
            }
            "format.quickStyle" => self.selection_params(command, given.clone()).ok().map(|call| ("shape.quick_style", call)),
            "window.containerAdd" => self.container_add_call(word("style")).ok().map(|call| ("container.add", call)),
            "window.containerDo" if word("op") == Some("style") => {
                self.container_style_call(word("value")?).ok().map(|call| ("container.style", call))
            }
            "window.callout" => self.callout_call(word("style")).ok().map(|call| ("callout.insert", call)),
            "window.relayout" => self.relayout_call(given).ok().map(|(.., call)| ("page.relayout", call)),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/gallery_preview/tests.rs"]
mod tests;
