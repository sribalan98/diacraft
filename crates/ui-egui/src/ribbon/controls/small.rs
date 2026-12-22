//! The phases of drawing a small ribbon control.

use diacraft_i18n::tc;
use egui::{Align2, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde_json::json;

use super::{
    Cx, ICON_BTN, SMALL_ICON, SPLIT_STRIP, arrow_tip, close_fold_card, ctl_enabled, follows_last_tool, key_asked, label_font, menu_popup,
    open_if_asked, own_part, own_part_name, press, tip_of,
};
use crate::app::DiacraftApp;
use crate::features::format::Pressed;
use crate::ribbon::pickers;
use crate::ribbon::spec::{Ctl, Kind, Press};
use crate::window::icons;
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// What a small ribbon control's parts know: their responses and places, whether each is on, and its arrow's name.
pub(super) struct SmallParts {
    pub(super) resp: Response,
    pub(super) menu_resp: Option<Response>,
    pub(super) menu_name: String,
    pub(super) rect: Rect,
    pub(super) main: Rect,
    pub(super) strip: Rect,
    pub(super) enabled: bool,
    pub(super) menu_on: bool,
    pub(super) checked: bool,
}

/// The arrow's menu name, the control's own part name and its own part.
pub(super) fn small_names(app: &DiacraftApp, ctl: &Ctl) -> (String, &'static str, Ctl) {
    // A Drawing Tools button's arrow is its menu, Drawing Tools, and its own part is the tool used last (`own_part`); another split's arrow is its options.
    let menu_name = if follows_last_tool(ctl) { ctl.caption().to_owned() } else { tc!("ribbon", "{name} options").replace("{name}", ctl.caption()) };
    let name = own_part_name(app, ctl);
    let ctl = own_part(app, ctl);
    (menu_name, name, ctl)
}

/// The control's clickable parts and their backgrounds, before its face is painted.
pub(super) fn small_button(app: &DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, rect: Rect, menu_name: String, name: &str) -> SmallParts {
    // A small split button (Bullets): its icon runs the command, a narrow strip at its right opens the menu, and each is quiet by itself. A strip's order button has the mini toolbar's say as well.
    let split = ctl.kind == Kind::Split && ctl.command.is_some();
    let strip_allows = app.mini_verdict(ctl).is_none_or(|verdict| verdict.is_ok());
    let main_on = ctl.command.is_some_and(|c| app.command_enabled(c).is_ok()) && strip_allows;
    let enabled = if split { main_on } else { ctl_enabled(app, ctl) };
    let strip = Rect::from_min_max(pos2(rect.right() - SPLIT_STRIP, rect.min.y), rect.max);
    let main = if split { Rect::from_min_max(rect.min, pos2(strip.left(), rect.max.y)) } else { rect };
    let checked = ctl.kind == Kind::Check && app.check_state(ctl);
    let resp = ui.interact(main, ui.scope_id().with(("small", cx.tab, ctl.id)), if enabled { Sense::click() } else { Sense::hover() });
    let menu_on = split && strip_allows && (ctl.items.iter().any(|item| ctl_enabled(app, item)) || ctl.palette.is_some() && ctl_enabled(app, ctl));
    let menu_resp = split.then(|| {
        let r = ui.interact(strip, ui.scope_id().with(("small-menu", cx.tab, ctl.id)), if menu_on { Sense::click() } else { Sense::hover() });
        widgets::name_button(&r, menu_on, &menu_name);
        r
    });
    let pressed = app.ctl_pressed(ctl);
    if ctl.kind == Kind::Check {
        widgets::name_check(&resp, enabled, checked, name);
    } else if ctl.press != Press::None {
        widgets::name_toggle(&resp, enabled, pressed == Pressed::On, name);
    } else {
        widgets::name_button(&resp, enabled, name);
    }
    paint_button_bg(ui, rect, &resp, enabled, pressed == Pressed::On, &cx.t, 3);
    if pressed == Pressed::Part {
        // Some of the shapes have it: the outline of a pressed button, and none of its fill.
        ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, cx.t.accent), StrokeKind::Inside);
    }
    SmallParts { resp, menu_resp, menu_name, rect, main, strip, enabled, menu_on, checked }
}

