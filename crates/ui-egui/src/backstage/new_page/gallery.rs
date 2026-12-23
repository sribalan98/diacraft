//! The heading row, the open detail and the samples tab of the New page.

use egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, text_width, tip};

use super::{Card, HEADING_ROW, NewTab};

/// The headings of the New page along a row, wrapping to the next where the window is narrow, with the line below them. → where that line is.
pub(super) fn new_headings(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, body: Rect) -> f32 {
    // The headings run along a row and wrap to the next when the window is narrow, so that none lies outside it.
    let mut x = body.left();
    let mut y = body.top() + 56.0;
    for tab in NewTab::ALL {
        let heading = tab.heading();
        let font = theme::font(size::TAB + 1.0);
        let w = text_width(ui, heading, &font);
        if x > body.left() && x + w + 8.0 > body.right() {
            x = body.left();
            y += HEADING_ROW;
        }
        let r = Rect::from_min_size(pos2(x, y), vec2(w + 8.0, 26.0));
        let enabled = tab.works();
        let on = app.ui.new_page.tab == tab;
        let resp = ui.interact(r, ui.scope_id().with(("new_heading", heading)), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_toggle(&resp, enabled, on, heading);
        let colour = if !enabled {
            t.text_disabled
        } else if on {
            t.text
        } else {
            t.text_dim
        };
        ui.painter().text(pos2(r.left() + 4.0, r.center().y), Align2::LEFT_CENTER, heading, font, colour);
        if on {
            ui.painter().hline(r.left()..=r.right(), y + 29.0, Stroke::new(2.0, t.accent));
        }
        app.note(format!("backstage.heading.{heading}"), r, enabled);
        if resp.menu_tip(tip(heading, enabled)).clicked() && enabled {
            app.ui.new_page.tab = tab;
            app.ui.new_page.close_detail();
            if tab == NewTab::Samples {
                app.ui.new_page.query.clear();
            }
        }
        x += w + 36.0;
    }
    ui.painter().hline(body.left()..=body.right(), y + 30.0, Stroke::new(1.0, t.separator));
    y
}

/// The detail of a template in place of the gallery, when one is open and still listed. → whether the detail was shown.
pub(super) fn new_detail(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, area: Rect, tab: NewTab, cards: &[Card]) -> bool {
    // The detail of a template, in place of the gallery (a template the engine no longer lists has none to show).
    let detail = app.ui.new_page.detail.clone().and_then(|id| cards.iter().find(|c| c.id == id).cloned());
    if app.ui.new_page.detail.is_some() && (detail.is_none() || !matches!(tab, NewTab::Featured | NewTab::Templates)) {
        app.ui.new_page.detail = None;
    }
    if let Some(card) = detail.filter(|_| matches!(tab, NewTab::Featured | NewTab::Templates)) {
        app.template_detail(ui, t, area, &card);
        return true;
    }
    false
}

/// The samples page in `area`, when that is the heading open. → whether it was shown.
pub(super) fn new_samples(app: &mut DiacraftApp, ui: &mut Ui, t: &Tokens, area: Rect, tab: NewTab) -> bool {
    // The samples have their own scroll areas: the tiles, and the information pane beside them.
    if tab == NewTab::Samples {
        app.sample_page(ui, t, area);
        return true;
    }
    false
}
