//! The graphics state the EMF+ records set, which they save and restore.

use std::rc::Rc;

use crate::clip::{self, Clip, ClipError, effective_of};
use crate::geom::P;
use crate::xf::Xf;

/// A graphics state: what Save and Restore keep.
#[derive(Clone)]
pub(super) struct State {
    pub world: Xf,
    /// The page unit (`UnitType`) and the page scale.
    pub unit: u32,
    pub scale: f64,
    /// The clip the records set, within the container the state is in.
    pub clip: Clip,
    /// What the container was opened under: the matrix from its page to device pixels, and the clip it does not pass.
    base: Xf,
    pub base_clip: Clip,
    /// `clip` and `base_clip` together: what an item is cut by.
    pub effective: Clip,
}

impl State {
    /// The state a stream starts with: nothing moved, the page in pixels, nothing clipped.
    pub fn start() -> State {
        let clip = clip::unbounded();
        State { world: Xf::IDENTITY, unit: 2, scale: 1.0, base: Xf::IDENTITY, base_clip: clip.clone(), effective: clip.clone(), clip }
    }

    /// The state a container opened under this one starts with: its own world, page and clip afresh, with this state's transform and clip
    /// as their base.
    pub fn contained(&self, dpi: P) -> State {
        State { base: self.to_device(dpi), base_clip: self.effective.clone(), effective: self.effective.clone(), ..State::start() }
    }

    /// What would cut with `clip` as the clip the records set: `clip` within the container's, and the points of the set made for it, 0 when
    /// none was. The state is left as it is, so that a caller can charge the points first.
    pub fn cut_with(&self, clip: &Clip) -> Result<(Clip, u64), ClipError> {
        let effective = effective_of(clip, &self.base_clip)?;
        let made = if Rc::ptr_eq(&effective, clip) || Rc::ptr_eq(&effective, &self.base_clip) { 0 } else { effective.points() };
        Ok((effective, made))
    }

    /// World coordinates to device pixels: the world transform, the page transform, then the container's base.
    pub fn to_device(&self, dpi: P) -> Xf {
        let k = unit_pixels(dpi, self.unit);
        self.world.then(Xf::scale(k[0] * self.scale, k[1] * self.scale)).then(self.base)
    }

    /// How long 1 of `unit` is in world units. A length in world units (0) or pixels (2) keeps its number. Any other unit is physical: such
    /// a length keeps its size whatever the page unit and the page scale are.
    pub fn world_units(&self, dpi: P, unit: u32) -> f64 {
        if matches!(unit, 0 | 2) {
            return 1.0;
        }
        let (of_unit, of_page) = (unit_pixels(dpi, unit), unit_pixels(dpi, self.unit));
        (of_unit[0] + of_unit[1]) / ((of_page[0] + of_page[1]) * self.scale)
    }
}

/// A unit as device pixels: pixels are the unit of the records, and the others use the header's logical resolution.
fn unit_pixels(dpi: P, unit: u32) -> P {
    match unit {
        3 => [dpi[0] / 72.0, dpi[1] / 72.0],
        4 => dpi,
        5 => [dpi[0] / 300.0, dpi[1] / 300.0],
        6 => [dpi[0] / 25.4, dpi[1] / 25.4],
        _ => [1.0, 1.0],
    }
}
