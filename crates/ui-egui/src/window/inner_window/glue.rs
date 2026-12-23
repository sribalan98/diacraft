//! What the program does with floating windows: a title's gesture, a menu choice and the command `window.paneFloat` float or dock a window, and the frame draws it.

use egui::{Context, Pos2, Rect, Response, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::{Gesture, Place, Window, show, title_input};
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::panes::external_data::DataDock;
use crate::window::theme::Tokens;

/// What a float was asked for: the corner and the size of the window, each as far as the asker said. What is left out is where and as large as the window floated last, or as it
/// was docked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FloatAsk {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

impl FloatAsk {
    /// A float with the corner at `pos`.
    pub fn at(pos: Pos2) -> FloatAsk {
        FloatAsk { x: Some(pos.x), y: Some(pos.y), ..FloatAsk::default() }
    }
}

impl DiacraftApp {
    /// Draws `window` over the drawing when it floats: `content` draws what is in it, in the rectangle it is given. The place is kept as the person moved or sized it.
    pub(crate) fn float_frame(&mut self, ctx: &Context, t: &Tokens, window: Window, content: impl FnOnce(&mut Self, &mut Ui, Rect)) {
        let Some(place) = self.ui.panes.floats.place(window) else { return };
        let screen = ctx.content_rect();
        let before = place.fitted(window.least(), screen);
        let placed = show(ctx, t, window, place, |ui, rect| content(self, ui, rect));
        // A title may have moved or docked the window while the content was drawn; an edge may have sized it. One drag does only one of them.
        let Some(current) = self.ui.panes.floats.place(window) else { return };
        let next = if placed != before { placed } else { current.fitted(window.least(), screen) };
        self.ui.panes.floats.set(window, next);
    }

    /// Floats `window`, opening it when it is closed. It takes the place the asker names, else where it floated last, else a step down from the drawing area's corner
    /// at the size it has docked.
    pub(crate) fn float_window(&mut self, window: Window, ask: FloatAsk) {
        let canvas = self.ui.canvas_rect;
        let floats = &self.ui.panes.floats;
        let base = floats.place(window).or_else(|| floats.kept(window)).unwrap_or_else(|| {
            let size = floats.docked_size(window).unwrap_or_else(|| window.default_size(canvas));
            Place::stacked(canvas.map_or(pos2(80.0, 160.0), |c| c.min), size, floats.count())
        });
        let place = Place::new(
            pos2(ask.x.unwrap_or(base.pos.x), ask.y.unwrap_or(base.pos.y)),
            vec2(ask.width.unwrap_or(base.size.x), ask.height.unwrap_or(base.size.y)),
        );
        match window {
            Window::Shapes => self.ui.shapes_collapsed = false,
            Window::Pane(pane) => {
                // The External Data window floats as a pane of the right dock: it leaves its place below the drawing first.
                if pane == Pane::ExternalData {
                    self.set_external_data_dock(DataDock::Right);
                }
                self.ui.panes.leave_dock(pane);
            }
        }
        self.ui.panes.floats.set(window, place);
    }

    /// Docks `window`: a pane that floats takes a space of its own at the bottom of the dock, and a pane that is closed opens docked. The Shapes window goes back to its place
    /// at the left.
    pub(crate) fn dock_window(&mut self, window: Window) {
        match window {
            // The External Data window opens where it docks, which may be below the drawing.
            Window::Pane(Pane::ExternalData) => {
                self.ui.panes.floats.dock(window);
                self.set_external_data_shown(true);
            }
            Window::Pane(pane) => self.ui.panes.open_docked(pane),
            Window::Shapes => {
                self.ui.panes.floats.dock(window);
            }
        }
    }

    /// Acts on what a title was dragged or double-clicked to: `response` is the title of `window`, which stands in `whole`.
    pub(crate) fn title_gesture(&mut self, ui: &Ui, response: &Response, window: Window, whole: Rect) {
        if !window.can_float() {
            return;
        }
        let floating = self.ui.panes.floats.is_floating(window);
        let canvas = self.ui.canvas_rect;
        match title_input(ui, response, window, &mut self.ui.panes.floats.grab, floating, whole, canvas) {
            Gesture::Float(at) => self.float_window(window, FloatAsk::at(at)),
            Gesture::Move(pos) => self.ui.panes.floats.move_to(window, pos),
            Gesture::Dock => self.dock_window(window),
            Gesture::None => {}
        }
    }

    /// `window.paneFloat`: floats a window over the drawing or docks it. Without `floating` a docked window floats and a floating one docks.
    pub(crate) fn pane_float_command(&mut self, name: &str, floating: Option<bool>, ask: FloatAsk) -> diacraft_engine::Result<()> {
        const ID: &str = "window.paneFloat";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        let window = Window::from_name(name).ok_or_else(|| {
            let words: Vec<&str> = std::iter::once("shapes").chain(Pane::ALL.iter().map(|p| p.word())).collect();
            bad(format!("no window `{}`; the windows are: {}", diacraft_engine::shown(name, 32), words.join(", ")))
        })?;
        if !window.can_float() {
            return Err(bad(format!("the {} pane stays docked", window.title())));
        }
        if floating.unwrap_or(!self.ui.panes.floats.is_floating(window)) {
            self.float_window(window, ask);
        } else {
            self.dock_window(window);
        }
        Ok(())
    }

    /// What the window state says of the floating panes: each pane that floats, with its corner and size in points.
    pub(crate) fn floating_state(&self) -> Value {
        let list: Vec<Value> = self
            .ui
            .panes
            .floats
            .iter()
            .filter(|(window, _)| *window != Window::Shapes)
            .map(|(window, place)| {
                let r = place.rect();
                json!({"pane": window.word(), "x": r.left(), "y": r.top(), "width": r.width(), "height": r.height()})
            })
            .collect();
        json!(list)
    }

    /// The panes that float, drawn over the drawing (the Shapes window draws itself, `shapes_window/float.rs`).
    pub(crate) fn floating_panes(&mut self, ctx: &Context, t: &Tokens) {
        let panes: Vec<Pane> =
            self.ui.panes.floats.iter().filter_map(|(window, _)| if let Window::Pane(pane) = window { Some(pane) } else { None }).collect();
        for pane in panes {
            // A pane that floated out of the dock in this frame was drawn there already: it is drawn floating in the next frame.
            if self.ui.panes.drawn_docked.contains(&pane) {
                ctx.request_repaint();
                continue;
            }
            self.float_frame(ctx, t, Window::Pane(pane), |app, ui, rect| app.draw_pane(ui, t, pane, rect, 0.0));
        }
    }
}
