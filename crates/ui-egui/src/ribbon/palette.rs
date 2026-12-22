//! The colour palette that opens from the Fill, Line and Font Color buttons:
//! Use Default, Theme Colors, Variant Colors, Standard Colors, Recent Colors, No Fill or No Line, and More Colors... (`dialogs/colors.rs`).
//!
//! A theme swatch sends a formula that follows the theme (`theme:accent2:40`); a Standard, Recent or Colors dialog colour is
//! fixed, which no theme changes, and Use Default sends `default`, which hands the cells to the theme. A control whose
//! command takes no theme colour (a gradient stop, a pattern's colour, a shadow) shows only Standard Colors, Recent Colors and More Colors.
//! Background Color opens the palette beside its row of the Backgrounds menu, with no No Fill, in the colours of the design page the ground is
//! drawn on (`features/page_design.rs`). The swatches are `theme.colors` of the page on view, read once for each drawing, revision and page,
//! and painted as the drawing's data; every other colour is a token. Recent Colors are the window's ([`MAX_RECENT`], newest first).

use std::sync::Arc;

use diacraft_engine::formatting::Rgb;
use diacraft_i18n::tc;
use egui::{Align2, CornerRadius, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::controls::{Cx, MINI_TAB, chosen};
use super::pickers::{colour_of, paint_bar};
use super::spec::{Caption, Ctl, Palette};
use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::help::ScreenTips as _;
use crate::window::i18n::ribbon_label;
use crate::window::theme::{self, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The most Recent Colors kept.
pub const MAX_RECENT: usize = 10;

const COLUMNS: usize = 10;
const SWATCH: f32 = 17.0;
const GAP: f32 = 3.0;
const PAD: f32 = 4.0;
/// The width of the palette, in points: ten swatches and the gaps between them.
pub const WIDTH: f32 = COLUMNS as f32 * (SWATCH + GAP) + GAP + 2.0 * PAD;
/// The height of a row of the menu that is not a swatch (Use Default, No Fill, More Colors...).
const ROW: f32 = 24.0;

/// A swatch of the page's theme palette, as the window reads it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SwatchView {
    /// What a press sends: `theme:accent2:40`.
    pub pick: String,
    pub tooltip: String,
    /// The colour the formula comes to on the page; `None` where the theme cannot answer.
    pub colour: Option<Rgb>,
}

/// What the palette of a page shows: the Theme Colors columns (the colour, then its five shades), the seven Variant Colors and the ten Standard Colors.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PaletteView {
    pub columns: Vec<Vec<SwatchView>>,
    pub variants: Vec<SwatchView>,
    pub standard: Vec<(String, Rgb)>,
}

/// What a press on the palette chose.
enum Pick {
    /// The word sent as the control's parameter: `#rrggbb`, `theme:accent2:40`, `default` or `none`.
    Word(String),
    /// A fixed colour (it enters the Recent Colors).
    Recent(Rgb),
    More,
}

/// What a press on [`chooser`] chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    /// A fixed colour: a theme or variant swatch gives the colour it comes to on the page now.
    Colour(Rgb),
    /// More Colors..., which opens the Colors dialog.
    More,
}

/// What a press on [`word_chooser`] chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WordChoice {
    /// A colour as the commands spell it: `#rrggbb`, or the pick of a theme or variant swatch (`theme:accent2:40`).
    Colour(String),
    /// Use Default.
    Default,
    /// More Colors..., which opens the Colors dialog.
    More,
}

/// A swatch of the palette: its element name, colour, tooltip, mark and whether it can be pressed.
struct SwatchCall<'a> {
    name: String,
    colour: Option<Rgb>,
    tooltip: &'a str,
    marked: bool,
    enabled: bool,
}

/// A row of the palette menu: its element name, label, mark and whether it can be pressed.
struct RowCall<'a> {
    element: String,
    label: &'a str,
    enabled: bool,
    marked: bool,
}

/// What the palette sections share: the control's key, the page's colours, and the press state.
struct SectionCall<'a> {
    key: &'a str,
    view: Option<&'a PaletteView>,
    enabled: bool,
    current: Option<Option<Rgb>>,
    picked: &'a mut Option<Pick>,
}

/// What the palette is read for: the drawing's generation and revision, and the page.
type Key = (u64, u64, u32);

