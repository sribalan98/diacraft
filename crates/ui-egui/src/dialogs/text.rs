//! The Text dialog: F11 and the launchers of the Font and Paragraph groups.
//!
//! It has six tabs: Font, Character, Paragraph, Text Block, Tabs and Bullets. Each control starts from what
//! the selection has, read when the dialog opens from `shape.formatting` and `text.settings` (a style some shapes have is half pressed,
//! a value they differ in is blank). The dialog works on a draft and applies on OK (ours, as Page Setup does): what was changed goes in one
//! `text.format`, one undo step, and Cancel and Escape write nothing. With a text box open it formats the characters selected in it,
//! and the box opens again with the same selection. The Tabs tab sends the slot change of its list, and a selected group is one
//! shape whose list is its own stops. `docs/commands/format.md` gives the rules, "Tab stops" above all.

mod dialog_phases;
mod font_sections;
mod open;
mod spacing;
mod tabs_panel;
mod text_tab;

pub(crate) use text_tab::TextTab;

use diacraft_engine::formatting::{BulletSize, LineSpacing, Position, Rgb, TabAlign, TabSlots, TabStop, TextSettings};
use diacraft_engine::undo_label;
use diacraft_units::Unit;
use dialog_phases::{text_dialog_content_height, text_dialog_list_open};
use egui::{Context, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use font_sections::{font_color_section, font_face_section, font_general_section, font_other_section, font_size_section, font_style_section};
use serde_json::{Map, Value, json};
use spacing::Spacing;
use tabs_panel::{default_tab_stops, tab_action, tab_stop_alignment, tab_stop_buttons, tab_stop_position, tab_stops_list, tabs_differ_note};

use crate::app::DiacraftApp;
use crate::features::format::{MAX_LOOKED_AT, Pressed};
use crate::help::ScreenTips as _;
use crate::panes::measure::{length_text, number_text, parse_length};
use crate::window::language_list::{LanguageBox, language_box};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The Size list of the Font tab, in points.
pub(crate) const SIZE_LIST: [u32; 14] = [6, 8, 9, 10, 11, 12, 14, 16, 18, 24, 30, 36, 48, 60];
/// The Scale list of the Character tab, in percent.
pub(crate) const SCALE_LIST: [u32; 8] = [200, 150, 100, 90, 80, 66, 50, 33];
/// The Case choices: the word `text.format` takes and the caption.
const CASES: [(&str, &str); 4] = [("normal", "Normal"), ("all_caps", "All Caps"), ("initial_caps", "Initial Caps"), ("small_caps", "Small Caps")];
/// The Position choices.
const POSITIONS: [(Position, &str); 3] = [(Position::Normal, "Normal"), (Position::Superscript, "Superscript"), (Position::Subscript, "Subscript")];

/// The bullet styles: the number of `Bullet` and the name a screen reader says, after the Home tab's Bullets menu's captions
/// with "bullet" added, as the boxes show only the mark.
const BULLETS: [(u8, &str); 8] = [
    (0, "No bullet"),
    (1, "Round bullet"),
    (2, "Circle bullet"),
    (3, "Square bullet"),
    (4, "Hollow square bullet"),
    (5, "Diamond bullet"),
    (6, "Arrow bullet"),
    (7, "Check mark bullet"),
];

/// The most characters a box of the dialog takes.
const BOX_CHARS: usize = 64;

/// The keys the Font tab and the Paragraph tab write: an OK that changes only these keeps `text.format`'s own name, for the reference's was not read for those two tabs.
const UNREAD_TAB_KEYS: [&str; 19] = [
    "font",
    "size",
    "color",
    "bold",
    "italic",
    "underline",
    "strike",
    "case",
    "position",
    "language",
    "transparency",
    "align",
    "ind_left",
    "ind_right",
    "ind_first",
    "space_before",
    "space_after",
    "line_spacing",
    "line_height",
];

/// What the selection has, read when the dialog opens: what each control starts from. `None` is a value the shapes differ in (shown blank).
#[derive(Clone, Debug)]
struct Start {
    font: Option<String>,
    size: Option<f64>,
    colour: Option<Rgb>,
    bold: Pressed,
    italic: Pressed,
    underline: Pressed,
    strike: Pressed,
    align: Option<&'static str>,
    valign: Option<&'static str>,
    case: Option<&'static str>,
    position: Option<Position>,
    language: Option<String>,
    transparency: Option<f64>,
    scale: Option<f64>,
    spacing: Option<f64>,
    ind_left: Option<f64>,
    ind_right: Option<f64>,
    ind_first: Option<f64>,
    space_before: Option<f64>,
    space_after: Option<f64>,
    line: Option<LineSpacing>,
    margins: [Option<f64>; 4],
    /// The shapes read have different tab stops: the list opens on the first shape's (`tabs_first`).
    tabs_differ: bool,
    /// The stops of the first shape read, the first selected, DiaCraft's primary: the list the dialog opens with, which OK sends the change from (`tabs_params`).
    tabs_first: Vec<TabStop>,
    default_tab: Option<f64>,
    bullet: Option<u8>,
    bullet_chars: Option<String>,
    bullet_size: Option<BulletSize>,
    text_position: Option<f64>,
}

/// What the person changed: `None` is left alone. Boxes hold the text typed, read on OK.
#[derive(Clone, Debug, Default)]
struct Draft {
    font: Option<String>,
    size: Option<String>,
    colour: Option<String>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    strike: Option<bool>,
    align: Option<&'static str>,
    valign: Option<&'static str>,
    case: Option<&'static str>,
    position: Option<Position>,
    language: Option<String>,
    transparency: Option<String>,
    scale: Option<String>,
    spacing: Option<Spacing>,
    spacing_by: Option<String>,
    ind_left: Option<String>,
    ind_right: Option<String>,
    ind_first: Option<String>,
    space_before: Option<String>,
    space_after: Option<String>,
    line: Option<String>,
    margins: [Option<String>; 4],
    tabs: Option<Vec<TabStop>>,
    /// Whether Remove All was pressed.
    tabs_removed_all: bool,
    default_tab: Option<String>,
    bullet: Option<u8>,
    bullet_chars: Option<String>,
    bullet_size: Option<String>,
    text_position: Option<String>,
}

/// The Tabs tab's own boxes: the place typed, the alignment chosen for it and the stop selected in the list.
#[derive(Clone, Debug)]
struct TabsBox {
    position: String,
    align: TabAlign,
    selected: Option<usize>,
    /// Whether the person changed the position box since the stop was selected: a change of alignment alone keeps the stored position.
    position_changed: bool,
}

/// The Text dialog while it is open.
pub(crate) struct TextDialog {
    pub(crate) tab: TextTab,
    start: Start,
    draft: Draft,
    filter: String,
    language_filter: String,
    /// Every language a person may pick: the tag and its English name, by name.
    languages: Vec<(String, String)>,
    /// The unit the paper lengths are shown in ([`paper_unit`]): the indents, the tab stops, the default stop distance and where the text after a bullet
    /// starts. The spacing, the margins and an exact line height are shown in points, and a scale, a transparency, a line spacing and a bullet size in
    /// percent. A length's box takes a length typed in any unit.
    unit: Unit,
    stops: TabsBox,
    error: Option<String>,
}

/// One control of the Text dialog: its caption and accessible name, its shown text or caption, its draft or on state, and whether it works.
struct Field<'a, T, S> {
    label: &'a str,
    name: &'a str,
    shown: T,
    draft: S,
    enabled: bool,
}

