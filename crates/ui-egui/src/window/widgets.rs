//! Small widgets the window's parts share: a button's background, an icon button, a quiet input box.
//!
//! The look of a button follows the ribbon button of the sibling craft apps (an icon over a label, a tinted fill under
//! the pointer, the quiet colours of a control that cannot be used); the code is written for this window and the
//! tokens are DiaCraft's own (`docs/provenance.md`).

mod default_button;
pub(crate) mod menu_scroll;
mod rows_in_view;

pub(crate) use default_button::take_default_enter;
pub(crate) use rows_in_view::{follow_keyboard, room_of_rows, rows_in_view};

use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, RichText, Role, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2};

use crate::help::ScreenTips as _;
use crate::window::icons::{self, Icon};
use crate::window::theme::{self, Tokens, size};

/// The side of a dialog's help button, in points.
const HELP_BUTTON: f32 = 26.0;

/// What a check box holds: nothing, a tick, or the dash of a mixed value, each with its ink.
#[derive(Clone, Copy)]
pub(crate) enum BoxMark {
    Clear,
    Tick(Color32),
    Dash(Stroke),
}

/// The round **?** at the bottom left of a dialog, named Help: it opens the topic of the page or tab on view in the Help pane, and the dialog stays
/// open. `dialog` is the dialog's id in the help map (`help/context.rs`, [`crate::help::DIALOGS`]) and `tab` the label of the page or tab on view. Every dialog
/// calls it once, first in its row of buttons.
pub(crate) fn dialog_help(ui: &mut Ui, dialog: &'static str, tab: Option<&str>) {
    dialog_help_in(ui, dialog, tab, None);
}

/// [`dialog_help`] of a dialog that is a window the drawing can still be worked beside (`window`: where it is), which takes F1 only with the pointer or the keyboard on it.
pub(crate) fn dialog_help_in(ui: &mut Ui, dialog: &'static str, tab: Option<&str>, window: Option<Rect>) {
    let t = Tokens::get(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(HELP_BUTTON, HELP_BUTTON), egui::Sense::click());
    name_button(&response, true, "Help");
    let centre = rect.center();
    let fill = if response.is_pointer_button_down_on() {
        t.pressed
    } else if response.hovered() {
        t.hover
    } else {
        t.input_fill
    };
    let edge = if response.has_focus() { t.accent } else { t.input_border };
    ui.painter().circle(centre, HELP_BUTTON / 2.0 - 3.0, fill, Stroke::new(1.0, edge));
    ui.painter().text(centre, Align2::CENTER_CENTER, "?", theme::font_strong(size::LABEL), t.text);
    let response = response.screen_tip("Help (F1)");
    crate::help::record_dialog(
        ui.ctx(),
        crate::help::DrawnDialog { dialog, tab: tab.map(diacraft_help::md::slug), button: rect, clicked: response.clicked(), window },
    );
}

pub(crate) fn dim_heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
}

/// The width of `text` in `font`, in points.
pub fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    let colour = ui.visuals().text_color();
    ui.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), font.clone(), colour).size().x)
}

/// The colour of a control's text.
pub(crate) fn label_colour(t: &Tokens, enabled: bool) -> Color32 {
    if enabled { t.text } else { t.text_disabled }
}

/// Paints the fill behind a button: tinted under the pointer, darker while pressed, the accent's tint while `selected`.
/// Nothing for a control that cannot be used, unless it is `selected`.
pub(crate) fn paint_button_bg(ui: &Ui, rect: Rect, response: &Response, enabled: bool, selected: bool, t: &Tokens, radius: u8) {
    let fill = if enabled && response.is_pointer_button_down_on() {
        Some(t.pressed)
    } else if selected {
        Some(t.accent_soft)
    } else if enabled && response.hovered() {
        Some(t.hover)
    } else {
        None
    };
    if let Some(fill) = fill {
        ui.painter().rect_filled(rect, CornerRadius::same(radius), fill);
    }
    if enabled && (selected || response.has_focus()) {
        let weight = if response.has_focus() { 1.5 } else { 1.0 };
        ui.painter().rect_stroke(rect, CornerRadius::same(radius), Stroke::new(weight, t.accent), StrokeKind::Inside);
    }
}

