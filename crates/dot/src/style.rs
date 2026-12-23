//! The items of a `style` attribute.

use crate::notes::{Notes, class};
use crate::value::number;

/// The line weight of `bold`, in points.
const BOLD: f64 = 2.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

/// What a style says of the look of a node or an edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style {
    pub filled: bool,
    pub dash: Dash,
    /// The line weight the style itself gives, in points: 2 for `bold`, or the number of `setlinewidth`.
    pub weight: Option<f64>,
    pub rounded: bool,
    pub hidden: bool,
}

/// Reads the items of `text`. Of two that contradict each other the last holds. An item DiaCraft does not draw is counted by its name.
pub(crate) fn read(text: &str, notes: &mut Notes) -> Style {
    let mut style = Style::default();
    for item in items(text) {
        let (name, argument) = match item.split_once('(') {
            Some((name, rest)) => (name.trim_end(), Some(rest)),
            None => (item, None),
        };
        match name {
            "filled" => style.filled = true,
            "solid" => style.dash = Dash::Solid,
            "dashed" => style.dash = Dash::Dashed,
            "dotted" => style.dash = Dash::Dotted,
            "bold" => style.weight = Some(BOLD),
            "rounded" => style.rounded = true,
            "invis" | "invisible" => style.hidden = true,
            "setlinewidth" => match argument.and_then(number).filter(|weight| *weight >= 0.0) {
                Some(weight) => style.weight = Some(weight),
                None => notes.invalid("style", item),
            },
            // These three are fills of more than one colour: the first is used.
            "striped" | "wedged" | "radial" => {
                style.filled = true;
                notes.add(class::STYLE_UNSUPPORTED, name);
            }
            _ => notes.add(class::STYLE_UNSUPPORTED, name),
        }
    }
    style
}

/// The items of a list with commas between them; a comma inside brackets is part of its item.
fn items(text: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0_usize;
    let cut = move |c: char| {
        match c {
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        c == ',' && depth == 0
    };
    text.split(cut).map(str::trim).filter(|item| !item.is_empty())
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/dot/src/style/tests.rs"]
mod tests;