impl DiacraftApp {
    /// The palette of the page on view, read from the engine once for each drawing, revision and page.
    pub(crate) fn palette_view(&mut self) -> Option<Arc<PaletteView>> {
        let page = self.page_on_view()?;
        self.palette_view_of(page)
    }

    /// The palette of the page `page`, read from the engine once for each drawing, revision and page.
    pub(crate) fn palette_view_of(&mut self, page: u32) -> Option<Arc<PaletteView>> {
        let key: Key = (self.ui.generation, self.session.revision(), page);
        if let Some((held, view)) = &self.ui.palette
            && *held == key
        {
            return Some(Arc::clone(view));
        }
        let answer = self.session.execute("theme.colors", &json!({ "page": page })).ok()?;
        let view = Arc::new(parse(&answer)?);
        self.ui.palette = Some((key, Arc::clone(&view)));
        Some(view)
    }

    /// Puts `colour` first among the Recent Colors (once, whatever was there), and drops the oldest past [`MAX_RECENT`].
    pub(crate) fn remember_colour(&mut self, colour: Rgb) {
        self.ui.recent_colours.retain(|c| *c != colour);
        self.ui.recent_colours.insert(0, colour);
        self.ui.recent_colours.truncate(MAX_RECENT);
    }

    /// The Recent Colors, newest first.
    pub fn recent_colours(&self) -> &[Rgb] {
        &self.ui.recent_colours
    }
}

fn swatch_of(v: &Value) -> Option<SwatchView> {
    Some(SwatchView {
        pick: v.get("pick")?.as_str()?.to_owned(),
        tooltip: v.get("tooltip")?.as_str()?.to_owned(),
        colour: v.get("hex").and_then(Value::as_str).and_then(Rgb::parse),
    })
}

/// The palette `theme.colors` answered, or `None` where it is not the shape the window expects.
pub fn parse(answer: &Value) -> Option<PaletteView> {
    let columns = answer
        .get("theme_colors")?
        .as_array()?
        .iter()
        .map(|c| c.get("swatches")?.as_array()?.iter().map(swatch_of).collect::<Option<Vec<_>>>())
        .collect::<Option<Vec<_>>>()?;
    let variants = answer.get("variant_colors")?.as_array()?.iter().map(swatch_of).collect::<Option<Vec<_>>>()?;
    let standard = answer
        .get("standard_colors")?
        .as_array()?
        .iter()
        .map(|c| Some((c.get("label")?.as_str()?.to_owned(), Rgb::parse(c.get("hex")?.as_str()?)?)))
        .collect::<Option<Vec<_>>>()?;
    Some(PaletteView { columns, variants, standard })
}

/// A heading over a section.
fn heading(ui: &mut Ui, cx: Cx, text: &str) {
    ui.add_space(3.0);
    ui.label(egui::RichText::new(text).font(theme::font(size::GROUP)).color(cx.t.text_dim));
}

/// One swatch in `rect`. → whether it was pressed. A swatch the theme cannot answer is drawn empty and quiet.
fn swatch(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, rect: Rect, call: SwatchCall<'_>) -> bool {
    let usable = call.enabled && call.colour.is_some();
    let resp = ui.interact(rect, ui.scope_id().with(("swatch", &call.name)), if usable { Sense::click() } else { Sense::hover() });
    widgets::name_button(&resp, usable, call.tooltip);
    let painter = ui.painter();
    match call.colour {
        Some(Rgb(r, g, b)) => {
            painter.rect_filled(rect, CornerRadius::same(2), theme::document_colour(r, g, b));
            painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
        }
        None => {
            painter.rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, cx.t.text_disabled), StrokeKind::Inside);
        }
    }
    if call.marked {
        painter.rect_stroke(rect.expand(2.0), CornerRadius::same(3), Stroke::new(2.0, cx.t.accent), StrokeKind::Inside);
    } else if resp.hovered() && usable {
        painter.rect_stroke(rect.expand(1.0), CornerRadius::same(2), Stroke::new(1.5, cx.t.text), StrokeKind::Inside);
    }
    app.note(call.name, rect, usable);
    let pressed = resp.clicked() && usable;
    resp.menu_tip(call.tooltip.to_owned());
    pressed
}

