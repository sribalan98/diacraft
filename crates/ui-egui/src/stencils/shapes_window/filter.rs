//! The search box's phases.

use egui::{Align2, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};
use serde_json::json;

use super::{Part, ShapeFilterBuffer};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::icons;
use crate::window::theme::{self, Tokens};
use crate::window::widgets::{self, paint_button_bg};

/// The search box's layout and flags for one frame.
pub(super) struct FilterState {
    pub(super) stop: bool,
    pub(super) has_query: bool,
    pub(super) r: Rect,
    pub(super) id: egui::Id,
    pub(super) magnifier: Rect,
    pub(super) arrow: Rect,
    pub(super) clear: Rect,
    pub(super) cross: bool,
    pub(super) text_rect: Rect,
}

impl DiacraftApp {
    /// The words go in a child of the window's `Ui`, not in `ui.put`: `put` leaves the window's cursor at the bottom of the words' rectangle, two points above the box's own bottom
    /// edge, and what follows then begins there, over the edge. The words are centred between the box's top and bottom, as a field's are.
    pub(super) fn filter_field(&mut self, ui: &mut Ui, t: &Tokens, state: &FilterState, query: &mut String) -> egui::Response {
        let mut buffer = ShapeFilterBuffer(query);
        let mut field = ui.new_child(egui::UiBuilder::new().max_rect(state.text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let response = field.add(
            egui::TextEdit::singleline(&mut buffer)
                .id(state.id)
                .font(theme::font(12.0))
                .frame(egui::Frame::NONE)
                .margin(vec2(0.0, 2.0))
                .align(Align2::LEFT_CENTER)
                .desired_width(state.text_rect.width())
                .min_size(state.text_rect.size())
                .hint_text("Search shapes"),
        );
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Search shapes"));
        self.ui.stencils.filter_focus = response.has_focus().then_some(state.id);
        self.pane_focusable(ui, &response, Part::Search);
        if response.has_focus() {
            ui.painter().rect_stroke(state.r, 5.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        response
    }

    /// Enter in the box searches, and the box keeps the keyboard so that the words can be changed and searched again. → whether Enter was pressed, and whether the cross was pressed.
    pub(super) fn filter_enter_and_clear(&mut self, ui: &mut Ui, t: &Tokens, state: &FilterState, response: &egui::Response) -> (bool, bool) {
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter {
            ui.memory_mut(|m| m.request_focus(state.id));
        }
        self.note("shapes.search", state.r, true);
        self.note("shapes.filter", state.text_rect, true);
        let cleared = state.cross && self.clear_filter(ui, t, state.id, state.clear);
        (enter, cleared)
    }

    /// What the arrow opens is not known: it is drawn, and does nothing. The magnifier searches or stops the search.
    pub(super) fn filter_search_controls(&mut self, ui: &mut Ui, t: &Tokens, state: &FilterState, enter: bool, query: &str) {
        let options = ui.interact(state.arrow, state.id.with("options"), Sense::hover());
        widgets::name_button(&options, false, "Search options");
        icons::chevron(ui.painter(), state.arrow.center(), 3.0, t.text_disabled);
        self.note("shapes.searchArrow", state.arrow, false);
        options.screen_tip(widgets::tip("Search options", false));
        let go = ui.interact(state.magnifier, state.id.with("go"), Sense::CLICK);
        let usable = state.stop || state.has_query;
        widgets::name_button(&go, usable, if state.stop { "Stop search" } else { "Start search" });
        paint_button_bg(ui, state.magnifier, &go, usable, false, t, 4);
        if state.stop {
            super::paint_cross(ui, state.magnifier.center(), 4.0, t.text);
        } else {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(state.magnifier.center(), vec2(14.0, 14.0)),
                icons::Icon::of(icons::Base::Magnifier),
                t,
                state.has_query,
            );
        }
        self.note("shapes.search.button", state.magnifier, usable);
        let pressed = go.screen_tip(if state.stop { "Stop search" } else { "Search every stencil for these words (Enter)" }).clicked() && usable;
        if query != self.ui.stencils.filter.as_str()
            && let Err(e) = self.execute("window.shapeFilter", &json!({"query": query}))
        {
            self.set_notice(&e.to_string());
        }
        if state.stop && pressed {
            // Stop search takes the results away, shows the title list and the stencil as they were, and the box is empty after it.
            match self.execute("shapes.search", &json!({"text": ""})) {
                Ok(_) => self.ui.stencils.filter.clear(),
                Err(e) => self.set_notice(&e.to_string()),
            }
        } else if (enter || pressed) && !self.ui.stencils.filter.trim().is_empty() {
            let words = self.ui.stencils.filter.clone();
            if let Err(e) = self.execute("shapes.search", &json!({"text": words})) {
                self.set_notice(&e.to_string());
            }
        }
    }
}