impl DiacraftApp {
    /// Whether the Text dialog is open, and on which tab.
    pub(crate) fn text_dialog_tab(&self) -> Option<&'static str> {
        self.ui.text_dialog.as_ref().map(|d| d.tab.name())
    }

    /// Opens the Text dialog on `tab`; one that is open changes tab.
    pub(crate) fn open_text_dialog(&mut self, tab: TextTab) -> diacraft_engine::Result<()> {
        if let Some(dialog) = self.ui.text_dialog.as_mut() {
            dialog.tab = tab;
            return Ok(());
        }
        self.command_enabled("format.text")
            .map_err(|reason| diacraft_engine::EngineError::Disabled { cmd: "window.textDialog".to_owned(), reason })?;
        self.refresh_format_view();
        let mut start = self.text_dialog_start();
        let unit = self.text_page_settings(&mut start)?;
        self.ui.text_dialog = Some(TextDialog {
            tab,
            start,
            draft: Draft::default(),
            filter: String::new(),
            language_filter: String::new(),
            languages: crate::window::language_list::languages(),
            unit,
            stops: TabsBox { position: String::new(), align: TabAlign::Left, selected: None, position_changed: false },
            error: None,
        });
        Ok(())
    }

    /// The case the shapes' first runs agree on, from the format view (Initial Caps has no button of its own).
    fn case_of_view(&self) -> Option<&'static str> {
        let view = self.format_view()?;
        let first = view.looks.first()?.case;
        view.looks.iter().all(|l| l.case == first).then(|| first.word())
    }

    /// The page, the shapes and the character the dialog reads its values from: the open text box's shape at the start of its selection, or the shapes selected.
    fn text_dialog_target(&mut self) -> Option<(u32, Vec<u32>, Option<usize>)> {
        if let Some(open) = self.open_text_selection() {
            return Some((open.page, vec![open.id], open.range.map(|(from, _)| from)));
        }
        let (page, mut ids) = self.selection_here()?;
        ids.truncate(MAX_LOOKED_AT);
        Some((page, ids, None))
    }

    pub(crate) fn close_text_dialog(&mut self) {
        self.ui.text_dialog = None;
    }

    /// The `format.text` parameters of what was changed. Words for a value that is not one the box takes.
    fn text_dialog_params(&self) -> Result<Map<String, Value>, String> {
        let Some(dialog) = &self.ui.text_dialog else { return Ok(Map::new()) };
        let (d, s, unit) = (&dialog.draft, &dialog.start, dialog.unit);
        let mut p = Map::new();
        for part in [font_params, character_params, paragraph_params, block_params, tabs_params, bullets_params] {
            part(d, s, unit, &mut p)?;
        }
        Ok(p)
    }

    fn apply_text_dialog(&mut self) {
        let params = match self.text_dialog_params() {
            Ok(p) => p,
            Err(words) => {
                if let Some(d) = self.ui.text_dialog.as_mut() {
                    d.error = Some(words);
                }
                return;
            }
        };
        if params.is_empty() {
            self.close_text_dialog();
            return;
        }
        let mut params = params;
        // The OK is named as the reference app names it, where it was read to: after a change on a tab it was not read for alone, the command keeps its own name.
        if params.keys().any(|key| !UNREAD_TAB_KEYS.contains(&key.as_str())) {
            params.insert("label".to_owned(), json!(undo_label::CHARACTER_PROPERTIES));
        }
        match self.execute("format.text", &Value::Object(params)) {
            Ok(_) => self.close_text_dialog(),
            Err(e) => {
                if let Some(d) = self.ui.text_dialog.as_mut() {
                    d.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn text_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(280.0, 470.0);
        let content_h = text_dialog_content_height(screen);
        let typing = ctx.text_edit_focused();
        let list_open = text_dialog_list_open(ctx);
        self.start_text_dialog_fonts(ctx);
        let Some(mut dialog) = self.ui.text_dialog.take() else { return };
        self.refresh_text_dialog_font(&mut dialog);
        let (mut ok, mut cancel) = (false, false);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let fonts = self.ui.format.fonts.families();
        let modal = egui::Modal::new(Id::unique("text_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Text").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for tab in TextTab::ALL {
                    let r =
                        ui.add(egui::Button::selectable(dialog.tab == tab, RichText::new(tab.name()).font(theme::font(size::LABEL)).color(t.text)));
                    seen.push((format!("textdialog.tab.{}", tab.name()), r.rect, true));
                    if r.clicked() {
                        dialog.tab = tab;
                    }
                }
            });
            ui.add_space(6.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            let content = egui::ScrollArea::vertical()
                .id_salt("text_dialog_content")
                .min_scrolled_height(content_h)
                .max_height(content_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width - 14.0);
                    match dialog.tab {
                        TextTab::Font => font_tab(ui, &t, &mut dialog, fonts.as_deref().map(Vec::as_slice), &mut seen),
                        TextTab::Character => character_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::Paragraph => paragraph_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::TextBlock => block_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::Tabs => tabs_tab(ui, &t, &mut dialog, &mut seen),
                        TextTab::Bullets => bullets_tab(ui, &t, &mut dialog, &mut seen),
                    }
                });
            seen.push(("textdialog.content".to_owned(), content.inner_rect, true));
            ui.add_space(6.0);
            if let Some(error) = &dialog.error {
                ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "text", Some(dialog.tab.name()));
                for (label, key, primary) in [("OK", "textdialog.ok", true), ("Cancel", "textdialog.cancel", false)] {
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
        if !list_open && !egui::Popup::is_any_open(ctx) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                cancel = true;
            }
            if !typing && crate::window::widgets::take_default_enter(ctx) {
                ok = true;
            }
        }
        self.ui.text_dialog = Some(dialog);
        if cancel {
            self.close_text_dialog();
        } else if ok {
            self.apply_text_dialog();
        }
    }
}

