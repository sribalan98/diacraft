//! How near two places are one for a press of an arrow key ("strictly ahead" leaves out a place the selection is already on).

use craft_snap as cs;

use super::Nudge;

/// The distance within which a side is on a place, in paper inches: a millionth of an inch, below anything a drawing shows. A file that rounds its numbers
/// (a side written with six decimals) puts a side this far from the line it is on, and a press that stopped there would move by the rounding only.
const NUDGE_SAME_PLACE: f64 = 1.0e-6;

/// `settings` with the same-place rule of a press. The library's own rule is a billionth of an inch, which suits a pointer.
pub(super) fn for_press(mut settings: cs::Settings, press: Option<Nudge>) -> cs::Settings {
    if press.is_some() {
        settings.coincide.abs = NUDGE_SAME_PLACE;
    }
    settings
}