/// Paints the control's face and handles a press, a double click, its menu and its tips.
pub(super) fn finish_small(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, labels: bool, parts: SmallParts) -> Response {
    let SmallParts { resp, menu_resp, menu_name, rect, main, strip, enabled, menu_on, checked } = parts;
    // The mini toolbar's colour buttons show the colour their left part gives, and the ribbon's the selection's.
    let bar = app.mini_bar_colour(ctl).or_else(|| pickers::bar_colour(app, ctl));
    let painter = ui.painter();
    let colour = label_colour(&cx.t, enabled);
    let words = ctl.caption();
    if ctl.kind == Kind::Check {
        let b = Rect::from_center_size(pos2(rect.left() + 13.0, rect.center().y), vec2(14.0, 14.0));
        let border = if enabled { cx.t.input_border } else { cx.t.text_disabled };
        painter.rect(b, CornerRadius::same(2), if checked { cx.t.accent } else { cx.t.input_fill }, Stroke::new(1.0, border), StrokeKind::Inside);
        if checked {
            let (a, m, z) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
            painter.line_segment([a, m], Stroke::new(1.6, cx.t.accent_text));
            painter.line_segment([m, z], Stroke::new(1.6, cx.t.accent_text));
        }
        painter.text(pos2(rect.left() + 26.0, rect.center().y), Align2::LEFT_CENTER, words, label_font(), colour);
    } else if labels {
        let icon_c = pos2(rect.left() + 6.0 + SMALL_ICON / 2.0, rect.center().y);
        icons::paint(painter, Rect::from_center_size(icon_c, Vec2::splat(SMALL_ICON)), ctl.icon, &cx.t, enabled);
        if let Some(mix) = &bar {
            pickers::paint_bar(painter, Rect::from_min_max(icon_c + vec2(-7.0, 6.0), icon_c + vec2(7.0, 9.5)), mix, &cx.t, enabled);
        }
        painter.text(pos2(rect.left() + 6.0 + SMALL_ICON + 6.0, rect.center().y), Align2::LEFT_CENTER, words, label_font(), colour);
        if matches!(ctl.kind, Kind::Menu | Kind::Split) {
            icons::chevron(painter, pos2(rect.right() - 9.0, rect.center().y), 2.5, colour);
        }
    } else {
        let icon_c = pos2(rect.left() + ICON_BTN / 2.0, rect.center().y);
        icons::paint(painter, Rect::from_center_size(icon_c, Vec2::splat(SMALL_ICON + 2.0)), ctl.icon, &cx.t, enabled);
        if let Some(mix) = &bar {
            pickers::paint_bar(painter, Rect::from_min_max(icon_c + vec2(-7.0, 6.5), icon_c + vec2(7.0, 10.0)), mix, &cx.t, enabled);
        }
        if matches!(ctl.kind, Kind::Menu | Kind::Split) {
            icons::chevron(painter, pos2(rect.right() - 7.0, rect.center().y), 2.0, colour);
        }
    }
    tip_of(app, cx, &resp, ctl, enabled);
    app.note(format!("ribbon.{}.{}", cx.tab, ctl.id), rect, enabled || menu_on);
    if let Some(menu_resp) = menu_resp {
        app.note(format!("ribbon.{}.{}.main", cx.tab, ctl.id), main, enabled);
        app.note(format!("ribbon.{}.{}.menu", cx.tab, ctl.id), strip, menu_on);
        arrow_tip(app, cx, &menu_resp, ctl, &menu_name, menu_on);
        if resp.clicked() && enabled {
            press(app, ui, ctl);
        }
        open_if_asked(app, ui, cx, ctl, &menu_resp);
        menu_popup(app, ui, cx, &menu_resp, ctl);
    } else if matches!(ctl.kind, Kind::Menu | Kind::Split) {
        open_if_asked(app, ui, cx, ctl, &resp);
        menu_popup(app, ui, cx, &resp, ctl);
    } else if resp.double_clicked() && enabled && ctl.command == Some("format.painter") {
        // A double click on the Format Painter keeps it on until Escape (`painter.rs`).
        app.run_ribbon_params(ui.ctx(), "format.painter", &json!({"on": true, "keep": true}));
        close_fold_card(app, ui.ctx());
    } else if (key_asked(app, cx, ctl) || resp.clicked()) && enabled {
        press(app, ui, ctl);
    }
    resp
}