/// How a tri-state style shows and what a press makes of it: half pressed (the shapes differ) goes on, on goes off, off goes on.
fn next(state: Pressed) -> bool {
    state != Pressed::On
}

/// The one value every shape's settings agree on, or `None`.
fn agree<T: PartialEq>(all: &[TextSettings], f: impl Fn(&TextSettings) -> T) -> Option<T> {
    let mut values = all.iter().map(f);
    let first = values.next()?;
    values.all(|v| v == first).then_some(first)
}

/// The unit the dialog shows a length on paper in: millimetres on a page whose rulers are metric, inches on any other.
fn paper_unit(ruler: Unit) -> Unit {
    if matches!(ruler, Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre) { Unit::Millimetre } else { Unit::Inch }
}

/// A percentage as a box shows it: `120%`.
fn percent_text(n: f64) -> String {
    format!("{}%", number_text(n))
}

/// Points as a box shows them: `4 pt`.
fn points_text(points: f64) -> String {
    length_text(points / 72.0, Unit::Point)
}

/// A number typed as a percentage (`80`, `80%`, ` 80 % `). Words for anything else.
fn parse_percent(text: &str, what: &str) -> Result<f64, String> {
    let number = text.trim().trim_end_matches('%').trim();
    number.parse::<f64>().ok().filter(|n| n.is_finite()).ok_or_else(|| format!("{what} is a number of percent, like 80%."))
}

/// A length typed in points (a number with no unit is points; any unit may be typed), in points.
fn parse_points(text: &str, what: &str) -> Result<f64, String> {
    parse_length(text, Unit::Point).map(|inches| inches * 72.0).map_err(|words| format!("{what}: {words}"))
}

/// A length on paper typed in `unit` (a number with no unit is in it), in inches.
fn parse_paper(text: &str, unit: Unit, what: &str) -> Result<f64, String> {
    parse_length(text, unit).map_err(|words| format!("{what}: {words}"))
}

/// A share or a size typed as `80%` or `14 pt`: a percentage when it ends with `%`, else a length in points.
fn parse_share_or_points(text: &str, what: &str) -> Result<(bool, f64), String> {
    if text.trim().ends_with('%') { parse_percent(text, what).map(|n| (true, n)) } else { parse_points(text, what).map(|n| (false, n)) }
}

fn same(a: f64, b: Option<f64>) -> bool {
    b.is_some_and(|b| (a - b).abs() < 1.0e-9)
}

