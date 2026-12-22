//! The phases of a row of a menu.

use egui::{Align2, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde_json::json;

use super::{Cx, Side, chosen, ctl_enabled, elided, label_font, menu_width, row_tip, submenu_height, submenu_side};
use crate::app::DiacraftApp;
use crate::features::format::Pressed;
use crate::ribbon::pickers;
use crate::ribbon::spec::{Body, Ctl, Kind, Press, Sample};
use crate::window::icons;
use crate::window::widgets::{self, label_colour, menu_scroll, paint_button_bg};

/// A row after its frame and leading mark are drawn.
pub(super) struct Row {
    rect: Rect,
    resp: Response,
    text_x: f32,
    enabled: bool,
    words: &'static str,
    key: Option<String>,
}

/// Draws the line between two groups of rows, recorded under the row's name.
pub(super) fn separator_row(app: &mut DiacraftApp, ui: &mut Ui, item: &Ctl) {
    // A divider between two groups of rows: the line egui draws, recorded under the row's name so that a test can tell where the group begins and ends.
    let line = ui.separator();
    app.note(format!("menu.{}", item.id), line.rect, false);
}

/// Keeps the clipboard's formats probed for Paste as Hyperlink.
pub(super) fn keep_link_probe(app: &mut DiacraftApp, ui: &Ui, item: &Ctl) {
    // Paste as Hyperlink is quiet for a clipboard that holds nothing it links to: the open menu lists the clipboard's formats (`paste_hyperlink.rs`).
    if item.command == Some("window.pasteAsHyperlink") {
        app.keep_link_probe(ui.ctx());
    }
}

/// Draws the row's frame, names it and paints its check box, sample or icon.
pub(super) fn draw_row(app: &DiacraftApp, ui: &mut Ui, cx: Cx, item: &Ctl) -> Row {
    let enabled = ctl_enabled(app, item);
    let checked = item.kind == Kind::Check && app.check_state(item);
    // A row that stands for a style or an alignment of the text (the mini toolbar's Align Text menu) is marked as the ribbon's button is pressed.
    let current = pickers::is_current(app, item) || (item.press != Press::None && app.ctl_pressed(item) == Pressed::On);
    let key = item.command.and_then(|command| crate::commands::shortcuts::hint_for(ui.ctx(), command));
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
    let words = item.caption();
    if item.kind == Kind::Check {
        widgets::name_check(&resp, enabled, checked, words);
    } else if current {
        widgets::name_toggle(&resp, enabled, true, words);
    } else {
        widgets::name_button(&resp, enabled, words);
    }
    paint_button_bg(ui, rect, &resp, enabled, current, &cx.t, 3);
    let painter = ui.painter();
    let mut text_x = rect.left() + 30.0;
    if item.kind == Kind::Check {
        let b = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(13.0, 13.0));
        // The box of the ribbon's check boxes (`draw_small`): the accent filled with a tick when it is on.
        painter.rect(
            b,
            CornerRadius::same(2),
            if checked { cx.t.accent } else { cx.t.input_fill },
            Stroke::new(1.0, if enabled { cx.t.input_border } else { cx.t.text_disabled }),
            StrokeKind::Inside,
        );
        if checked {
            let (a, m, z) = (b.left_top() + vec2(2.5, 6.5), b.left_top() + vec2(5.5, 9.5), b.left_top() + vec2(10.5, 3.5));
            painter.line_segment([a, m], Stroke::new(1.6, cx.t.accent_text));
            painter.line_segment([m, z], Stroke::new(1.6, cx.t.accent_text));
        }
    } else if item.sample != Sample::Icon {
        let area = Rect::from_min_size(pos2(rect.left() + 8.0, rect.top()), vec2(pickers::SAMPLE_W, rect.height()));
        pickers::paint_sample(painter, area, item.sample, &cx.t, enabled);
        text_x = area.right() + 10.0;
    } else {
        icons::paint(painter, Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), Vec2::splat(16.0)), item.icon, &cx.t, enabled);
    }
    Row { rect, resp, text_x, enabled, words, key }
}

/// Whether the row opens a list beside it.
pub(super) fn row_opens_menu(item: &Ctl) -> bool {
    // A row with a palette (Background Color) opens the colours beside it, as a row with items opens them.
    !item.items.is_empty()
        || matches!(
            item.body,
            Body::VariantColours | Body::ThemeEffects | Body::ThemeConnectors | Body::RuleSets | Body::RuleSources | Body::LinkedRows
        )
        || item.palette.is_some()
}

/// Paints the row's label, cut to the room left, and its chevron when it opens a list.
pub(super) fn paint_label(ui: &Ui, cx: Cx, row: &Row, opens_menu: bool) {
    // A row in a list cut to the room beside its parent (`submenu_placement`) shows as much of its label as fits, and an ellipsis for the rest.
    let label = elided(ui, row.words, &label_font(), row.rect.right() - row.text_x - if opens_menu { 22.0 } else { 6.0 });
    let painter = ui.painter();
    painter.text(pos2(row.text_x, row.rect.center().y), Align2::LEFT_CENTER, &label, label_font(), label_colour(&cx.t, row.enabled));
    if opens_menu {
        icons::chevron(painter, pos2(row.rect.right() - 10.0, row.rect.center().y), 2.5, label_colour(&cx.t, row.enabled));
    }
}

