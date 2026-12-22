//! Move Shapes in the window: the dialog of Home › Arrange › Position › Move Shapes... and of View › Macros › Add-Ons › Extras.
//!
//! The window is thin: it reads the fields, turns the drawing's lengths into paper inches, sends one `shape.move_by` for the shapes selected on the page on view, and keeps the shapes
//! selected, a copy made with Duplicate not. The engine holds the rules of the move; its words stay in the dialog.
//!
//! **It opens with an offer**: 1 in across and 0.5 in up, or 25 mm and 12.5 mm on a metric page, and the same offset as a distance of 1.11803 in at 26.56505 deg, with Duplicate
//! clear. The distances count from where the shapes are. The offer is made afresh each time; only the Direction last chosen is kept for the session.
//! **Apply** makes the move with the dialog still open. **OK** after an Apply with nothing changed only closes, since the move is made already; after a change it moves again. **Cancel** closes
//! and takes nothing back (Undo does).

mod draft;

use draft::Draft;

use diacraft_engine::draw::ruler_grid::ruler_grid;
use diacraft_engine::draw::units_per_inch;
use diacraft_engine::stencil::Units;
use diacraft_i18n::tl;
use diacraft_units::Unit;
use egui::{Context, Id, Key, Modifiers, Rect, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::panes::measure::{parse_angle, parse_length};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The most characters a field takes: a length with its unit, or a short sum.
const FIELD_CHARS: usize = 32;

/// How wide a field is, in points.
const FIELD_W: f32 = 110.0;

/// The dialog while it is open.
pub(crate) struct MoveDialog {
    /// The unit the page's lengths are typed and shown in.
    unit: Unit,
    /// Drawing inches to a paper inch: the command takes paper inches.
    k: f64,
    draft: Draft,
    /// What Apply made last, so that OK after it with nothing changed only closes.
    applied: Option<Draft>,
    error: Option<String>,
}

impl MoveDialog {
    /// The parameters of `shape.move_by` for the shapes `ids` of `page`, with the lengths in paper inches, or the words that refuse a field.
    fn params(&self, ids: &[u32], page: u32) -> Result<Value, String> {
        let k = if self.k.is_finite() && self.k > 0.0 { self.k } else { 1.0 };
        let d = &self.draft;
        let length = |text: &str, field: &str| parse_length(text, self.unit).map(|inches| inches / k).map_err(|words| format!("{field}: {words}"));
        let mut out = json!({"ids": ids, "page": page, "duplicate": d.duplicate});
        if d.polar {
            out["distance"] = json!(length(&d.distance, tl!("Distance"))?);
            out["angle"] = json!(parse_angle(&d.angle).map_err(|words| format!("{}: {words}", tl!("Angle")))?);
        } else {
            out["dx"] = json!(length(&d.x, tl!("Horizontal"))?);
            out["dy"] = json!(length(&d.y, tl!("Vertical"))?);
        }
        Ok(out)
    }

    /// Whether the fields hold what Apply made last.
    fn made(&self) -> bool {
        self.applied.as_ref() == Some(&self.draft)
    }
}

impl DiacraftApp {
    /// What the Move Shapes dialog holds (`None`: it is closed). For the window state, tests and agents.
    pub(crate) fn move_dialog_state(&self) -> Option<Value> {
        self.ui.move_shapes.as_ref().map(|d| {
            json!({
                "mode": if d.draft.polar { "distance_angle" } else { "horizontal_vertical" },
                "x": d.draft.x,
                "y": d.draft.y,
                "distance": d.draft.distance,
                "angle": d.draft.angle,
                "duplicate": d.draft.duplicate,
                "applied": d.applied.is_some(),
                "error": d.error,
            })
        })
    }

    /// Opens the dialog on the shapes selected; one that is open stays as it is.
    pub(crate) fn open_move_dialog(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.move_shapes.is_some() {
            return Ok(());
        }
        let (page, _) = self.selection_target("arrange.move_shapes")?;
        let Some(doc) = self.session().document() else { return Ok(()) };
        let unit = ruler_grid(doc, page).map_or(Unit::Inch, |fields| fields.unit);
        let k = units_per_inch(doc, page);
        let metric = Units::of_page(doc, page) == Units::Metric;
        let draft = Draft::starting(self.ui.move_polar, unit, metric);
        self.ui.move_shapes = Some(MoveDialog { unit, k, draft, applied: None, error: None });
        Ok(())
    }

    pub(crate) fn close_move_dialog(&mut self) {
        self.ui.move_shapes = None;
    }

    /// Sends one `shape.move_by` of the selection with what the fields hold → whether it was made. A refusal stays in the dialog, which stays.
    fn send_move(&mut self) -> bool {
        let target = self.selection_target("arrange.move_shapes").map_err(|e| crate::dialogs::shape_data::words(&e));
        let Some(d) = self.ui.move_shapes.as_ref() else { return false };
        let sent = target.and_then(|(page, ids)| d.params(&ids, page).map(|params| (page, ids, params)));
        let answer = sent.and_then(|(page, ids, params)| {
            self.commit_pending_text();
            self.execute("shape.move_by", &params).map(|_| (page, ids)).map_err(|e| crate::dialogs::shape_data::words(&e))
        });
        match answer {
            Ok((page, ids)) => {
                // The shapes named stay selected, with Duplicate too: the copy is not selected. Their outlines are painted where they went.
                self.select(&ids);
                self.keep_preview(page, &ids);
                if let Some(d) = self.ui.move_shapes.as_mut() {
                    d.applied = Some(d.draft.clone());
                    d.error = None;
                }
                true
            }
            Err(words) => {
                if let Some(d) = self.ui.move_shapes.as_mut() {
                    d.error = Some(words);
                }
                false
            }
        }
    }

    /// OK: closes after an Apply of the same fields; else makes the move and closes if it was made.
    fn ok_move_dialog(&mut self) {
        let made = self.ui.move_shapes.as_ref().is_some_and(MoveDialog::made);
        if made || self.send_move() {
            self.close_move_dialog();
        }
    }

    pub(crate) fn move_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.move_shapes.is_none() {
            return;
        }
        // Enter is OK, but not while a box has the keyboard: there Enter ends the typing.
        let typing = ctx.text_edit_focused();
        let Some(mut d) = self.ui.move_shapes.take() else { return };
        let (mut apply, mut ok, mut cancel) = (false, false, false);
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("move_shapes_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new(tl!("Move Shapes")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.label(RichText::new(tl!("Move the shapes selected from where they are.")).font(theme::font(size::LABEL)).color(t.text_dim));
            ui.add_space(6.0);
            direction(ui, &t, &mut d, &mut seen);
            ui.add_space(6.0);
            // i18n: A check box of the Move Shapes dialog: a copy is moved and the shapes stay.
            let words = RichText::new(tl!("Duplicate")).font(theme::font(size::LABEL)).color(t.text);
            let copy = ui.checkbox(&mut d.draft.duplicate, words);
            seen.push(("move.duplicate".to_owned(), copy.rect, true));
            ui.add_space(8.0);
            if let Some(error) = &d.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("move.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                widgets::dialog_help(ui, "move_shapes", None);
                for (label, key, action) in
                    [(tl!("Apply"), "move.apply", &mut apply), (tl!("OK"), "move.ok", &mut ok), (tl!("Cancel"), "move.cancel", &mut cancel)]
                {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    *action = b.clicked();
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            }
            if !typing && crate::window::widgets::take_default_enter(ctx) {
                ok = true;
            }
        }
        self.ui.move_polar = d.draft.polar;
        self.ui.move_shapes = Some(d);
        if cancel {
            self.close_move_dialog();
        } else if ok {
            self.ok_move_dialog();
        } else if apply {
            self.send_move();
        }
    }
}

/// The two ways to say where: Horizontal/Vertical or Distance/Angle, and the two boxes of the way chosen. The boxes are known by `move.<name>`.
fn direction(ui: &mut Ui, t: &Tokens, d: &mut MoveDialog, seen: &mut Vec<(String, Rect, bool)>) {
    ui.label(RichText::new(tl!("Direction")).font(theme::font(size::LABEL)).strong().color(t.text_dim));
    ui.horizontal(|ui| {
        for (polar, key, words) in [(false, "move.mode.xy", tl!("Horizontal/Vertical")), (true, "move.mode.polar", tl!("Distance/Angle"))] {
            let radio = ui.radio(d.draft.polar == polar, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
            seen.push((key.to_owned(), radio.rect, true));
            if radio.clicked() {
                d.draft.polar = polar;
                d.error = None;
            }
        }
    });
    let fields = if d.draft.polar {
        [(tl!("Distance"), "move.distance", &mut d.draft.distance), (tl!("Angle"), "move.angle", &mut d.draft.angle)]
    } else {
        [(tl!("Horizontal"), "move.x", &mut d.draft.x), (tl!("Vertical"), "move.y", &mut d.draft.y)]
    };
    egui::Grid::new("move.fields").num_columns(2).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
        for (caption, key, text) in fields {
            ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
            let edit =
                ui.add(egui::TextEdit::singleline(text).id_salt(key).desired_width(FIELD_W).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
            edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, caption));
            seen.push((key.to_owned(), edit.rect, true));
            ui.end_row();
        }
    });
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/move_shapes/tests.rs"]
mod tests;