/// The Font tab's parameters of what was changed.
fn font_params(d: &Draft, s: &Start, _unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(font) = d.font.as_deref().map(str::trim).filter(|f| !f.is_empty()) {
        p.insert("font".to_owned(), json!(font));
    }
    if let Some(text) = &d.size {
        let points: f64 = text.trim().parse().map_err(|_| "A size is a number of points, from more than 0 to 1000.".to_owned())?;
        if !(points.is_finite() && points > 0.0 && points <= diacraft_engine::formatting::MAX_SIZE_POINTS) {
            return Err("A size is a number of points, from more than 0 to 1000.".to_owned());
        }
        if !same(points, s.size) {
            p.insert("size".to_owned(), json!(points));
        }
    }
    if let Some(colour) = &d.colour {
        let rgb =
            Rgb::parse(colour.trim()).ok_or_else(|| "A colour is written #RRGGBB: three pairs of hexadecimal digits (like #3C78D8).".to_owned())?;
        if Some(rgb) != s.colour {
            p.insert("color".to_owned(), json!(rgb.hex()));
        }
    }
    for (key, value) in [("bold", d.bold), ("italic", d.italic), ("underline", d.underline), ("strike", d.strike)] {
        if let Some(on) = value {
            p.insert(key.to_owned(), json!(on));
        }
    }
    for (key, value, was) in [("align", d.align, s.align), ("valign", d.valign, s.valign), ("case", d.case, s.case)] {
        if let Some(word) = value.filter(|w| Some(*w) != was) {
            p.insert(key.to_owned(), json!(word));
        }
    }
    if let Some(position) = d.position.filter(|v| Some(*v) != s.position) {
        p.insert("position".to_owned(), json!(position.word()));
    }
    if let Some(tag) = d.language.as_ref().filter(|v| Some(*v) != s.language.as_ref()) {
        p.insert("language".to_owned(), json!(tag));
    }
    Ok(())
}

/// The percentages of the Font tab and the Character tab, and the spacing.
fn character_params(d: &Draft, s: &Start, _unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Font tab's and the Character tab's percentages.
    if let Some(text) = &d.transparency {
        let n = parse_percent(text, "Transparency")?;
        if !(0.0..=100.0).contains(&n) {
            return Err("Transparency is from 0% to 100%.".to_owned());
        }
        if !same(n, s.transparency) {
            p.insert("transparency".to_owned(), json!(n));
        }
    }
    if let Some(text) = &d.scale {
        let n = parse_percent(text, "Scale")?;
        if !(1.0..=600.0).contains(&n) {
            return Err("Scale is from 1% to 600%.".to_owned());
        }
        if !same(n, s.scale) {
            p.insert("scale".to_owned(), json!(n));
        }
    }
    let kind = d.spacing.or_else(|| s.spacing.map(Spacing::of)).unwrap_or(Spacing::Normal);
    if kind != Spacing::Normal || d.spacing.is_some() {
        let by = match kind {
            Spacing::Normal => 0.0,
            _ => match &d.spacing_by {
                Some(text) => parse_points(text, "By")?.abs(),
                None => s.spacing.map(f64::abs).ok_or_else(|| "By: type a number, since the spacing of the shapes differs.".to_owned())?,
            },
        };
        let points = match kind {
            Spacing::Normal => 0.0,
            Spacing::Expanded => by,
            Spacing::Condensed => -by,
        };
        if points.abs() > 1584.0 {
            return Err("By is at most 1584 points.".to_owned());
        }
        if !same(points, s.spacing) {
            p.insert("spacing".to_owned(), json!(points));
        }
    }
    Ok(())
}

/// The Paragraph tab's indents and spacing.
fn paragraph_params(d: &Draft, s: &Start, unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Paragraph tab.
    for (key, text, was, what) in [
        ("ind_left", &d.ind_left, s.ind_left, "Before text"),
        ("ind_right", &d.ind_right, s.ind_right, "After text"),
        ("ind_first", &d.ind_first, s.ind_first, "First line"),
    ] {
        if let Some(text) = text {
            let inches = parse_paper(text, unit, what)?;
            if !same(inches, was) {
                p.insert(key.to_owned(), json!(inches));
            }
        }
    }
    for (key, text, was, what) in
        [("space_before", &d.space_before, s.space_before, "Before"), ("space_after", &d.space_after, s.space_after, "After")]
    {
        if let Some(text) = text {
            let points = parse_points(text, what)?;
            if !same(points, was) {
                p.insert(key.to_owned(), json!(points));
            }
        }
    }
    if let Some(text) = &d.line {
        let (share, n) = parse_share_or_points(text, "Line")?;
        let unchanged = match s.line {
            Some(LineSpacing::Percent(was)) => share && same(n, Some(was)),
            Some(LineSpacing::Points(was)) => !share && same(n, Some(was)),
            None => false,
        };
        if !unchanged {
            p.insert(if share { "line_spacing" } else { "line_height" }.to_owned(), json!(n));
        }
    }
    Ok(())
}

/// The Text Block tab's margins.
fn block_params(d: &Draft, s: &Start, _unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Text Block tab's margins.
    for ((key, text), was) in ["margin_left", "margin_right", "margin_top", "margin_bottom"].into_iter().zip(&d.margins).zip(s.margins) {
        if let Some(text) = text {
            let points = parse_points(text, "A margin")?;
            if !same(points, was) {
                p.insert(key.to_owned(), json!(points));
            }
        }
    }
    Ok(())
}