/// A row of the menu with a mark at its left (Use Default, No Fill) or none (More Colors...). → whether it was pressed.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, call: RowCall<'_>, mark: impl FnOnce(&Painter, Rect)) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(WIDTH, ROW), if call.enabled { Sense::click() } else { Sense::hover() });
    widgets::name_button(&resp, call.enabled, call.label);
    paint_button_bg(ui, rect, &resp, call.enabled, call.marked, &cx.t, 3);
    mark(ui.painter(), Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(14.0, 14.0)));
    ui.painter().text(
        pos2(rect.left() + 30.0, rect.center().y),
        Align2::LEFT_CENTER,
        call.label,
        theme::font(size::LABEL),
        label_colour(&cx.t, call.enabled),
    );
    app.keytips_row(&call.element, resp.id, call.enabled);
    app.note(call.element, rect, call.enabled);
    resp.clicked() && call.enabled
}

/// The inside of the menu of a colour control: Use Default, the theme's colours with their shades, the variant colours, the standard colours, the recent ones, No Fill (or No Line)
/// and More Colors.... A press sends the control's command with the colour and closes the menu.
pub(crate) fn colour_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl, palette: Palette) {
    let Some(command) = ctl.command else { return };
    let enabled = app.command_enabled(command).is_ok();
    let current = colour_of(app, palette.key);
    let current_rgb = match &current {
        Mix::One(rgb) => Some(*rgb),
        _ => None,
    };
    let key = palette.key;
    let picked = colour_menu_rows(app, ui, cx, palette, enabled, current_rgb);
    apply_colour_menu_pick(app, ui, cx, key, command, picked);
}

/// Draws the palette's rows and returns what was pressed.
fn colour_menu_rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, palette: Palette, enabled: bool, current_rgb: Option<Option<Rgb>>) -> Option<Pick> {
    let key = palette.key;
    // Background Color's theme colours are those of the design page its ground is drawn on: the page a theme swatch's formula follows.
    let ground = if key == crate::features::page_design::BACKGROUND_KEY { app.background_ground().ok() } else { None };
    let view = match (palette.themed, &ground) {
        (false, _) => None,
        (true, Some(ground)) => app.palette_view_of(ground.host),
        (true, None) => app.palette_view(),
    };
    let mut picked: Option<Pick> = None;
    ui.set_min_width(WIDTH);
    if palette.themed {
        // Use Default: the colour the theme gives, shown as a swatch of it; for Background Color, the design's own ink.
        let default_colour = match &ground {
            Some(ground) => {
                let (r, g, b) = ground.ink.rgb();
                Some(Rgb(r, g, b))
            }
            None => view.as_ref().and_then(|v| default_swatch(v, key)),
        };
        let use_default = row(
            app,
            ui,
            cx,
            RowCall { element: format!("palette.{key}.default"), label: ribbon_label(palette.default.text), enabled, marked: false },
            |painter, r| match default_colour {
                Some(Rgb(red, green, blue)) => {
                    painter.rect_filled(r, CornerRadius::same(2), theme::document_colour(red, green, blue));
                    painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
                }
                None => {
                    painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.0, cx.t.input_border), StrokeKind::Inside);
                }
            },
        );
        if use_default {
            picked = Some(Pick::Word("default".to_owned()));
        }
        if let Some(view) = &view {
            theme_colours(app, ui, cx, SectionCall { key, view: Some(view.as_ref()), enabled, current: current_rgb, picked: &mut picked });
            variant_colours(app, ui, cx, SectionCall { key, view: Some(view.as_ref()), enabled, current: current_rgb, picked: &mut picked });
        }
    }
    standard_colours(app, ui, cx, SectionCall { key, view: view.as_deref(), enabled, current: current_rgb, picked: &mut picked });
    recent_colours(app, ui, cx, key, enabled, current_rgb, &mut picked);
    ui.add_space(3.0);
    if let Some(Caption { text: label, .. }) = palette.none
        && row(
            app,
            ui,
            cx,
            RowCall { element: format!("palette.{key}.none"), label: ribbon_label(label), enabled, marked: current_rgb == Some(None) },
            |painter, r| paint_bar(painter, r.shrink2(vec2(0.0, 2.0)), &Mix::One(None), &cx.t, enabled),
        )
    {
        picked = Some(Pick::Word("none".to_owned()));
    }
    if row(app, ui, cx, RowCall { element: format!("palette.{key}.more"), label: ribbon_label(palette.more.text), enabled, marked: false }, |_, _| {})
    {
        picked = Some(Pick::More);
    }
    picked
}

