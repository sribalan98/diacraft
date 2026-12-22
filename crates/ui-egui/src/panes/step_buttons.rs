//! The minus and plus buttons under a number box of the Format Shape pane: a transparency or a stop's position steps by one percent and
//! stops at 0 and at 100, and the line's width steps by a quarter point. A press is one command and so one undo step. The buttons show only while the shapes agree on the value.

use egui::{Ui, vec2};

use crate::app::DiacraftApp;
use crate::panes::fields::LABEL_W;
use crate::window::theme::{self, size};

/// The way a button steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Down,
    Up,
}

impl DiacraftApp {
    /// The two buttons of the field called `name`, in a row under it, named `{name}.down` and `{name}.up`: `live` says whether each one can step, `words` what a screen reader
    /// hears for each. → the button pressed.
    pub(super) fn step_buttons(&mut self, ui: &mut Ui, name: &str, live: (bool, bool), words: (&str, &str)) -> Option<Step> {
        let mut pressed = None;
        ui.horizontal(|ui| {
            ui.add_space(LABEL_W + ui.spacing().item_spacing.x);
            for (label, suffix, step, ok, said) in [("-", "down", Step::Down, live.0, words.0), ("+", "up", Step::Up, live.1, words.1)] {
                let r = ui.add_enabled(ok, egui::Button::new(egui::RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(28.0, 20.0)));
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ok, said));
                self.note(format!("{name}.{suffix}"), r.rect, ok);
                if r.clicked() && ok {
                    pressed = Some(step);
                }
            }
        });
        pressed
    }
}

/// A percentage after one step, kept from 0 to 100 and to hundredths of a percent.
pub(crate) fn stepped(percent: f64, step: Step) -> f64 {
    let moved = match step {
        Step::Down => percent - 1.0,
        Step::Up => percent + 1.0,
    };
    ((moved * 100.0).round() / 100.0).clamp(0.0, 100.0)
}

/// Whether a percentage has room to step down and up.
pub(crate) fn room(percent: f64) -> (bool, bool) {
    (percent > 0.0, percent < 100.0)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/step_buttons/tests.rs"]
mod tests;
