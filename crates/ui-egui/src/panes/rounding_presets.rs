//! The Rounding presets list of the Format Shape pane's Line section: six lengths that round the corners of the shapes selected, as
//! lengths **on paper** (a preset of 1/8 in is 1/8 in of paper on any page, whatever the drawing scale), in inches on a page whose ruler is in inches or feet and in millimetres on
//! a metric one. A choice sends `format.shape` with `rounding` in paper inches, the unit `shape.format` takes; the list shows the preset the shapes have and nothing otherwise.

use diacraft_units::Unit;
use serde_json::json;

use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::panes::format_fx::ChoiceList;
use crate::panes::size_position::MAX_SHAPES;
use crate::window::theme::Tokens;

/// The presets of a page in inches or feet (or any ruler that is not metric).
pub(super) const IMPERIAL: [Preset; 6] = [
    Preset { label: "None", inches: 0.0 },
    Preset { label: "1/16 in", inches: 0.0625 },
    Preset { label: "1/8 in", inches: 0.125 },
    Preset { label: "1/4 in", inches: 0.25 },
    Preset { label: "3/8 in", inches: 0.375 },
    Preset { label: "1/2 in", inches: 0.5 },
];

/// The presets of a metric page: millimetres, in inches to six places as `shape.format` holds a rounding.
pub(super) const METRIC: [Preset; 6] = [
    Preset { label: "None", inches: 0.0 },
    Preset { label: "1 mm", inches: 0.039370 },
    Preset { label: "2 mm", inches: 0.078740 },
    Preset { label: "4 mm", inches: 0.157480 },
    Preset { label: "6 mm", inches: 0.236220 },
    Preset { label: "10 mm", inches: 0.393701 },
];

/// A preset: its words and its length in inches on paper.
pub(super) struct Preset {
    pub label: &'static str,
    pub inches: f64,
}

impl DiacraftApp {
    /// The **Rounding presets** list, above the Rounding size box. It is quiet where the box is: nothing is selected, or more shapes than one command takes.
    pub(super) fn rounding_presets(&mut self, ui: &mut egui::Ui, t: &Tokens, enabled: bool) {
        let enabled = enabled && self.selection().len() <= MAX_SHAPES;
        let Some(page) = self.current_page() else { return };
        let Some(settings) = self.page_settings_now(page) else { return };
        let list = presets_for(settings.ruler_unit);
        // The look holds the rounding in the page's drawing units; a preset is a length on paper.
        let paper = match self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| micro(l.rounding * settings.drawing_scale))) {
            Mix::One(inches) => Some(inches),
            _ => None,
        };
        let shown = paper.and_then(|held| list.iter().find(|p| micro(p.inches) == held)).map(|p| p.label.to_owned());
        let items: Vec<(String, serde_json::Value)> = list.iter().map(|p| (p.label.to_owned(), json!({"rounding": p.inches}))).collect();
        self.choice_list(
            ui,
            t,
            ChoiceList {
                label: "Rounding presets",
                name: "pane.format.line.rounding.presets",
                shown,
                items: &items,
                command: "format.shape",
                enabled,
            },
        );
    }
}

/// The list a page whose ruler is in `unit` offers.
pub(super) fn presets_for(unit: Unit) -> &'static [Preset; 6] {
    if crate::dialogs::operations::is_metric(unit) { &METRIC } else { &IMPERIAL }
}

/// A length on paper in millionths of an inch, as a whole number that compares.
pub(super) fn micro(inches: f64) -> i64 {
    if inches.is_finite() { (inches * 1.0e6).round() as i64 } else { 0 }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/rounding_presets/tests.rs"]
mod tests;
