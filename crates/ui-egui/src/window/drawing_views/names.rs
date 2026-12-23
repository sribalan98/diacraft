//! The names of the views of a drawing: the number each takes, the name it shows, and a name cut to the room it has.

use super::MOST_VIEWS;

/// [`MOST_VIEWS`] as the number a view can take.
const MOST_VIEWS_NUMBER: u32 = MOST_VIEWS as u32;

/// The lowest number from 1 that none of `taken` has, or `None` when 1 to [`MOST_VIEWS`] are all taken.
pub(super) fn lowest_free_number(taken: &[u32]) -> Option<u32> {
    (1..=MOST_VIEWS_NUMBER).find(|number| !taken.contains(number))
}

/// The part after the name that tells the views of one drawing apart: a colon and the number, or nothing while the drawing has one view.
pub(super) fn suffix(number: u32, several: bool) -> String {
    if several { format!(":{number}") } else { String::new() }
}

/// `name` cut to `room` points before `suffix`, never through it: the name is shortened and ends in an ellipsis, and `suffix` stays whole after it. `width` measures a text in the
/// font the name is drawn in. A name that fits is returned whole. Where not even the ellipsis and the suffix fit, they are returned alone.
pub(super) fn fit(name: &str, suffix: &str, room: f32, width: impl Fn(&str) -> f32) -> String {
    let whole = format!("{name}{suffix}");
    if width(&whole) <= room {
        return whole;
    }
    let kept: Vec<char> = name.chars().collect();
    let mut best = None;
    let (mut low, mut high) = (0_usize, kept.len());
    while low < high {
        let middle = low + (high - low) / 2;
        let cut = format!("{}\u{2026}{suffix}", kept.iter().take(middle).collect::<String>().trim_end());
        if width(&cut) <= room {
            best = Some(middle);
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    match best {
        Some(middle) => format!("{}\u{2026}{suffix}", kept.iter().take(middle).collect::<String>().trim_end()),
        None => format!("\u{2026}{suffix}"),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/names/tests.rs"]
mod tests;