/// A list of stops as `format.text` takes it: a place in paper inches and an alignment word each.
fn stops_value(stops: &[TabStop]) -> Value {
    Value::Array(stops.iter().map(|stop| json!({"position": stop.position, "alignment": stop.align.word()})).collect())
}

/// The Tabs tab's stops and default distance.
fn tabs_params(d: &Draft, s: &Start, unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Tabs tab. What goes is the change of the list from the one the dialog opened with, slot by slot: each shape takes the slots that changed and keeps its own
    // stops in the others, and nothing goes when the list ends as it opened.
    if let Some(list) = &d.tabs {
        let slots = TabSlots { from: s.tabs_first.clone(), to: list.clone() };
        if s.tabs_differ && d.tabs_removed_all && slots.from.is_empty() {
            // Remove All asked of shapes whose stops differ, on a list that opened empty, changes no slot of that list, and still gives every shape the one list (ours).
            p.insert("tabs".to_owned(), stops_value(list));
        } else if !slots.is_unchanged() {
            p.insert("tabs_slots".to_owned(), json!({"from": stops_value(&slots.from), "to": stops_value(&slots.to)}));
        }
    }
    if let Some(text) = &d.default_tab {
        let inches = parse_paper(text, unit, "Default tab stops")?;
        if !same(inches, s.default_tab) {
            p.insert("default_tab".to_owned(), json!(inches));
        }
    }
    Ok(())
}

/// The Bullets tab's style, characters, size and text position.
fn bullets_params(d: &Draft, s: &Start, unit: Unit, p: &mut Map<String, Value>) -> Result<(), String> {
    // The Bullets tab.
    if let Some(bullet) = d.bullet.filter(|b| Some(*b) != s.bullet) {
        p.insert("bullet".to_owned(), json!(bullet));
    }
    if let Some(chars) = d.bullet_chars.as_ref().filter(|c| Some(*c) != s.bullet_chars.as_ref()) {
        p.insert("bullet_chars".to_owned(), json!(chars));
    }
    if let Some(text) = &d.bullet_size {
        let (share, n) = parse_share_or_points(text, "Font size")?;
        let unchanged = match s.bullet_size {
            Some(BulletSize::Percent(was)) => share && same(n, Some(was)),
            Some(BulletSize::Points(was)) => !share && same(n, Some(was)),
            None => false,
        };
        if !unchanged {
            p.insert(if share { "bullet_size" } else { "bullet_points" }.to_owned(), json!(n));
        }
    }
    if let Some(text) = &d.text_position {
        let inches = parse_paper(text, unit, "Text position")?;
        if !same(inches, s.text_position) {
            p.insert("text_position".to_owned(), json!(inches));
        }
    }
    Ok(())
}

/// The values every shape read agrees on, into the dialog's starting state.
fn fill_start(start: &mut Start, all: &[TextSettings]) {
    if all.is_empty() {
        return;
    }
    start.position = agree(all, |s| s.position);
    start.language = agree(all, |s| s.language.clone());
    start.transparency = agree(all, |s| s.transparency);
    start.scale = agree(all, |s| s.scale);
    start.spacing = agree(all, |s| s.spacing);
    start.ind_left = agree(all, |s| s.ind_left);
    start.ind_right = agree(all, |s| s.ind_right);
    start.ind_first = agree(all, |s| s.ind_first);
    start.space_before = agree(all, |s| s.space_before);
    start.space_after = agree(all, |s| s.space_after);
    start.line = agree(all, |s| s.line);
    for (n, slot) in start.margins.iter_mut().enumerate() {
        *slot = agree(all, |s| s.margins.get(n).copied().unwrap_or(0.0));
    }
    start.tabs_differ = agree(all, |s| s.tabs.clone()).is_none();
    start.tabs_first = all.first().map(|s| s.tabs.clone()).unwrap_or_default();
    start.default_tab = agree(all, |s| s.default_tab);
    start.bullet = agree(all, |s| s.bullet);
    start.bullet_chars = agree(all, |s| s.bullet_chars.clone());
    start.bullet_size = agree(all, |s| s.bullet_size);
    start.text_position = agree(all, |s| s.text_position);
}

/// The caption of a box, in a column of one width so the boxes line up.
fn caption(ui: &mut Ui, t: &Tokens, words: &str, enabled: bool) {
    ui.allocate_ui_with_layout(vec2(110.0, 22.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(vec2(110.0, 22.0));
        ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(if enabled { t.text } else { t.text_dim }));
    });
}

/// A box that holds what the person typed, or `shown` until they type: `label` is its caption and accessible name. → the text when it changed.
fn text_box(ui: &mut Ui, t: &Tokens, field: Field<'_, String, &mut Option<String>>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        caption(ui, t, field.label, field.enabled);
        boxed(ui, field, 90.0, seen);
    });
}

/// The box of [`text_box`] with no caption.
fn boxed(ui: &mut Ui, field: Field<'_, String, &mut Option<String>>, width: f32, seen: &mut Vec<(String, egui::Rect, bool)>) -> egui::Response {
    let Field { label, name, shown, draft, enabled } = field;
    let mut text = draft.clone().unwrap_or_else(|| shown.clone());
    let r = ui.add_enabled(enabled, egui::TextEdit::singleline(&mut text).desired_width(width).char_limit(BOX_CHARS).font(theme::font(size::LABEL)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, enabled, label));
    seen.push((name.to_owned(), r.rect, enabled));
    if r.changed() {
        *draft = (text != shown).then_some(text); // A box that holds what it showed again is no change.
    }
    r
}

