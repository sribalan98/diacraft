//! Org Chart > Shapes > Change Style: the ten families of org chart
//! shapes in the reference's Change Style order, no Compact, beside Card Styles.
//!
//! A tile sends `window.orgChartDo {op: "family", value: id}`, which runs `orgchart.change_family` on the page on view, with
//! the mark of Apply Automatic Layouts to Shape Styles under the tiles (`spec.rs` `ORG_FAMILY_ITEMS`) as its `layout`, and
//! opens the family's stencil in the Shapes window; `docs/commands/window.md` gives both window commands. The list is the engine's
//! (`org_family::families`), and a tile's picture is the family itself: three positions dropped from its own stencil (`org_family::sample`),
//! drawn by the renderer the first time the menu opens at a screen's scale. Two dialogs of a position's right-click menu are here too
//! (listed in `dialogs::drop::OWN`): Arrange Subordinates..., which runs `orgchart.arrange`, and Change Picture..., which opens the
//! picture chooser of `orgchart.picture_set`.

use std::collections::HashMap;

use diacraft_engine::draw::relayout::{org_family, org_style};
use diacraft_i18n::tc;
use diacraft_render::{Renderer, View};
use egui::{
    ColorImage, Context, CornerRadius, Id, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2,
};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::{Cx, chosen};
use crate::window::theme::{self, Tokens, size};

/// The tiles in a row of the gallery, a tile's size in points, and the height of the picture in it (as the styles' gallery).
const COLUMNS: usize = 4;
const TILE: egui::Vec2 = vec2(96.0, 76.0);
const PICTURE_HEIGHT: f32 = 58.0;
const GAP: f32 = 6.0;

/// The width the menu has for its tiles, in points.
pub(crate) const WIDTH: f32 = COLUMNS as f32 * TILE.x + (COLUMNS as f32 - 1.0) * GAP + 16.0;

/// The arrangements the dialog offers: the words of `orgchart.arrange` and their names.
const ARRANGEMENTS: [(&str, &str); 4] = [
    ("horizontal", "Horizontal"),
    ("vertical_right", "Vertical, to the Right"),
    ("vertical_left", "Vertical, to the Left"),
    ("inherit", "Same as the Chart"),
];

/// What the window keeps of the gallery: the pictures of the tiles, by id and by the pixels they were drawn at (one set of pixels at a time).
#[derive(Default)]
pub struct Gallery {
    pictures: HashMap<(String, u32), TextureHandle>,
}

/// The Arrange Subordinates dialog of a position: the page, the position, the arrangement chosen, and why it could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ArrangeDialog {
    page: u32,
    id: u32,
    chosen: &'static str,
    error: Option<String>,
}

impl DiacraftApp {
    /// The picture of the tile of family `id` at `width` pixels, drawn when it is not kept.
    fn org_family_picture(&mut self, ctx: &Context, renderer: &mut Option<Renderer>, id: &str, width: u32) -> Option<TextureHandle> {
        let key = (id.to_owned(), width);
        if let Some(kept) = self.ui.org_families.pictures.get(&key) {
            return Some(kept.clone());
        }
        // A zoom or a screen of another scale asks for another width: the pictures of the width before are let go, so that the cache holds one set.
        self.ui.org_families.pictures.retain(|(_, kept), _| *kept == width);
        let made = draw_picture(ctx, renderer.get_or_insert_with(Renderer::new), id, width)?;
        self.ui.org_families.pictures.insert(key, made.clone());
        Some(made)
    }

    /// The family the tile marks: the page's own choice, else the family its positions are of (none when they are of several), else, on a page with no
    /// position, the family a drop takes, Outline.
    fn org_family_worn(&mut self) -> Option<String> {
        if self.ui.org.chosen {
            return self.ui.org.family.clone();
        }
        let page = self.current_page()?;
        org_family::family_of_page(self.session.document()?, page).or_else(|| self.ui.org.family.clone())
    }

    /// Opens Arrange Subordinates for the position `id` of `page` (its right-click menu, listed in `dialogs::drop::OWN`).
    pub(crate) fn open_org_arrange(&mut self, page: u32, id: u32) {
        let (chosen, error) = match self.session.execute("orgchart.info", &json!({"page": page, "ids": [id]})) {
            Ok(answer) => {
                let chosen = answer["selected"][0]["arrangement"]
                    .as_str()
                    .and_then(|word| ARRANGEMENTS.iter().find(|(w, _)| *w == word).map(|(w, _)| *w))
                    .unwrap_or("inherit");
                (chosen, None)
            }
            Err(e) => ("inherit", Some(crate::dialogs::shape_data::words(&e))),
        };
        self.ui.org_arrange = Some(ArrangeDialog { page, id, chosen, error });
    }

