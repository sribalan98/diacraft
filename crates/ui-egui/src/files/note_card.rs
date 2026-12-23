//! The card a note is told in over the drawing area: paragraphs in a column, which scrolls when they need more height than there is, and a button that closes the card.
//! The import card (`open_note.rs`) and the save note (`save_note.rs`) are each one. A card is no modal: the window keeps taking keys and the pointer.

use egui::{Align2, Color32, Context, CornerRadius, FontId, Frame, Id, Margin, Order, Pos2, Rect, ScrollArea, Sense, Stroke, Ui, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The space between two paragraphs, in points.
const GAP: f32 = 6.0;

/// What one card shows, where, and how much room it has.
pub(super) struct NoteCard<'a> {
    /// What the card's area and its scroll area are told apart by.
    pub(super) id: &'static str,
    /// The card's name for the control channel; its button's is this with `.dismiss`.
    pub(super) element: &'static str,
    /// Which card this is: a card that scrolls keeps its place under it.
    pub(super) serial: u64,
    /// The paragraphs.
    pub(super) parts: &'a [String],
    /// The face of the first paragraph; the others are in the plain one.
    pub(super) first: FontId,
    /// A heading above the paragraphs, in the strong face.
    pub(super) heading: Option<&'a str>,
    /// A picture beside the paragraphs, and its width.
    pub(super) art: Option<(crate::Asset, f32)>,
    /// The most width the words take.
    pub(super) words_width: f32,
    /// The most height the paragraphs take before they scroll.
    pub(super) room: f32,
    /// The middle of the card's top edge.
    pub(super) top: Pos2,
    /// The button's name, and its ScreenTip.
    pub(super) close: (&'static str, &'static str),
}

impl DiacraftApp {
    /// Draws `card` over the drawing area. → where it is, and whether its button was clicked.
    pub(super) fn note_card(&mut self, ctx: &Context, t: Tokens, card: &NoteCard<'_>) -> (Rect, bool) {
        let mut dismissed = false;
        let shown = egui::Area::new(Id::unique(card.id)).order(Order::Foreground).pivot(Align2::CENTER_TOP).fixed_pos(card.top).show(ctx, |ui| {
            // The words that need more height than there is scroll, in a box that height; every other card is as tall as its words.
            let needs = paragraphs_height(ui, card.parts, &card.first, t.text, card.words_width);
            Frame::new()
                .fill(t.ribbon_fill)
                .stroke(Stroke::new(1.0, t.notice_text))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        if let Some((asset, width)) = card.art {
                            self.illustration(ui, asset, width, &t);
                        }
                        ui.scope(|ui| {
                            ui.set_max_width(card.words_width);
                            // A column: the scope takes the row's layout, which would put the paragraphs side by side.
                            ui.vertical(|ui| {
                                if let Some(heading) = card.heading {
                                    let label = ui
                                        .add(egui::Label::new(egui::RichText::new(heading).font(theme::font_strong(size::TAB)).color(t.text)).wrap());
                                    label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, heading));
                                    ui.add_space(4.0);
                                }
                                if needs > card.room {
                                    ScrollArea::vertical()
                                        .id_salt((card.id, card.serial))
                                        .min_scrolled_height(card.room)
                                        .max_height(card.room)
                                        .auto_shrink([false, false])
                                        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysVisible)
                                        .show(ui, |ui| paragraphs(ui, card.parts, &card.first, &t));
                                } else {
                                    paragraphs(ui, card.parts, &card.first, &t);
                                }
                            });
                        });
                        let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                        widgets::name_button(&resp, true, card.close.0);
                        widgets::paint_button_bg(ui, rect, &resp, true, false, &t, 4);
                        let c = rect.center();
                        let ink = Stroke::new(1.4, t.text);
                        ui.painter().line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], ink);
                        ui.painter().line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], ink);
                        if resp.screen_tip(card.close.1).clicked() {
                            dismissed = true;
                        }
                        self.note(format!("{}.dismiss", card.element), rect, true);
                    });
                })
                .response
                .rect
        });
        self.note(card.element, shown.inner, true);
        (shown.inner, dismissed)
    }
}

/// The paragraphs, one under the other, each wrapped to the width the column has; the first is in the face `first`.
fn paragraphs(ui: &mut Ui, parts: &[String], first: &FontId, t: &Tokens) {
    for (at, part) in parts.iter().enumerate() {
        if at > 0 {
            ui.add_space(GAP);
        }
        let font = if at == 0 { first.clone() } else { theme::font(size::TAB) };
        let label = ui.add(egui::Label::new(egui::RichText::new(part).font(font).color(t.text)).wrap());
        label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, part));
    }
}

/// The height the paragraphs take wrapped to `width`, as [`paragraphs`] lays them out, and the gaps. **Measured, so that the card is the height of its words in the frame
/// it is first drawn**: a scroll area in a row takes the row's height to be the room it has, so it is used only when the words need more than the drawing area gives.
fn paragraphs_height(ui: &Ui, parts: &[String], first: &FontId, colour: Color32, width: f32) -> f32 {
    let plain = theme::font(size::TAB);
    let lines: f32 = ui.fonts_mut(|fonts| {
        parts
            .iter()
            .enumerate()
            .map(|(at, part)| fonts.layout(part.clone(), if at == 0 { first.clone() } else { plain.clone() }, colour, width).size().y)
            .sum()
    });
    lines + GAP * parts.len().saturating_sub(1) as f32
}