/// Applies a palette pick: the mini toolbar's left part follows it, and the command runs with it.
fn apply_colour_menu_pick(app: &mut DiacraftApp, ui: &Ui, cx: Cx, key: &'static str, command: &str, picked: Option<Pick>) {
    // A pick from the mini toolbar's palette is what its left part gives from now (`mini_toolbar/text.rs`).
    if cx.tab == MINI_TAB {
        match &picked {
            Some(Pick::Word(word)) => app.mini_picked(key, word.clone()),
            Some(Pick::Recent(rgb)) => app.mini_picked(key, rgb.hex()),
            Some(Pick::More) => app.mini_picks_from_dialog(key),
            None => {}
        }
    }
    match picked {
        None => {}
        Some(Pick::More) => {
            if let Err(e) = app.execute("window.colorsDialog", &json!({ "target": key })) {
                app.set_notice(&e.to_string());
            }
            chosen(app, ui);
        }
        Some(Pick::Word(word)) => {
            app.run_ribbon_params(ui.ctx(), command, &json!({ key: word }));
            chosen(app, ui);
        }
        Some(Pick::Recent(rgb)) => {
            app.remember_colour(rgb);
            app.run_ribbon_params(ui.ctx(), command, &json!({ key: rgb.hex() }));
            chosen(app, ui);
        }
    }
}

/// A palette that picks a colour and sends no command, for a dialog that keeps the colour itself: Theme Colors with their shades, Variant Colors, Standard and Recent Colors and
/// More Colors.... It has no Use Default and no No Fill, because the colour is wanted. `key` names its elements (`palette.<key>.theme:accent4`) and `current` is the colour now, marked.
pub(crate) fn chooser(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, key: &str, current: Rgb) -> Option<Chosen> {
    let view = app.palette_view();
    let current = Some(Some(current));
    let mut picked: Option<Pick> = None;
    ui.set_min_width(WIDTH);
    if let Some(view) = &view {
        theme_colours(app, ui, cx, SectionCall { key, view: Some(view.as_ref()), enabled: true, current, picked: &mut picked });
        variant_colours(app, ui, cx, SectionCall { key, view: Some(view.as_ref()), enabled: true, current, picked: &mut picked });
    }
    standard_colours(app, ui, cx, SectionCall { key, view: view.as_deref(), enabled: true, current, picked: &mut picked });
    recent_colours(app, ui, cx, key, true, current, &mut picked);
    ui.add_space(3.0);
    if row(
        app,
        ui,
        cx,
        RowCall { element: format!("palette.{key}.more"), label: tc!("ribbon", "More Colors..."), enabled: true, marked: false },
        |_, _| {},
    ) {
        picked = Some(Pick::More);
    }
    match picked? {
        Pick::More => Some(Chosen::More),
        // A word is a theme or variant pick (`theme:accent2:40`) or a Standard Color's `#rrggbb`.
        Pick::Word(word) => colour_of_word(view.as_deref(), &word).map(Chosen::Colour),
        Pick::Recent(rgb) => {
            app.remember_colour(rgb);
            Some(Chosen::Colour(rgb))
        }
    }
}

