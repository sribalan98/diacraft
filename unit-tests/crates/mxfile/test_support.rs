//! What the draw.io crate's tests read that the program does not: the conversions from pixels to the model and the effect keys.

use crate::geom::{PX_PER_IN, Pt, clamp_px};
use crate::style::Key;

impl Key {
    /// Whether the key is one of the four **effect keys**, `glass`, `sketch`, `comic` and `rough` (S-R38): flags that are read and never drawn. The model task counts each cell that turns
    /// one on in `drawio_effect_dropped`; they are **not** among the ignored keys (`drawio_style_keys_ignored`), whose names are the keys the importer does not read at all.
    pub fn is_effect(self) -> bool {
        matches!(self, Key::Glass | Key::Sketch | Key::Comic | Key::Rough)
    }
}

/// `px` in inches: a hundredth of an inch to the px, of [`clamp_px`], so finite and within 100,000 inches for any input. It divides by 100 and does not multiply by
/// 0.01, which is not a float of its own and would put a hundredth of an ulp in every length.
pub fn px_to_in(px: f64) -> f64 {
    clamp_px(px) / PX_PER_IN
}

/// A page point in px as the model has it: `(0.01 * (x - OX), PH - 0.01 * (y - OY))` inches, for the page origin `origin` (`OX`, `OY`) in px and the page's height
/// `page_height_in` in inches. The model's y grows up from the bottom of the page. For points within the cap, so that the answer is a number.
pub fn to_model(p: Pt, origin: Pt, page_height_in: f64) -> (f64, f64) {
    ((p.x - origin.x) / PX_PER_IN, page_height_in - (p.y - origin.y) / PX_PER_IN)
}