/// A radio button with an accessible name of its own (`label`), which may say more than its caption.
fn radio(ui: &mut Ui, t: &Tokens, field: Field<'_, &str, bool>, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let Field { label, name, shown: caption, draft: on, enabled } = field;
    let r = ui.add_enabled(enabled, egui::RadioButton::new(on, RichText::new(caption).font(theme::font(size::LABEL)).color(t.text)));
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, label));
    seen.push((name.to_owned(), r.rect, enabled));
    r.clicked()
}

/// A drop-down list of choices: the box shows `shown`, a press opens the list, and a row chosen is returned.
fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    name: &str,
    shown: &str,
    choices: &[(T, &str, String)],
    now: Option<T>,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> Option<T> {
    let mut picked = None;
    let combo =
        egui::ComboBox::from_id_salt(name).width(150.0).selected_text(RichText::new(shown).font(theme::font(size::LABEL))).show_ui(ui, |ui| {
            for (value, key, caption) in choices {
                let r = ui.add(egui::Button::selectable(now == Some(*value), RichText::new(caption.as_str()).font(theme::font(size::LABEL))));
                seen.push((format!("{name}.item.{key}"), r.rect, true));
                if r.clicked() {
                    picked = Some(*value);
                }
            }
        });
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label));
    seen.push((name.to_owned(), combo.response.rect, true));
    picked
}

/// A small button that opens a list of numbers below it; the number chosen is returned.
fn number_list(ui: &mut Ui, label: &str, name: &str, list: &[u32], suffix: &str, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<u32> {
    let button = ui.add(egui::Button::new(RichText::new("\u{25be}").font(theme::font(size::LABEL))).min_size(vec2(22.0, 20.0)));
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    seen.push((name.to_owned(), button.rect, true));
    let mut picked = None;
    egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
        ui.set_min_width(70.0);
        for n in list {
            let r = ui
                .add(egui::Button::new(RichText::new(format!("{n}{suffix}")).font(theme::font(size::LABEL))).frame(false).min_size(vec2(64.0, 18.0)));
            seen.push((format!("{}.item.{n}", name.trim_end_matches(".list")), r.rect, true));
            if r.clicked() {
                picked = Some(*n);
            }
        }
    });
    picked
}

/// A style box that has three states: pressed, not pressed and half pressed (some of the shapes have it). A press makes it on, or off when it was on.
fn style_box(ui: &mut Ui, t: &Tokens, label: &str, name: &str, start: Pressed, draft: &mut Option<bool>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let state = match draft {
        Some(true) => Pressed::On,
        Some(false) => Pressed::Off,
        None => start,
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(122.0, 22.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, state == Pressed::On, label));
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 9.0, rect.center().y), vec2(14.0, 14.0));
    ui.painter().rect(b, 2.0, if state == Pressed::On { t.accent } else { t.input_fill }, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    match state {
        Pressed::On => {
            let (a, m, z) = (b.left_top() + vec2(3.0, 7.0), b.left_top() + vec2(6.0, 10.0), b.left_top() + vec2(11.0, 4.0));
            ui.painter().line_segment([a, m], Stroke::new(1.6, t.accent_text));
            ui.painter().line_segment([m, z], Stroke::new(1.6, t.accent_text));
        }
        Pressed::Part => {
            ui.painter().line_segment([b.left_center() + vec2(3.0, 0.0), b.right_center() - vec2(3.0, 0.0)], Stroke::new(2.0, t.text_dim));
        }
        Pressed::Off => {}
    }
    ui.painter().text(egui::pos2(rect.left() + 24.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), t.text);
    seen.push((name.to_owned(), rect, true));
    if resp.clicked() {
        *draft = Some(next(state));
    }
}

fn font_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, fonts: Option<&[String]>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    font_face_section(ui, t, d, fonts, seen);
    font_size_section(ui, t, d, seen);
    font_style_section(ui, t, d, seen);
    font_general_section(ui, t, d, seen);
    font_color_section(ui, t, d, seen);
    font_other_section(ui, t, d, seen);
}

/// The Language list: the language's English name in the box; the list opens with a box that narrows it by a name or a tag.
fn language_list(ui: &mut Ui, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let now = d.draft.language.clone().or_else(|| d.start.language.clone());
    let this = LanguageBox {
        name: "textdialog.language",
        languages: &d.languages,
        kept: [None, None],
        chosen: now.as_deref(),
        enabled: true,
        width: 190.0,
        caption: None,
    };
    if let Some(tag) = language_box(ui, &this, &mut d.language_filter, seen) {
        d.draft.language = Some(tag);
    }
}

