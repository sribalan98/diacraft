//! Transparency, gradients, patterns, shadows and Quick Styles in the window: what the controls read of the selection, and the window's commands
//! `format.gradient`, `format.shadow`, `format.quickStyle`, `format.allowThemes` and `format.removeTheme`.
//!
//! `docs/commands/format.md`, "The Format Shape pane", gives the controls. What the controls show is what `shape.formatting`
//! says of each shape selected (`FxLook`, in the window's `FormatView`). The window commands are the engine's `shape.gradient`,
//! `shape.shadow` and `shape.quick_style` with the shapes selected on the page on view, as `format.shape` is `shape.format` (a label being
//! typed is sent first, and the box opens again after). A slider that is dragged shows its value on the page as it goes and is one undo
//! step (`DiacraftApp::live_send`): the live preview of the Format Shape pane, taken back by one Undo.

use diacraft_engine::formatting::{GradientLook, GradientTarget, QuickLook, Rgb, ShadowLook, StopLook};
use diacraft_engine::{EngineError, Result};
use diacraft_sort::SharedSort as _;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::{flag, number, optional_text, optional_whole};
use crate::features::format::Mix;

/// The most stops a gradient has (the engine's own cap).
const MAX_STOPS: usize = diacraft_engine::formatting::MAX_GRADIENT_STOPS;

/// What kind of fill or line a shape has, as the radio buttons of the Format Shape pane list them: the line has no pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaintKind {
    None,
    Solid,
    Gradient,
    Pattern,
}

/// What the Format Shape pane remembers for its transparency, gradient and pattern controls.
#[derive(Debug)]
pub(crate) struct FxState {
    /// The stop of the gradient the pane edits (an index of the stops in position order).
    pub stop: usize,
    /// The slider that is being dragged, and the drawing's revision after the step its last frame made (`live_send`).
    pub live: Option<(String, u64)>,
    /// The pattern a Pattern fill starts as, and the colour between its marks: the last the pane gave, or the ones this starts with.
    pub pattern: u8,
    pub background: String,
}

/// What the Quick Styles gallery shows, read for the first shape selected and kept for the revision, the page and the shape it was read for.
#[derive(Debug, Default)]
pub(crate) struct QuickState {
    key: Option<(u64, u64, u32, u32)>,
    pub look: Option<QuickLook>,
    /// Why there are no tiles: the engine's words (the page has no theme to take a style from, nothing is selected).
    pub why: Option<String>,
}

/// What an edit of a gradient's stops asks for.
#[derive(Debug)]
struct StopEdit {
    remove: bool,
    add: bool,
    colour: Option<Rgb>,
    position: Option<f64>,
    transparency: Option<f64>,
}

impl StopEdit {
    /// The stop edit parameters `params` name.
    fn read(params: &Map<String, Value>) -> std::result::Result<StopEdit, String> {
        const CMD: &str = "format.gradient";
        let words = |error: EngineError| match error {
            EngineError::BadParams { msg, .. } => msg,
            other => other.to_string(),
        };
        let number_in = |key: &str, from: f64, to: f64| -> std::result::Result<Option<f64>, String> {
            let wrong = || format!("`{key}` must be a number from {from} to {to}");
            let Some(value) = number(CMD, params, key).map_err(|_| wrong())? else { return Ok(None) };
            if (from..=to).contains(&value) { Ok(Some(value)) } else { Err(wrong()) }
        };
        Ok(StopEdit {
            remove: flag(CMD, params, "remove_stop").map_err(words)?.unwrap_or(false),
            add: flag(CMD, params, "add_stop").map_err(words)?.unwrap_or(false),
            colour: optional_text(CMD, params, "stop_color")
                .map_err(words)?
                .map(|hex| Rgb::parse(hex).ok_or_else(|| "`stop_color` must be a colour like #3C78D8".to_owned()))
                .transpose()?,
            position: number_in("stop_position", 0.0, 1.0)?,
            transparency: number_in("stop_transparency", 0.0, 100.0)?,
        })
    }
}

impl DiacraftApp {
    /// The kind of fill the shapes selected have.
    pub(crate) fn fill_kind_mix(&self) -> Mix<PaintKind> {
        self.format_view().map_or(Mix::Nothing, |v| {
            v.mix(|l| match (l.fill, l.fx.fill_pattern) {
                (None, _) => PaintKind::None,
                (Some(_), 25..=40) => PaintKind::Gradient,
                _ if l.fx.gradient.is_some() => PaintKind::Gradient,
                // A master as the pattern (254) is a pattern fill, whose tile the pane's list marks.
                (Some(_), 2..=24 | 254) => PaintKind::Pattern,
                _ => PaintKind::Solid,
            })
        })
    }