/// Names a response for assistive technology and for tests: a button called `label`, usable or not.
pub(crate) fn name_button(response: &Response, enabled: bool, label: &str) {
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
}

/// Names a response as a button that is pressed or not (Bold, Align Left): `selected` is whether it is pressed.
pub(crate) fn name_toggle(response: &Response, enabled: bool, selected: bool, label: &str) {
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, selected, label));
}

/// Names a response as a check box.
pub(crate) fn name_check(response: &Response, enabled: bool, checked: bool, label: &str) {
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, checked, label));
}

/// Names a response as a text box.
pub(crate) fn name_text_box(response: &Response, enabled: bool, label: &str) {
    response.widget_info(|| WidgetInfo::labeled(Role::TextInput, enabled, label));
}

/// The text a tooltip shows: the label, with why a control that cannot be used is dimmed.
pub fn tip(label: &str, enabled: bool) -> String {
    if enabled { label.to_owned() } else { format!("{label} (not available yet)") }
}

/// A quiet input box drawn in `rect`: the hint in it, a magnifier at its left when `search`. For an input that does nothing yet
/// (so it is not a text edit).
pub(crate) fn paint_input(ui: &Ui, rect: Rect, hint: &str, search: bool, t: &Tokens, enabled: bool) {
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(4), t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let mut x = rect.left() + 8.0;
    if search {
        icons::paint(painter, Rect::from_center_size(pos2(x + 6.0, rect.center().y), vec2(14.0, 14.0)), Icon::of(icons::Base::Magnifier), t, enabled);
        x += 20.0;
    }
    painter.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, hint, theme::font(size::LABEL), t.text_disabled);
}

/// Breaks `label` over at most two lines at the space nearest its middle, when it is long enough to need it.
pub fn two_lines(label: &str) -> (String, Option<String>) {
    if label.chars().count() <= 9 || !label.contains(' ') {
        return (label.to_owned(), None);
    }
    let middle = label.chars().count() / 2;
    let best = label
        .char_indices()
        .filter(|(_, c)| *c == ' ')
        .min_by_key(|(i, _)| label.get(..*i).map_or(usize::MAX, |s| s.chars().count().abs_diff(middle)));
    match best {
        Some((i, _)) => (label.get(..i).unwrap_or(label).to_owned(), label.get(i + 1..).map(str::to_owned)),
        None => (label.to_owned(), None),
    }
}

/// A straight divider line from `a` to `b`.
pub fn divider(ui: &Ui, a: egui::Pos2, b: egui::Pos2, t: &Tokens) {
    ui.painter().line_segment([a, b], Stroke::new(1.0, t.group_divider));
}

/// A check box in the square `b`, filled with `fill` and edged with `edge`, holding `mark`.
pub(crate) fn paint_check_box(painter: &Painter, b: Rect, fill: Color32, edge: Color32, mark: BoxMark) {
    painter.rect(b, CornerRadius::same(2), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    match mark {
        BoxMark::Clear => {}
        BoxMark::Tick(ink) => paint_tick(painter, b.center(), 1.0, Stroke::new(1.6, ink)),
        BoxMark::Dash(ink) => paint_dash(painter, b.center(), ink),
    }
}

/// The tick of a check box or of a menu's row, its middle at `centre`, at `scale` times the size a box of 14 points holds.
pub(crate) fn paint_tick(painter: &Painter, centre: Pos2, scale: f32, ink: Stroke) {
    let [start, turn, end] = [vec2(-4.0, 0.0), vec2(-1.0, 3.0), vec2(4.5, -3.5)].map(|from_centre| centre + from_centre * scale);
    painter.line_segment([start, turn], ink);
    painter.line_segment([turn, end], ink);
}

/// The dash of a check box whose value is mixed, its middle at `centre`.
pub(crate) fn paint_dash(painter: &Painter, centre: Pos2, ink: Stroke) {
    painter.line_segment([centre - vec2(4.0, 0.0), centre + vec2(4.0, 0.0)], ink);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/widgets/tests.rs"]
mod tests;