fn character_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        caption(ui, t, "Scale", true);
        let shown = d.start.scale.map(percent_text).unwrap_or_default();
        boxed(ui, Field { label: "Scale", name: "textdialog.scale", shown, draft: &mut d.draft.scale, enabled: true }, 70.0, seen);
        if let Some(n) = number_list(ui, "Scales", "textdialog.scale.list", &SCALE_LIST, "%", seen) {
            d.draft.scale = Some(format!("{n}%"));
        }
    });
    ui.add_space(6.0);
    let now = d.draft.spacing.or_else(|| d.start.spacing.map(Spacing::of));
    ui.horizontal(|ui| {
        caption(ui, t, "Spacing", true);
        for (kind, word, caption) in
            [(Spacing::Normal, "normal", "Normal"), (Spacing::Expanded, "expanded", "Expanded"), (Spacing::Condensed, "condensed", "Condensed")]
        {
            let field = Field {
                label: &format!("{caption} spacing"),
                name: &format!("textdialog.spacing.{word}"),
                shown: caption,
                draft: now == Some(kind),
                enabled: true,
            };
            if radio(ui, t, field, seen) {
                d.draft.spacing = Some(kind);
            }
        }
    });
    let by_enabled = matches!(now, Some(Spacing::Expanded | Spacing::Condensed));
    let shown = d.start.spacing.map(|n| points_text(n.abs())).unwrap_or_default();
    text_box(ui, t, Field { label: "Spacing by", name: "textdialog.spacing.by", shown, draft: &mut d.draft.spacing_by, enabled: by_enabled }, seen);
    ui.add_space(6.0);
    ui.add(
        egui::Label::new(
            RichText::new(
                "Scale makes the characters narrower below 100% and wider above it. Spacing moves the letters apart or together by the amount in By.",
            )
            .font(theme::font(size::LABEL))
            .color(t.text_dim),
        )
        .wrap(),
    );
}

fn paragraph_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "Alignment");
    let now = d.draft.align.or(d.start.align);
    ui.horizontal_wrapped(|ui| {
        for (word, label) in [("left", "Left"), ("center", "Centered"), ("right", "Right"), ("justify", "Justified"), ("distributed", "Distributed")]
        {
            if radio(ui, t, Field { label, name: &format!("textdialog.align.{word}"), shown: label, draft: now == Some(word), enabled: true }, seen) {
                d.draft.align = Some(word);
            }
        }
    });
    ui.add_space(6.0);
    widgets::dim_heading(ui, t, "Indentation");
    let unit = d.unit;
    let length = |n: Option<f64>| n.map(|inches| length_text(inches, unit)).unwrap_or_default();
    let (left, right, first) = (length(d.start.ind_left), length(d.start.ind_right), length(d.start.ind_first));
    text_box(ui, t, Field { label: "Before text", name: "textdialog.ind_left", shown: left, draft: &mut d.draft.ind_left, enabled: true }, seen);
    text_box(ui, t, Field { label: "After text", name: "textdialog.ind_right", shown: right, draft: &mut d.draft.ind_right, enabled: true }, seen);
    text_box(ui, t, Field { label: "First line", name: "textdialog.ind_first", shown: first, draft: &mut d.draft.ind_first, enabled: true }, seen);
    ui.add_space(6.0);
    widgets::dim_heading(ui, t, "Spacing");
    let before = d.start.space_before.map(points_text).unwrap_or_default();
    let after = d.start.space_after.map(points_text).unwrap_or_default();
    let line = match d.start.line {
        Some(LineSpacing::Percent(n)) => percent_text(n),
        Some(LineSpacing::Points(n)) => points_text(n),
        None => String::new(),
    };
    let field = Field { label: "Space before", name: "textdialog.space_before", shown: before, draft: &mut d.draft.space_before, enabled: true };
    text_box(ui, t, field, seen);
    let field = Field { label: "Space after", name: "textdialog.space_after", shown: after, draft: &mut d.draft.space_after, enabled: true };
    text_box(ui, t, field, seen);
    text_box(ui, t, Field { label: "Line spacing", name: "textdialog.line", shown: line, draft: &mut d.draft.line, enabled: true }, seen);
    ui.add(
        egui::Label::new(
            RichText::new("Line is a percentage of the text's size, like 120%, or an exact height, like 14 pt.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}

/// The Text Block tab: the vertical alignment and the four margins. The text background is drawn quiet with its name, as no command sets it.
fn block_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "Vertical alignment");
    let now = d.draft.valign.or(d.start.valign);
    ui.horizontal(|ui| {
        for (word, label) in [("top", "Top"), ("middle", "Middle"), ("bottom", "Bottom")] {
            let field = Field { label, name: &format!("textdialog.valign.{word}"), shown: label, draft: now == Some(word), enabled: true };
            if radio(ui, t, field, seen) {
                d.draft.valign = Some(word);
            }
        }
    });
    ui.add_space(8.0);
    widgets::dim_heading(ui, t, "Margins");
    for (n, (label, name)) in
        [("Left margin", "left"), ("Right margin", "right"), ("Top margin", "top"), ("Bottom margin", "bottom")].into_iter().enumerate()
    {
        let shown = d.start.margins.get(n).copied().flatten().map(points_text).unwrap_or_default();
        if let Some(slot) = d.draft.margins.get_mut(n) {
            text_box(ui, t, Field { label, name: &format!("textdialog.margin.{name}"), shown, draft: slot, enabled: true }, seen);
        }
    }
    ui.add_space(8.0);
    widgets::dim_heading(ui, t, "Text background: no command sets it yet");
    ui.add_enabled_ui(false, |ui| {
        ui.horizontal(|ui| {
            for (caption, name) in [("None", "none"), ("Solid color", "solid")] {
                let r = ui.radio(false, caption);
                seen.push((format!("textdialog.background.{name}"), r.rect, false));
            }
        });
    });
}

fn tabs_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let unit = d.unit;
    // The list opens on the first shape's stops, which are every shape's unless they differ; OK sends its change slot by slot.
    let differ = d.start.tabs_differ;
    let stops: Vec<TabStop> = d.draft.tabs.as_ref().unwrap_or(&d.start.tabs_first).clone();
    tab_stops_list(ui, t, d, &stops, unit, seen);
    tabs_differ_note(ui, t, differ);
    ui.add_space(4.0);
    tab_stop_position(ui, t, d, seen);
    tab_stop_alignment(ui, t, d, seen);
    ui.add_space(4.0);
    if let Some(action) = tab_stop_buttons(ui, d, &stops, differ, seen) {
        tab_action(d, &stops, action, unit);
    }
    ui.add_space(8.0);
    default_tab_stops(ui, t, d, unit, seen);
}