    /// The kind of line the shapes selected have.
    pub(crate) fn line_kind_mix(&self) -> Mix<PaintKind> {
        self.format_view().map_or(Mix::Nothing, |v| {
            v.mix(|l| match (l.line, &l.fx.line_gradient) {
                (None, _) => PaintKind::None,
                (Some(_), Some(_)) => PaintKind::Gradient,
                _ => PaintKind::Solid,
            })
        })
    }

    /// A percentage of the selection in hundredths of a percent, for [`Mix`]: the fill's or the line's transparency.
    pub(crate) fn fill_transparency_mix(&self) -> Mix<i64> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| hundredths(l.fx.fill_transparency)))
    }

    pub(crate) fn line_transparency_mix(&self) -> Mix<i64> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| hundredths(l.fx.line_transparency)))
    }

    /// The pattern number of the fill (`FillPattern`) and the colour between its marks.
    pub(crate) fn pattern_fill_mix(&self) -> Mix<u32> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| l.fx.fill_pattern))
    }

    /// The name of the master that is the pattern of the fill or the line of the selection (`shape.formatting`'s `fill_pattern_master`, `line_pattern_master`): `None` for a shape whose
    /// pattern is no master.
    pub(crate) fn pattern_master_mix(&self, target: GradientTarget) -> Mix<Option<String>> {
        self.format_view().map_or(Mix::Nothing, |v| {
            v.mix(|l| match target {
                GradientTarget::Fill => l.fx.fill_pattern_master.clone(),
                GradientTarget::Line => l.fx.line_pattern_master.clone(),
            })
        })
    }

    pub(crate) fn background_mix(&self) -> Mix<Option<diacraft_engine::formatting::Rgb>> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| l.fx.fill_background))
    }

    /// The cap and the compound line of the lines of the selection (the cells' numbers).
    pub(crate) fn cap_mix(&self) -> Mix<u8> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| l.fx.line_cap))
    }

    pub(crate) fn compound_mix(&self) -> Mix<u8> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| l.fx.compound))
    }

    /// The gradient of the fill or the line of the selection: one when the shapes agree (or have none), mixed when they differ.
    pub(crate) fn gradient_mix(&self, target: GradientTarget) -> Mix<Option<GradientLook>> {
        self.format_view().map_or(Mix::Nothing, |v| {
            v.mix(|l| match target {
                GradientTarget::Fill => l.fx.gradient.clone(),
                GradientTarget::Line => l.fx.line_gradient.clone(),
            })
        })
    }

    /// The shadow of the selection: one when the shapes agree (or have none), mixed when they differ.
    pub(crate) fn shadow_mix(&self) -> Mix<Option<ShadowLook>> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| l.fx.shadow.clone()))
    }

    /// The stop of the gradient the pane edits, clamped to the stops there are.
    pub(crate) fn selected_stop(&self, stops: usize) -> usize {
        self.ui.panes.format.fx.stop.min(stops.saturating_sub(1))
    }

    // ---------------------------------------------------------------------------------------------------- the commands

    /// `format.gradient`: `shape.gradient` of the selection, and the edits of one stop, which only the window knows how to make because it knows
    /// the stops the shape has now: `stop_color`, `stop_position` (0 to 1) and `stop_transparency` (percent) of the stop `stop` (the one the pane
    /// has selected when it is left out), `add_stop` (a stop in the widest gap between two, in the colour between theirs) and `remove_stop`. The
    /// window sends the whole list of stops to the engine, which is the one place a gradient is written.
    pub(crate) fn format_gradient(&mut self, p: &Map<String, Value>) -> Result<()> {
        const CMD: &str = "format.gradient";
        let bad = |msg: &str| EngineError::BadParams { cmd: CMD.to_owned(), msg: msg.to_owned() };
        let mut params = p.clone();
        let edits = ["stop_color", "stop_position", "stop_transparency", "add_stop", "remove_stop"];
        if edits.iter().any(|k| params.get(*k).is_some_and(|v| !v.is_null())) {
            let target = match optional_text(CMD, &params, "target")? {
                None => GradientTarget::Fill,
                Some(word) => GradientTarget::from_word(word).ok_or_else(|| bad("`target` must be fill or line"))?,
            };
            let stop = optional_whole(CMD, &params, "stop")?;
            let edit = StopEdit::read(&params).map_err(|msg| bad(&msg))?;
            self.refresh_format_view();
            let held = self.format_view().and_then(|v| v.looks.first()).and_then(|l| match target {
                GradientTarget::Fill => l.fx.gradient.clone(),
                GradientTarget::Line => l.fx.line_gradient.clone(),
            });
            let Some(held) = held else { return Err(bad("the shape has no gradient: turn Gradient fill on first")) };
            let at = match stop {
                None => self.selected_stop(held.stops.len()),
                Some(n) => usize::try_from(n).map_err(|_| bad("`stop` must be a whole number"))?,
            };
            let (stops, selected) = edit_stops(&held.stops, at, &edit).map_err(|msg| bad(&msg))?;
            params.insert("stops".to_owned(), stops_json(&stops));
            for key in edits.iter().chain(["stop"].iter()) {
                params.remove(*key);
            }
            self.ui.panes.format.fx.stop = selected;
        }
        self.selection_command(CMD, "shape.gradient", params)
    }

    /// `format.shadow`: `shape.shadow` of the selection; `shadow_color` is the engine's `color` (the palette of the pane names the colour it sends by what it is for).
    pub(crate) fn format_shadow(&mut self, p: &Map<String, Value>) -> Result<()> {
        let mut params = p.clone();
        if let Some(colour) = params.remove("shadow_color") {
            params.insert("color".to_owned(), colour);
        }
        self.selection_command("format.shadow", "shape.shadow", params)
    }

    /// `format.reflection`, `format.glow`, `format.softEdges`, `format.bevel` and `format.rotation3d`: the engine's command of that effect for the selection. The engine
    /// checks the keys, holds the numbers to their ranges and passes over shapes locked against formatting (`shape-effects.md`).
    /// `format.glow` also takes `glow_colour` for the engine's `colour` (the palette of the pane names the colour it sends by what it is for).
    pub(crate) fn format_effect(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        let engine = match id {
            "format.reflection" => "shape.reflection",
            "format.glow" => "shape.glow",
            "format.softEdges" => "shape.soft_edges",
            "format.bevel" => "shape.bevel",
            "format.rotation3d" => "shape.rotation_3d",
            _ => return Err(EngineError::BadParams { cmd: id.to_owned(), msg: "no effect command".to_owned() }),
        };
        let mut params = p.clone();
        if id == "format.glow"
            && let Some(colour) = params.remove("glow_colour")
        {
            params.insert("colour".to_owned(), colour);
        }
        self.selection_command(id, engine, params)
    }

    /// `format.quickStyle`: `shape.quick_style` of the selection.
    pub(crate) fn format_quick_style(&mut self, p: &Map<String, Value>) -> Result<()> {
        self.selection_command("format.quickStyle", "shape.quick_style", p.clone())
    }

    /// `format.allowThemes`: `shape.allow_themes` of the selection. Without `allow` it is the check item's press, which sends the state the box is not in.
    pub(crate) fn format_allow_themes(&mut self, p: &Map<String, Value>) -> Result<()> {
        let mut params = p.clone();
        if !params.contains_key("allow") {
            params.insert("allow".to_owned(), json!(!self.themes_allowed()));
        }
        self.selection_command("format.allowThemes", "shape.allow_themes", params)
    }

    /// `format.removeTheme`: `shape.remove_theme` of the selection.
    pub(crate) fn format_remove_theme(&mut self) -> Result<()> {
        self.selection_command("format.removeTheme", "shape.remove_theme", Map::new())
    }

    /// Whether Remove Theme can be used, and in words why not: a shape is selected and one of the shapes selected, or a shape inside one, has a theme it can lose. At most
    /// the first 5,000 shapes of a selection are read, as for Allow Themes.
    pub(crate) fn remove_theme_verdict(&self) -> std::result::Result<(), String> {
        let Some(doc) = self.session.document() else { return Err("no document open".to_owned()) };
        if self.ui.edit.selection().is_empty() {
            return Err("nothing is selected".to_owned());
        }
        let can =
            |page| self.kept_verdict(|a| &mut a.can_remove_theme, || diacraft_engine::theme::can_remove_theme(doc, page, &self.selection_read()));
        match self.ui.edit.selection_page() {
            Some(page) if can(page) => Ok(()),
            _ => Err("the shapes selected have no theme to remove".to_owned()),
        }
    }

    /// Whether the Allow Themes box reads ticked: no shape selected on the page the selection is on holds one of the six theme locks. With nothing selected it reads ticked, as it
    /// does for a shape that follows the theme. At most the first 5,000 shapes of a selection are read, as the Protection dialog's are.
    pub(crate) fn themes_allowed(&self) -> bool {
        let (Some(doc), Some(page)) = (self.session.document(), self.ui.edit.selection_page()) else { return true };
        self.ui.edit.selection().is_empty()
            || self.kept_verdict(|a| &mut a.themes_allowed, || diacraft_engine::theme::themes_allowed(doc, page, &self.selection_read()))
    }

    /// The shapes of the selection a verdict about themes reads.
    fn selection_read(&self) -> Vec<u32> {
        const MOST_READ: usize = diacraft_engine::draw::MAX_SHAPES_NAMED;
        self.ui.edit.selection().iter().copied().take(MOST_READ).collect()
    }

    /// `params` with the shapes selected on the page on view and the page, as a command on the selection is sent (the preview of a row sends the same).
    pub(crate) fn selection_params(&mut self, window_id: &str, mut params: Map<String, Value>) -> Result<Value> {
        let (page, ids) = self.selection_target(window_id)?;
        params.insert("ids".to_owned(), json!(ids));
        params.insert("page".to_owned(), json!(page));
        Ok(Value::Object(params))
    }

    /// The engine command `engine` with `params` and the shapes selected on the page on view, as `format.shape` sends `shape.format`: what was typed in a label is sent first
    /// and its box opens again after.
    fn selection_command(&mut self, window_id: &str, engine: &str, params: Map<String, Value>) -> Result<()> {
        let params = self.selection_params(window_id, params)?;
        let open = self.open_text_selection();
        self.commit_pending_text();
        let done = self.execute(engine, &params).map(|_| ());
        if let Some(open) = open {
            self.reopen_text(open.page, open.id, open.range);
        }
        done
    }

    /// Sends `command` with `params` for a slider that is being dragged: the first frame of the drag makes a step, and each frame after takes that step back and makes it again
    /// with the new value, while the drawing is as the last frame left it (one undo step for the whole drag, and the page showing the value as it goes).
    pub(crate) fn live_send(&mut self, key: &str, command: &str, params: &Value) {
        let revision = self.session.revision();
        let again = self.ui.panes.format.fx.live.as_ref().is_some_and(|(held, rev)| held == key && *rev == revision);
        if again && let Err(e) = self.execute("edit.undo", &json!({})) {
            self.set_notice(&e.to_string());
            self.ui.panes.format.fx.live = None;
            return;
        }
        let before = self.session.revision();
        match self.execute(command, params) {
            // A call that changed nothing made no step (the drag is back where it began): the next frame has none of this drag's to take back, and the step just taken back is not to
            // be redone.
            Ok(_) => {
                let after = self.session.revision();
                if again && after == before {
                    self.session.drop_redo_steps();
                }
                self.ui.panes.format.fx.live = (after != before).then(|| (key.to_owned(), after));
            }
            Err(e) => {
                self.set_notice(&e.to_string());
                self.ui.panes.format.fx.live = None;
            }
        }
    }

    /// The drag of a slider ended: its next change is a step of its own.
    pub(crate) fn live_end(&mut self) {
        self.ui.panes.format.fx.live = None;
    }

    // ---------------------------------------------------------------------------------------------------- the gallery

    /// Reads the Quick Styles gallery for the first shape selected, if the drawing, the page or the shape has changed since it was read. Called when the gallery's menu draws.
    pub(crate) fn refresh_quick_view(&mut self) {
        let Some((page, ids)) = self.selection_here() else {
            self.ui.quick = QuickState::default();
            return;
        };
        let first = ids.first().copied().unwrap_or(0);
        let key = (self.ui.generation, self.session.revision(), page, first);
        if self.ui.quick.key == Some(key) {
            return;
        }
        let read = self.session.document().map(|doc| diacraft_engine::formatting::quick_tiles(doc, page, &[first]));
        self.ui.quick = match read {
            Some(Ok(look)) => QuickState { key: Some(key), look: Some(look), why: None },
            Some(Err(problem)) => QuickState { key: Some(key), look: None, why: Some(problem.message) },
            None => QuickState::default(),
        };
    }

    /// Why Quick Styles cannot be used now, for a quiet control's tooltip: nothing is selected, or the page has no theme.
    pub(crate) fn quick_refusal(&self) -> Option<String> {
        let Some(doc) = self.session.document() else { return Some("no document open".to_owned()) };
        let page = self.page_on_view()?;
        let themed = diacraft_engine::theme::selection_of(doc, page).is_some_and(|s| s.is_themed());
        (!themed).then(|| "the page has no theme: apply one first (Design, Themes)".to_owned())
    }
}

