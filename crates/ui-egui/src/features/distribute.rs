//! Distribute Shapes in the window: Home > Arrange > Position > Distribute Horizontally, Distribute Vertically and More Distribute Options....
//!
//! The window is thin: the two direct entries send `shape.distribute` for the shapes selected on the page on view, and the dialog sends it once, with `guides` when **Create guides and
//! glue shapes to them** is ticked.
//!
//! * The two direct entries are the ways `space_across` and `space_down` (`ribbon/spec.rs`, `DistributeCenter` and `DistributeMiddle`), and their undo steps are named for
//!   them ([`row_label`]); the dialog's step keeps the name of the command.
//! * The dialog has the group Vertical distribution above and Horizontal distribution below, four buttons each, and one choice shared by the eight: a press on one
//!   releases the one pressed, and a press on the one pressed leaves it so. It opens with Horizontal Space pressed ([`START`]), and OK and the guides box are live.
//! * The three entries and the dialog are greyed with fewer than three shapes that a distribution counts, in the words "Distribute needs three shapes or more".

use std::sync::Arc;

use egui::{Context, CornerRadius, Galley, Id, Key, Modifiers, Painter, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::{Value, json};

use diacraft_engine::draw::{DISTRIBUTE_LEAST, distribute_count};
use diacraft_engine::undo_label;
use diacraft_i18n::{n_, tl};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// What the dialog has when it opens: the word of the button pressed, and whether guides are made.
pub(crate) const START: (&str, bool) = ("space_across", false);

/// The most shapes selected that the window counts one by one to grey the entries: with more, three are there.
const COUNTED_UP_TO: usize = 64;

/// The buttons of the Horizontal distribution group.
const HORIZONTAL: [Button; 4] = [
    // i18n: The name of a button of the Distribute Shapes dialog: equal gaps between the shapes.
    ("space_across", n_!("Space"), n_!("Equal gaps across")),
    ("left", n_!("Left"), n_!("Left edges")),
    // i18n: The name of a button of the Distribute Shapes dialog: the centres of the shapes at equal distances.
    ("center", n_!("Center"), n_!("Centers across")),
    ("right", n_!("Right"), n_!("Right edges")),
];

/// The buttons of the Vertical distribution group.
const VERTICAL: [Button; 4] = [
    ("space_down", n_!("Space"), n_!("Equal gaps down")),
    ("top", n_!("Top"), n_!("Top edges")),
    ("middle", n_!("Center"), n_!("Middles down")),
    ("bottom", n_!("Bottom"), n_!("Bottom edges")),
];

/// The Distribute Shapes dialog while it is open.
pub(crate) struct DistributeDialog {
    /// The word of the one button pressed, in whichever group it is: the eight buttons share one choice.
    pub(crate) how: &'static str,
    /// The box **Create guides and glue shapes to them**.
    pub(crate) guides: bool,
    error: Option<String>,
}

/// A button of a group: the word `how` takes, its name, and its tip.
type Button = (&'static str, &'static str, &'static str);

impl DistributeDialog {
    fn new() -> DistributeDialog {
        let (how, guides) = START;
        DistributeDialog { how, guides, error: None }
    }
}

impl DiacraftApp {
    /// What the Distribute Shapes dialog has chosen (`None`: it is closed): the Vertical group's word, the Horizontal group's (one is `null` while the other is pressed) and the box. For the
    /// window state, tests and agents.
    pub(crate) fn distribute_dialog_state(&self) -> Option<Value> {
        self.ui.distribute.as_ref().map(|d| {
            let of = |list: &[Button; 4]| list.iter().find(|button| button.0 == d.how).map(|button| button.0);
            json!({"vertical": of(&VERTICAL), "horizontal": of(&HORIZONTAL), "guides": d.guides})
        })
    }

    /// Whether Distribute can work on the selection: three shapes or more that a distribution counts, in the engine's words.
    pub(crate) fn distribute_enabled(&self) -> std::result::Result<(), String> {
        let Some(doc) = self.session().document() else { return Err("no document open".to_owned()) };
        let selected = self.ui.edit.selection();
        let n = selected.len();
        if n < DISTRIBUTE_LEAST {
            return Err(format!("Distribute needs three shapes or more: {}", selected_words(n)));
        }
        // A few shapes are counted as the engine counts them, so that a connector between two of three is not one of the three; a large selection has its three.
        if n <= COUNTED_UP_TO
            && let Some(page) = self.ui.edit.selection_page()
        {
            let counted = distribute_count(doc, page, selected);
            if counted < DISTRIBUTE_LEAST {
                return Err(format!(
                    "Distribute needs three shapes or more: {counted} of the {n} selected can be distributed (a connector or a line glued at both ends, a guide, and a shape selected with its group are not counted)"
                ));
            }
        }
        Ok(())
    }

    /// `arrange.distribute`: the shapes selected spread the way `how` says (`shape.distribute`), with guides when `guides`.
    pub(crate) fn arrange_distribute(&mut self, how: &str, guides: bool) -> diacraft_engine::Result<()> {
        let call = self.distribute_call(how, guides)?;
        // The outermost command says these words at its end (`app.rs`), in the place of the lock's words alone, which the engine's command made it keep.
        if let Some(said) = self.distribute_with(&call)? {
            self.ui.lock_note = Some(said);
        }
        Ok(())
    }

    /// The `shape.distribute` params that `arrange.distribute` with `how` sends to the shapes selected (the preview of the row makes the same call).
    pub(crate) fn distribute_call(&mut self, how: &str, guides: bool) -> diacraft_engine::Result<Value> {
        let (page, ids) = self.selection_target("arrange.distribute")?;
        Ok(distribute_params(&ids, how, guides, page, row_label(how)))
    }

    /// Sends `call` (`shape.distribute`) and gives what the status bar is to say of it: what the engine says of the shapes a move lock held, and of those a guide could not hold.
    fn distribute_with(&mut self, call: &Value) -> diacraft_engine::Result<Option<String>> {
        let ids: Vec<u32> = call["ids"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|id| u32::try_from(id).ok()).collect();
        let page = call["page"].as_u64().and_then(|page| u32::try_from(page).ok()).unwrap_or(0);
        // A label being typed is sent first, as Align sends it.
        self.commit_pending_text();
        let before = self.session.revision();
        let answer = self.execute("shape.distribute", call)?;
        if self.session.revision() != before {
            self.keep_preview(page, &ids);
        }
        let mut words: Vec<String> = answer["says"].as_str().map(str::to_owned).into_iter().collect();
        let loose: Vec<String> = answer["loose"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|id| format!("Sheet.{id}")).collect();
        if !loose.is_empty() {
            let verb = if loose.len() == 1 { "is" } else { "are" };
            words.push(format!(
                "{} {verb} not glued to a guide: a turned or flipped shape, a line, a shape in a group and one a move lock kept off its guide cannot be.",
                loose.join(", ")
            ));
        }
        Ok((!words.is_empty()).then(|| words.join(" ")))
    }

    /// Opens the Distribute Shapes dialog; one that is open stays as it is.
    pub(crate) fn open_distribute_dialog(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.distribute.is_some() {
            return Ok(());
        }
        self.distribute_enabled().map_err(|msg| diacraft_engine::EngineError::BadParams { cmd: "window.distributeShapes".to_owned(), msg })?;
        self.ui.distribute = Some(DistributeDialog::new());
        Ok(())
    }

    pub(crate) fn close_distribute_dialog(&mut self) {
        self.ui.distribute = None;
    }

    /// OK of the dialog: one distribution, the step named for the command.
    fn apply_distribute_dialog(&mut self) {
        let Some(d) = self.ui.distribute.as_ref() else { return };
        let (how, guides) = (d.how, d.guides);
        let sent = self
            .selection_target("arrange.distribute")
            .and_then(|(page, ids)| self.distribute_with(&distribute_params(&ids, how, guides, page, None)));
        match sent {
            Ok(said) => {
                self.close_distribute_dialog();
                if let Some(said) = said {
                    self.set_notice(&said);
                }
            }
            Err(e) => {
                if let Some(d) = self.ui.distribute.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    /// The dialog over the window.
    pub(crate) fn distribute_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.distribute.is_some() {
            self.distribute_dialog(ctx, t);
        }
    }

    fn distribute_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.distribute.take() else { return };
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("distribute_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new(tl!("Distribute Shapes")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.label(
                RichText::new(tl!("Space three shapes or more evenly between the outermost two. Choose one way, down the page or across it."))
                    .font(theme::font(size::LABEL))
                    .color(t.text_dim),
            );
            ui.add_space(6.0);
            group(ui, tl!("Vertical distribution"), "vertical", &VERTICAL, &mut d.how, &mut seen, &t);
            ui.add_space(6.0);
            group(ui, tl!("Horizontal distribution"), "horizontal", &HORIZONTAL, &mut d.how, &mut seen, &t);
            ui.add_space(6.0);
            let text = RichText::new(tl!("Create guides and glue shapes to them")).font(theme::font(size::LABEL)).color(t.text);
            let check = ui.add(egui::Checkbox::new(&mut d.guides, text));
            seen.push(("distribute.guides".to_owned(), check.rect, true));
            ui.add_space(6.0);
            if let Some(error) = &d.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("distribute.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                widgets::dialog_help(ui, "distribute", None);
                for (label, key, primary) in [(tl!("OK"), "distribute.ok", true), (tl!("Cancel"), "distribute.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if primary { ok = true } else { cancel = true }
                    }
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
            if crate::window::widgets::take_default_enter(ctx) {
                ok = true;
            }
        }
        self.ui.distribute = Some(d);
        if cancel {
            self.close_distribute_dialog();
        } else if ok {
            self.apply_distribute_dialog();
        }
    }
}

/// How many shapes are selected, in words.
fn selected_words(n: usize) -> String {
    match n {
        0 => "nothing is selected".to_owned(),
        1 => "one shape is selected".to_owned(),
        2 => "two shapes are selected".to_owned(),
        n => format!("{n} shapes are selected"),
    }
}

/// The name of the undo step of the menu's row that sends `how`: `None` for a way no row has, which keeps the name of the command.
fn row_label(how: &str) -> Option<&'static str> {
    match how {
        "space_across" => Some(undo_label::DISTRIBUTE_HORIZONTAL_SPACING),
        "space_down" => Some(undo_label::DISTRIBUTE_VERTICAL_SPACING),
        _ => None,
    }
}

/// The params of one `shape.distribute` of `ids` on `page`, its undo step named `label` when that is given.
fn distribute_params(ids: &[u32], how: &str, guides: bool, page: u32, label: Option<&str>) -> Value {
    let mut params = json!({"ids": ids, "how": how, "guides": guides, "page": page});
    if let (Some(label), Some(map)) = (label, params.as_object_mut()) {
        map.insert("label".to_owned(), json!(label));
    }
    params
}

/// The height the names of a group's buttons need at `width`: the tallest of them, since a name may wrap in a language with longer words.
fn names_height(painter: &Painter, list: &[Button; 4], width: f32, t: &Tokens) -> f32 {
    list.iter().map(|button| name_galley(painter, button, width, t.text).size().y).fold(0.0, f32::max)
}

/// The name of a button laid out in `width`, in `colour`.
fn name_galley(painter: &Painter, button: &Button, width: f32, colour: egui::Color32) -> Arc<Galley> {
    painter.layout(diacraft_i18n::text(button.1).to_owned(), theme::font(size::LABEL), colour, width)
}

/// One group of four buttons in a row, each a picture of what it makes above its name. A press chooses the button, and a press on the one chosen leaves it chosen: `how` is the choice of
/// the whole dialog, so that a press in the other group releases this group's button. A button is known by `distribute.<group>.<word>`; its name is the button's accessible name and its
/// tip says what it makes.
fn group(ui: &mut Ui, title: &str, key: &str, list: &[Button; 4], how: &mut &'static str, seen: &mut Vec<(String, Rect, bool)>, t: &Tokens) {
    ui.label(RichText::new(title).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
    let vertical = key == "vertical";
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - gap * 3.0) / 4.0).max(40.0);
    let height = 6.0 + 24.0 + 4.0 + names_height(ui.painter(), list, width - 6.0, t) + 6.0;
    ui.horizontal(|ui| {
        for button in list {
            let (word, name, tip) = *button;
            let on = *how == word;
            let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            let visuals = ui.style().interact_selectable(&resp, on);
            ui.painter().rect(rect, CornerRadius::same(3), visuals.bg_fill, visuals.bg_stroke, StrokeKind::Inside);
            let picture = Rect::from_min_size(Pos2::new(rect.center().x - 17.0, rect.min.y + 6.0), vec2(34.0, 24.0));
            glyph(ui.painter(), picture, vertical, word, t);
            let colour = if on { visuals.fg_stroke.color } else { t.text };
            let galley = name_galley(ui.painter(), button, width - 6.0, colour);
            ui.painter().galley(Pos2::new(rect.center().x - galley.size().x / 2.0, picture.bottom() + 4.0), galley, colour);
            widgets::name_toggle(&resp, true, on, diacraft_i18n::text(name));
            let resp = resp.screen_tip(diacraft_i18n::text(tip));
            seen.push((format!("distribute.{key}.{word}"), rect, true));
            if resp.clicked() {
                *how = word;
            }
        }
    });
}

/// A small picture of what a button makes: three bars along the picture, the outer two at its ends and the middle one where `word` puts it (the gaps even, or its low or high edge
/// or its middle at the middle of the other two's). The Vertical group's picture runs down the page, so its low end is the top.
fn glyph(painter: &Painter, rect: Rect, vertical: bool, word: &str, t: &Tokens) {
    // The sizes of the three bars along the axis, and the length of the picture along it.
    let (a, b, c, span) = (6.0_f32, 12.0_f32, 4.0_f32, 32.0_f32);
    let last_low = span - c;
    let middle_low = match word {
        "left" | "top" => last_low / 2.0,
        "right" | "bottom" => (a + span) / 2.0 - b,
        "center" | "middle" => (a / 2.0 + span - c / 2.0) / 2.0 - b / 2.0,
        _ => a + (last_low - a - b) / 2.0,
    };
    let scale = if vertical { rect.height() } else { rect.width() } / span;
    for (from, length, offset) in [(0.0_f32, a, 2.0_f32), (middle_low, b, 9.0), (last_low, c, 16.0)] {
        let r = if vertical {
            Rect::from_min_size(Pos2::new(rect.min.x + offset + 3.0, rect.min.y + from * scale), vec2(5.0, length * scale))
        } else {
            Rect::from_min_size(Pos2::new(rect.min.x + from * scale, rect.min.y + offset), vec2(length * scale, 4.0))
        };
        painter.rect(r, CornerRadius::same(1), t.icon_fill, Stroke::new(1.0, t.icon_ink), StrokeKind::Inside);
    }
}