/// Paints the command's shortcut key at the right edge and records the row for KeyTips and tests.
pub(super) fn paint_key(app: &mut DiacraftApp, ui: &Ui, cx: Cx, item: &Ctl, row: &Row, opens_menu: bool) {
    // The key of a command that shows it, at the right edge of the row (`shortcuts::KEY_SHOWN`).
    let painter = ui.painter();
    if let Some(key) = &row.key {
        let edge = row.rect.right() - if opens_menu { 26.0 } else { 10.0 };
        painter.text(
            pos2(edge, row.rect.center().y),
            Align2::RIGHT_CENTER,
            key,
            label_font(),
            if row.enabled { cx.t.text_dim } else { cx.t.text_disabled },
        );
    }
    let element = format!("menu.{}", item.id);
    app.keytips_row(&element, row.resp.id, row.enabled);
    app.note(element, row.rect, row.enabled);
}

/// Offers the row's preview on the page while the pointer rests on it.
pub(super) fn offer_preview(app: &mut DiacraftApp, ui: &Ui, item: &Ctl, row: &Row) {
    // The page shows what the row would do while the pointer rests on it (`gallery_preview.rs`).
    if let Some(command) = item.command {
        app.offer_preview(ui.ctx(), &row.resp, row.enabled, command, || serde_json::from_str(item.args).unwrap_or_else(|_| json!({})));
    }
}

/// Shows the row's tip where it does not open a list, and opens its list or runs its command.
pub(super) fn finish(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, item: &Ctl, row: &Row, opens_menu: bool) {
    // A live row that opens a list beside it shows none: the tip would lie over the list.
    if !(row.enabled && opens_menu) {
        row_tip(app, ui, cx, &row.resp, item, row.enabled);
    }
    if opens_menu {
        // A menu inside a menu opens beside its row. It is as tall as the window lets it be, and in a window too short for it, it scrolls with a bar that
        // is always drawn: egui's own bar shows only under the pointer, so a person saw no sign of the rows below.
        if row.enabled {
            // The list opens on the side of its parent that has room for it, never over the parent (`submenu_placement`). egui opens a submenu to the right of its row (to the
            // left in a right-to-left interface) and falls back by whether the whole popup fits the window: the interface's direction is turned for this one popup to say which
            // side is wanted, and put back, and the arrow keys then open and close it by the side it is on.
            let wanted = menu_width(ui, item.items, false).max(match (item.body, item.palette) {
                (Body::VariantColours, _) => crate::ribbon::color_sets::WIDTH,
                (Body::ThemeEffects | Body::ThemeConnectors, _) => crate::ribbon::scheme_tiles::WIDTH,
                (Body::RuleSets | Body::RuleSources, _) => crate::ribbon::rule_rows::WIDTH,
                (Body::LinkedRows, _) => crate::ribbon::linked_rows::width(ui, &crate::ribbon::linked_rows::read(app)),
                (_, Some(_)) => crate::ribbon::palette::WIDTH,
                _ => 0.0,
            });
            let (side, popup_w) = submenu_side(ui, &row.resp, wanted);
            let (scroll, margin) = (egui::style::ScrollStyle::solid().allocated_width(), egui::Frame::menu(ui.style()).total_margin().sum().x);
            let native = ui.style().right_to_left;
            ui.style_mut().right_to_left = side == Side::Left;
            egui::containers::menu::SubMenu::new().show(ui, &row.resp, |ui| {
                ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                // egui paints the bar's handle in the fill of an idle widget, which the theme makes the list's own white: the handle takes the input border's
                // grey, so that it shows. (The rows paint themselves from the tokens and use no egui widget.)
                ui.visuals_mut().widgets.inactive.bg_fill = cx.t.input_border;
                // (Room for the scroll bar a long list has.) A list cut to the room beside its parent keeps the rows' labels inside it (`menu_row` elides them).
                let wide = wanted.min((popup_w - scroll - margin).max(0.0));
                ui.set_width(wide + ui.spacing().scroll.allocated_width());
                // As tall as its rows, up to `height`. Not cut to the room under the row the menu opened from (what the popup's last size leaves it): a
                // list taller than that is moved up to fit the window, as any menu is.
                let height = submenu_height(ui.ctx().content_rect().height());
                egui::ScrollArea::vertical().max_height(height).min_scrolled_height(height).auto_shrink([true, true]).show(ui, |ui| {
                    if item.body == Body::VariantColours {
                        crate::ribbon::design::colour_rows(app, ui, cx);
                        ui.separator();
                        crate::ribbon::color_sets::rows(app, ui, cx);
                        ui.separator();
                    }
                    if let Some(kind) = crate::ribbon::scheme_tiles::kind_of(item.body) {
                        crate::ribbon::scheme_tiles::tiles(app, ui, cx, kind);
                    }
                    match item.body {
                        Body::RuleSets => crate::ribbon::rule_rows::sets(app, ui, cx),
                        Body::RuleSources => crate::ribbon::rule_rows::sources(app, ui, cx),
                        Body::LinkedRows => crate::ribbon::linked_rows::rows(app, ui, cx),
                        _ => {}
                    }
                    if let Some(palette) = item.palette {
                        crate::ribbon::palette::colour_menu(app, ui, cx, item, palette);
                    }
                    for sub in item.items {
                        super::menu_row(app, ui, cx, sub);
                    }
                    // The arrow keys bring the row the focus comes to into view.
                    menu_scroll::follow_focus(ui);
                });
            });
            ui.style_mut().right_to_left = native;
        }
    } else if row.resp.clicked() && row.enabled {
        app.keep_split_choice(item);
        app.run_ribbon_command(ui.ctx(), item);
        chosen(app, ui);
    }
}