/// The opacity (0 to 255) of a colour that is `transparency` percent clear.
pub(crate) fn alpha_of(transparency: f64) -> u8 {
    if transparency.is_finite() { ((100.0 - transparency).clamp(0.0, 100.0) * 255.0 / 100.0).round() as u8 } else { 255 }
}

/// The colour and opacity (0 to 255) of a gradient at `at` (0 to 1): linear between the stops, the nearest one beyond the ends.
pub(crate) fn gradient_colour_at(g: &GradientLook, at: f64) -> (u8, u8, u8, u8) {
    let opaque = |s: &StopLook| (s.colour.0, s.colour.1, s.colour.2, alpha_of(s.transparency));
    let Some(first) = g.stops.first() else { return (0, 0, 0, 0) };
    if at <= first.position {
        return opaque(first);
    }
    for pair in g.stops.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if at <= b.position {
            let span = (b.position - a.position).max(1.0e-9);
            let k = ((at - a.position) / span).clamp(0.0, 1.0);
            let (ca, cb) = (opaque(a), opaque(b));
            let mix = |x: u8, y: u8| (f64::from(x) + (f64::from(y) - f64::from(x)) * k).round() as u8;
            return (mix(ca.0, cb.0), mix(ca.1, cb.1), mix(ca.2, cb.2), mix(ca.3, cb.3));
        }
    }
    g.stops.last().map_or((0, 0, 0, 0), opaque)
}