    /// Opens the picture chooser for the position `id` (Change Picture... of its right-click menu).
    pub(crate) fn open_org_picture(&mut self, id: u32) {
        self.select(&[id]);
        if let Err(e) = self.command_insert_picture_for(Some(id), None) {
            self.set_notice(&e.to_string());
        }
    }

    /// The Arrange Subordinates dialog: four choices, OK and Cancel. OK runs `orgchart.arrange`, one undo step; Cancel writes nothing.
    pub(crate) fn org_arrange_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.org_arrange.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(String, Rect)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("org_arrange_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(300.0);
            ui.label(RichText::new("Arrange Subordinates").font(theme::font(size::TAB + 1.0)).color(t.text));
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("org_arrange.error".to_owned(), said.rect));
            }
            ui.add_space(6.0);
            for (word, name) in ARRANGEMENTS {
                let r = ui.radio_value(&mut dialog.chosen, word, RichText::new(name).font(theme::font(size::LABEL)));
                seen.push((format!("org_arrange.{word}"), r.rect));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "org_arrange", None);
                for (label, key, is_ok) in [("OK", "org_arrange.ok", true), ("Cancel", "org_arrange.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect));
                    if b.clicked() {
                        if is_ok { ok = true } else { cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in seen {
            self.note(name, rect, true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if ok {
            let params = json!({"id": dialog.id, "arrangement": dialog.chosen, "page": dialog.page});
            if let Err(e) = self.execute("orgchart.arrange", &params) {
                self.set_notice(&e.to_string());
            }
        } else if !cancel {
            self.ui.org_arrange = Some(dialog);
        }
    }
}

impl std::fmt::Debug for Gallery {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Gallery").field("pictures", &self.pictures.len()).finish()
    }
}

/// The picture of the family `id`, `width` pixels wide, or `None` when it could not be drawn.
fn draw_picture(ctx: &Context, renderer: &mut Renderer, id: &str, width: u32) -> Option<TextureHandle> {
    let doc = org_family::sample(id).ok()?;
    let page = doc.first_foreground_page()?.id;
    let view = View::fit_page(&doc, page, f64::from(width) / org_style::SAMPLE_WIDTH)?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("org-family-tile-{id}-{width}"), image, TextureOptions::LINEAR))
}

/// One tile of the gallery: `refusal` is why it cannot be chosen (the engine's words for `orgchart.change_family`), `None` when it can.
fn tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, refusal: Option<&str>, (id, name): (&str, &str), picture: Option<&TextureHandle>, current: bool) {
    let enabled = refusal.is_none();
    let (rect, resp) = ui.allocate_exact_size(TILE, if enabled { Sense::click() } else { Sense::hover() });
    crate::window::widgets::name_toggle(&resp, enabled, current, name);
    let t = &cx.t;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), if current { t.accent_soft } else { t.input_fill });
    let picture_box = Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(rect.width() - 4.0, PICTURE_HEIGHT - 2.0));
    if let Some(picture) = picture {
        if enabled {
            painter.image(picture.id(), picture_box, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        } else {
            painter.rect_filled(picture_box, CornerRadius::same(2), t.icon_fill_disabled);
        }
    }
    let colour = if enabled { t.text } else { t.text_disabled };
    painter.text(pos2(rect.center().x, rect.bottom() - 9.0), egui::Align2::CENTER_CENTER, name, theme::font(size::LABEL), colour);
    let ring = if current {
        Stroke::new(2.0, t.accent)
    } else if resp.hovered() && enabled {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
    if enabled && resp.has_focus() {
        painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(2.0, t.text), StrokeKind::Outside);
    }
    resp.clone().menu_tip(match refusal {
        None => name.to_owned(),
        Some(why) => format!("{name} ({why})"),
    });
    app.note(format!("menu.orgchart.family.{id}"), rect, enabled);
    if resp.clicked() && enabled {
        app.run_ribbon_params(ui.ctx(), "window.orgChartDo", &json!({"op": "family", "value": id}));
        chosen(app, ui);
    }
}

/// The inside of the Change Style menu: the ten families of the reference's Change Style order, four across.
pub(crate) fn gallery_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    // The families can be chosen on any page of a drawing, one with no position too: the page keeps the choice for the next drop.
    let refusal = app.command_enabled("orgchart.change_family").err();
    let worn = app.org_family_worn();
    let pixels = ((TILE.x - 4.0) * ui.ctx().pixels_per_point()).round().clamp(32.0, 512.0) as u32;
    let mut renderer = None;
    ui.label(RichText::new(tc!("ribbon", "Families")).font(theme::font(size::LABEL)).color(cx.t.text_dim));
    let list = org_family::families();
    for row in list.chunks(COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (id, name) in row {
                let picture = app.org_family_picture(ui.ctx(), &mut renderer, id, pixels);
                tile(app, ui, cx, refusal.as_deref(), (id, name), picture.as_ref(), worn.as_deref() == Some(*id));
            }
        });
        ui.add_space(4.0);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/org/family/tests.rs"]
mod tests;