fn align_caption(align: TabAlign) -> &'static str {
    match align {
        TabAlign::Left => "Left",
        TabAlign::Center => "Center",
        TabAlign::Right => "Right",
        TabAlign::Decimal => "Decimal",
    }
}

fn bullets_tab(ui: &mut Ui, t: &Tokens, d: &mut TextDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    widgets::dim_heading(ui, t, "Style");
    let now = d.draft.bullet.or(d.start.bullet);
    ui.horizontal_wrapped(|ui| {
        for (n, label) in BULLETS {
            let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 36.0), Sense::click());
            let on = now == Some(n);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, label));
            let painter = ui.painter();
            painter.rect(
                rect,
                3.0,
                if on { t.accent_soft } else { t.input_fill },
                Stroke::new(if on { 2.0 } else { 1.0 }, if on { t.accent } else { t.input_border }),
                StrokeKind::Inside,
            );
            paint_mark(painter, rect.shrink(8.0), n, t);
            seen.push((format!("textdialog.bullet.{n}"), rect, true));
            let resp = resp.screen_tip(label);
            if resp.clicked() {
                d.draft.bullet = Some(n);
            }
        }
    });
    ui.add_space(8.0);
    // The boxes say nothing of a paragraph with no bullet, so they are greyed while None is chosen.
    let enabled = now.is_some_and(|n| n != 0);
    let chars = d.start.bullet_chars.clone().unwrap_or_default();
    let field = Field { label: "Bullet characters", name: "textdialog.bullet.chars", shown: chars, draft: &mut d.draft.bullet_chars, enabled };
    text_box(ui, t, field, seen);
    let size = match d.start.bullet_size {
        Some(BulletSize::Percent(n)) => percent_text(n),
        Some(BulletSize::Points(n)) => points_text(n),
        None => String::new(),
    };
    text_box(ui, t, Field { label: "Bullet font size", name: "textdialog.bullet.size", shown: size, draft: &mut d.draft.bullet_size, enabled }, seen);
    let unit = d.unit;
    let position = d.start.text_position.map(|inches| length_text(inches, unit)).unwrap_or_default();
    let field = Field { label: "Text position", name: "textdialog.bullet.position", shown: position, draft: &mut d.draft.text_position, enabled };
    text_box(ui, t, field, seen);
    ui.add(
        egui::Label::new(
            RichText::new("Font size is a percentage of the paragraph's first character, like 80%, or a size, like 14 pt. Bullet characters stand in for the mark.")
                .font(theme::font(size::LABEL))
                .color(t.text_dim),
        )
        .wrap(),
    );
}

/// Draws the mark of bullet style `n` in `rect`, in the text colour: none is a dash, and 1 to 7 the marks of `Bullet`'s table (the last column).
fn paint_mark(painter: &egui::Painter, rect: egui::Rect, n: u8, t: &Tokens) {
    let c = rect.center();
    let r = rect.height().min(rect.width()) * 0.32;
    let ink = t.text;
    let thin = Stroke::new(1.4, ink);
    match n {
        1 => {
            painter.circle_filled(c, r * 0.7, ink);
        }
        2 => {
            painter.circle_stroke(c, r * 0.8, thin);
        }
        3 => {
            painter.rect_filled(egui::Rect::from_center_size(c, vec2(r * 1.4, r * 1.4)), 0.0, ink);
        }
        4 => {
            painter.rect_stroke(egui::Rect::from_center_size(c, vec2(r * 1.6, r * 1.6)), 0.0, thin, StrokeKind::Inside);
        }
        5 => {
            let diamond = vec![c + vec2(0.0, -r * 1.1), c + vec2(r * 1.1, 0.0), c + vec2(0.0, r * 1.1), c + vec2(-r * 1.1, 0.0)];
            painter.add(egui::Shape::convex_polygon(diamond, ink, Stroke::NONE));
        }
        6 => {
            painter.add(egui::Shape::convex_polygon(vec![c + vec2(-r, -r), c + vec2(r * 1.1, 0.0), c + vec2(-r, r)], ink, Stroke::NONE));
        }
        7 => {
            let s = Stroke::new(2.0, ink);
            painter.line_segment([c + vec2(-r, 0.0), c + vec2(-r * 0.25, r * 0.8)], s);
            painter.line_segment([c + vec2(-r * 0.25, r * 0.8), c + vec2(r, -r * 0.9)], s);
        }
        _ => {
            painter.text(c, egui::Align2::CENTER_CENTER, "None", theme::font(size::LABEL), t.text_dim);
        }
    }
}