/// A percentage in hundredths of a percent, as a whole number a [`Mix`] can compare.
pub(crate) fn hundredths(percent: f64) -> i64 {
    if percent.is_finite() { (percent * 100.0).round() as i64 } else { 0 }
}

/// The stops as the engine's `stops` parameter takes them.
fn stops_json(stops: &[StopLook]) -> Value {
    Value::Array(stops.iter().map(|s| json!({"position": s.position, "color": s.colour.hex(), "transparency": s.transparency})).collect())
}

/// The stops after `edit` on the stop `at`, and the place the edited stop has in them (they are in position order). A refusal is in words.
fn edit_stops(held: &[StopLook], at: usize, edit: &StopEdit) -> std::result::Result<(Vec<StopLook>, usize), String> {
    let StopEdit { remove, add, colour, position, transparency } = edit;
    let mut list: Vec<(StopLook, bool)> = held.iter().map(|s| (*s, false)).collect();
    let at = at.min(list.len().saturating_sub(1));
    if *remove {
        if list.len() <= 2 {
            return Err("a gradient has at least 2 stops".to_owned());
        }
        list.remove(at);
        let next = at.min(list.len() - 1);
        if let Some(entry) = list.get_mut(next) {
            entry.1 = true;
        }
    } else if *add {
        if list.len() >= MAX_STOPS {
            return Err(format!("a gradient has at most {MAX_STOPS} stops"));
        }
        // In the widest gap between two stops (or between an end and the stop nearest it), in the colour between the two stops that bound it.
        let mut best = (0.0_f64, 0.0_f64, 0.0_f64, held.first().copied(), held.first().copied());
        let ends: Vec<(f64, Option<StopLook>)> =
            std::iter::once((0.0, None)).chain(held.iter().map(|s| (s.position, Some(*s)))).chain(std::iter::once((1.0, None))).collect();
        for pair in ends.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.0 - a.0 > best.0 {
                best = (b.0 - a.0, a.0, b.0, a.1.or(b.1), b.1.or(a.1));
            }
        }
        let (_, from, to, left, right) = best;
        let (left, right) = (left.unwrap_or(held[0]), right.unwrap_or(held[0]));
        let mix = |a: u8, b: u8| ((u16::from(a) + u16::from(b)) / 2) as u8;
        let colour = diacraft_engine::formatting::Rgb(
            mix(left.colour.0, right.colour.0),
            mix(left.colour.1, right.colour.1),
            mix(left.colour.2, right.colour.2),
        );
        let transparency = (left.transparency + right.transparency) / 2.0;
        list.push((StopLook { position: ((from + to) / 2.0 * 1000.0).round() / 1000.0, colour, transparency }, true));
    } else if let Some(entry) = list.get_mut(at) {
        if let Some(colour) = colour {
            entry.0.colour = *colour;
        }
        if let Some(position) = position {
            entry.0.position = *position;
        }
        if let Some(transparency) = transparency {
            entry.0.transparency = *transparency;
        }
        entry.1 = true;
    }
    list.shared_sort_by(|a, b| a.0.position.total_cmp(&b.0.position));
    let selected = list.iter().position(|(_, mark)| *mark).unwrap_or(0);
    Ok((list.into_iter().map(|(s, _)| s).collect(), selected))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/format_fx/tests.rs"]
mod tests;
