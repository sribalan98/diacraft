//! What the text strip's own buttons do: the colour of each colour button, and the order of the shape whose text is open.

use diacraft_engine::formatting::Rgb;
use egui::Context;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::ribbon::mini_strip;
use crate::ribbon::palette::default_swatch;
use crate::ribbon::spec::{Ctl, Kind};

/// The colour the left part of each colour button of the text strip gives, as a row of its palette sends it (`#rrggbb`, `theme:accent2:40`, `default`, `none`): the last picked from
/// that button's palette in this window, and until then red, yellow and blue.
#[derive(Default)]
pub(super) struct Picks {
    font: Option<String>,
    fill: Option<String>,
    line: Option<String>,
    /// More Colors... was picked for this key: the colour of the Colors dialog's OK is the pick.
    dialog: Option<&'static str>,
}

impl Picks {
    /// The button of `key` has `value` picked from its palette.
    pub(super) fn pick(&mut self, key: &str, value: String) {
        let slot = match key {
            "color" => &mut self.font,
            "fill" => &mut self.fill,
            "line" => &mut self.line,
            _ => return,
        };
        *slot = Some(value);
    }

    /// The value the left part of the button of `key` sends.
    pub(super) fn value(&self, key: &str) -> Option<&str> {
        let (picked, first) = match key {
            "color" => (&self.font, "#ff0000"),
            "fill" => (&self.fill, "#ffff00"),
            "line" => (&self.line, "#0000ff"),
            _ => return None,
        };
        Some(picked.as_deref().unwrap_or(first))
    }
}

impl DiacraftApp {
    /// Whether `ctl` is a colour button of the text strip: a split button whose left part gives a colour. The ribbon's colour controls are plain menus.
    fn is_colour_split(ctl: &Ctl) -> bool {
        ctl.kind == Kind::Split && ctl.palette.is_some()
    }

    /// A row of the palette of the strip's button of `key` was picked, which sends `value`: it is what the left part gives from now.
    pub(crate) fn mini_picked(&mut self, key: &str, value: String) {
        self.ui.mini.picks.pick(key, value);
    }

    /// More Colors... was picked from the strip's button of `key`.
    pub(crate) fn mini_picks_from_dialog(&mut self, key: &'static str) {
        self.ui.mini.picks.dialog = Some(key);
    }

    /// The Colors dialog closed: with `colour` when OK applied it to what `target` names. It is the strip's pick when the strip's palette asked for the dialog.
    pub(crate) fn mini_dialog_closed(&mut self, target: &str, colour: Option<Rgb>) {
        if self.ui.mini.picks.dialog.take().is_some_and(|key| key == target)
            && let Some(colour) = colour
        {
            self.mini_picked(target, colour.hex());
        }
    }

    /// What the bar under the strip's colour button `ctl` shows: the colour its left part gives, with a theme colour as the page's theme answers it. `None` for every other control.
    pub(crate) fn mini_bar_colour(&mut self, ctl: &Ctl) -> Option<Mix<Option<Rgb>>> {
        let key = ctl.palette.filter(|_| Self::is_colour_split(ctl))?.key;
        let value = self.ui.mini.picks.value(key)?.to_owned();
        if value == "none" {
            return Some(Mix::One(None));
        }
        if let Some(rgb) = Rgb::parse(&value) {
            return Some(Mix::One(Some(rgb)));
        }
        let colour = self.palette_view().and_then(|view| {
            if value == "default" {
                return default_swatch(&view, key);
            }
            view.columns.iter().flatten().chain(&view.variants).find(|swatch| swatch.pick == value).and_then(|swatch| swatch.colour)
        });
        // A colour the theme cannot answer on this page is drawn as no single colour.
        Some(colour.map_or(Mix::Mixed, |rgb| Mix::One(Some(rgb))))
    }

    /// Runs what a button of the text strip does where it is not the ribbon's command as it stands: the left part of a colour button, and Bring Forward and Send Backward while a text
    /// is open, which keep the box open with the same words selected. → whether `ctl` was one of them.
    pub(crate) fn mini_text_run(&mut self, ctx: &Context, ctl: &Ctl) -> bool {
        if let Some(palette) = ctl.palette.filter(|_| Self::is_colour_split(ctl)) {
            if let (Some(command), Some(value)) = (ctl.command, self.ui.mini.picks.value(palette.key).map(str::to_owned)) {
                self.run_ribbon_params(ctx, command, &json!({ palette.key: value }));
            }
            return true;
        }
        if !matches!(ctl.id, mini_strip::BRING_FORWARD | mini_strip::SEND_BACKWARD) {
            return false;
        }
        let (Some(command), Some(open)) = (ctl.command, self.open_text_selection()) else { return false };
        self.commit_pending_text();
        self.run_ribbon_params(ctx, command, &serde_json::from_str(ctl.args).unwrap_or(Value::Null));
        self.reopen_text(open.page, open.id, open.range);
        true
    }
}