/// [`chooser`] for a dialog that keeps a colour as the commands spell it (Edit Item's Fill Color and Text Color): a theme or variant swatch gives its pick, which follows the theme, and a
/// Standard or Recent colour its `#rrggbb`. With `use_default`, **Use Default** stands first. `key` names its elements and `current` is the colour now, marked.
pub(crate) fn word_chooser(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, key: &str, current: Option<Rgb>, use_default: bool) -> Option<WordChoice> {
    let view = app.palette_view();
    let marked = Some(current);
    let mut picked: Option<Pick> = None;
    ui.set_min_width(WIDTH);
    if use_default
        && row(
            app,
            ui,
            cx,
            RowCall { element: format!("palette.{key}.default"), label: tc!("ribbon", "Use Default"), enabled: true, marked: current.is_none() },
            |_, _| {},
        )
    {
        return Some(WordChoice::Default);
    }
    if let Some(view) = &view {
        theme_colours(app, ui, cx, SectionCall { key, view: Some(view.as_ref()), enabled: true, current: marked, picked: &mut picked });
        variant_colours(app, ui, cx, SectionCall { key, view: Some(view.as_ref()), enabled: true, current: marked, picked: &mut picked });
    }
    standard_colours(app, ui, cx, SectionCall { key, view: view.as_deref(), enabled: true, current: marked, picked: &mut picked });
    recent_colours(app, ui, cx, key, true, marked, &mut picked);
    ui.add_space(3.0);
    if row(
        app,
        ui,
        cx,
        RowCall { element: format!("palette.{key}.more"), label: tc!("ribbon", "More Colors..."), enabled: true, marked: false },
        |_, _| {},
    ) {
        picked = Some(Pick::More);
    }
    Some(match picked? {
        Pick::More => WordChoice::More,
        Pick::Word(word) => WordChoice::Colour(word),
        Pick::Recent(rgb) => {
            app.remember_colour(rgb);
            WordChoice::Colour(rgb.hex())
        }
    })
}

/// The colour a swatch's word stands for: itself as `#rrggbb`, or what the page's palette shows for the theme or variant pick.
pub(crate) fn colour_of_word(view: Option<&PaletteView>, word: &str) -> Option<Rgb> {
    if let Some(rgb) = Rgb::parse(word) {
        return Some(rgb);
    }
    let view = view?;
    view.columns.iter().flatten().chain(&view.variants).find(|sw| sw.pick == word)?.colour
}

/// The colour a control's Use Default row shows: the theme's first accent for a fill, its dark colour for a line and for text. It is the top swatch of the column that picks that colour,
/// found by what the swatch picks and not by where the column stands (the ten columns are Light, Dark, Light, Dark and the six accents).
pub(crate) fn default_swatch(view: &PaletteView, key: &str) -> Option<Rgb> {
    let pick = if key == "fill" { "theme:accent1" } else { "theme:dark" };
    view.columns.iter().filter_map(|column| column.first()).find(|top| top.pick == pick)?.colour
}

/// The name of the element of a swatch of the Theme Colors section: `palette.fill.theme:accent2:40`. The third and fourth columns repeat the first two, so a swatch whose pick an
/// earlier column has already is named with its column's place after an `@`, `palette.fill.theme:light:-25@3`: no two elements of a menu share a name or an egui id.
fn theme_swatch_name(key: &str, columns: &[Vec<SwatchView>], column: usize, row: usize) -> String {
    let pick = columns.get(column).and_then(|c| c.get(row)).map(|sw| sw.pick.as_str()).unwrap_or_default();
    let repeat = columns.iter().take(column).any(|earlier| earlier.get(row).is_some_and(|sw| sw.pick == pick));
    if repeat { format!("palette.{key}.{pick}@{}", column.saturating_add(1)) } else { format!("palette.{key}.{pick}") }
}

/// The Theme Colors section: the columns left to right, the colour on top and its shades under it.
fn theme_colours(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, call: SectionCall<'_>) {
    let Some(view) = call.view else { return };
    heading(ui, cx, tc!("ribbon", "Theme Colors"));
    let columns = view.columns.len().max(1);
    let rows = view.columns.iter().map(Vec::len).max().unwrap_or(0);
    let pitch = (WIDTH - 2.0 * PAD) / columns as f32;
    let cell_w = (pitch - GAP).max(6.0);
    // The colour itself, a little room, and the shades.
    let height = rows as f32 * (SWATCH + GAP) + GAP + 3.0;
    let (grid, _) = ui.allocate_exact_size(vec2(WIDTH, height), Sense::hover());
    for (c, column) in view.columns.iter().enumerate() {
        for (r, sw) in column.iter().enumerate() {
            let y = grid.top() + GAP + r as f32 * (SWATCH + GAP) + if r > 0 { 3.0 } else { 0.0 };
            let rect = Rect::from_min_size(pos2(grid.left() + PAD + c as f32 * pitch + GAP / 2.0, y), vec2(cell_w, SWATCH));
            let marked = call.current == Some(sw.colour) && sw.colour.is_some();
            if swatch(
                app,
                ui,
                cx,
                rect,
                SwatchCall {
                    name: theme_swatch_name(call.key, &view.columns, c, r),
                    colour: sw.colour,
                    tooltip: &sw.tooltip,
                    marked,
                    enabled: call.enabled,
                },
            ) {
                *call.picked = Some(Pick::Word(sw.pick.clone()));
            }
        }
    }
}

/// The Variant Colors section: the seven colours of the page's colour variant.
fn variant_colours(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, call: SectionCall<'_>) {
    let Some(view) = call.view else { return };
    heading(ui, cx, tc!("ribbon", "Variant Colors"));
    let (grid, _) = ui.allocate_exact_size(vec2(WIDTH, SWATCH + 2.0 * GAP), Sense::hover());
    let count = view.variants.len().max(1);
    let pitch = (WIDTH - 2.0 * PAD) / count as f32;
    for (n, sw) in view.variants.iter().enumerate() {
        let rect =
            Rect::from_min_size(pos2(grid.left() + PAD + n as f32 * pitch + GAP / 2.0, grid.top() + GAP), vec2((pitch - GAP).max(6.0), SWATCH));
        let marked = call.current == Some(sw.colour) && sw.colour.is_some();
        if swatch(
            app,
            ui,
            cx,
            rect,
            SwatchCall { name: format!("palette.{}.{}", call.key, sw.pick), colour: sw.colour, tooltip: &sw.tooltip, marked, enabled: call.enabled },
        ) {
            *call.picked = Some(Pick::Word(sw.pick.clone()));
        }
    }
}

/// A row of up to [`COLUMNS`] fixed colours at the palette's own pitch.
fn fixed_row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, call: SectionCall<'_>, group: &str, colours: &[(String, Rgb)]) -> Option<Rgb> {
    let (grid, _) = ui.allocate_exact_size(vec2(WIDTH, SWATCH + 2.0 * GAP), Sense::hover());
    let mut chosen_colour = None;
    for n in 0..COLUMNS {
        let rect = Rect::from_min_size(pos2(grid.left() + PAD + GAP + n as f32 * (SWATCH + GAP), grid.top() + GAP), vec2(SWATCH, SWATCH));
        match colours.get(n) {
            Some((name, rgb)) => {
                let marked = call.current == Some(Some(*rgb));
                if swatch(
                    app,
                    ui,
                    cx,
                    rect,
                    SwatchCall {
                        name: format!("palette.{}.{group}.{}", call.key, rgb.hex()),
                        colour: Some(*rgb),
                        tooltip: &format!("{name} ({})", rgb.hex()),
                        marked,
                        enabled: call.enabled,
                    },
                ) {
                    *call.picked = Some(Pick::Word(rgb.hex()));
                    chosen_colour = Some(*rgb);
                }
            }
            // An empty place of the Recent Colors: a faint outline, nothing to press.
            None => {
                ui.painter().rect_filled(rect, CornerRadius::same(2), cx.t.hover);
            }
        }
    }
    chosen_colour
}

/// The Standard Colors section. A press sends the colour and is no Recent Color (it is always on the menu).
fn standard_colours(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, call: SectionCall<'_>) {
    heading(ui, cx, tc!("ribbon", "Standard Colors"));
    // The engine's list when the page was read, else the same list as the engine gives it (a window with no drawing has none to ask).
    let colours: Vec<(String, Rgb)> = match call.view {
        Some(v) => v.standard.clone(),
        None => diacraft_engine::theme::STANDARD_COLOURS.iter().map(|(n, c)| ((*n).to_owned(), *c)).collect(),
    };
    fixed_row(app, ui, cx, call, "standard", &colours);
}

/// The Recent Colors section: the colours chosen from More Colors and the ones chosen from here, newest first.
fn recent_colours(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, key: &str, enabled: bool, current: Option<Option<Rgb>>, picked: &mut Option<Pick>) {
    heading(ui, cx, tc!("ribbon", "Recent Colors"));
    // i18n: The name of a colour that was used lately, in the tip of its square.
    let colours: Vec<(String, Rgb)> = app.ui.recent_colours.iter().map(|c| (tc!("ribbon", "Recent").to_owned(), *c)).collect();
    if let Some(rgb) = fixed_row(app, ui, cx, SectionCall { key, view: None, enabled, current, picked: &mut *picked }, "recent", &colours) {
        *picked = Some(Pick::Recent(rgb));
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/palette/tests.rs"]
mod tests;
