//! A pool of the page before it is placed.

use super::place;
use crate::geometry::{Extent, Scale, strip, thicknesses};
use crate::model::{Label, Lane, Place, Pool};
use crate::raw::{Bounds, RawShape};
use crate::resolve::Model;

/// A pool of the page before it is placed.
pub(super) struct Enclosure<'d, 'a> {
    pub(super) label: Label,
    pub(super) many: bool,
    pub(super) is_vertical: bool,
    /// The participant's shape. `None` for a pool made round lanes that have none.
    pub(super) shape: Option<&'d RawShape<'a>>,
    pub(super) lanes: Vec<(usize, &'d RawShape<'a>)>,
}

impl Enclosure<'_, '_> {
    pub(super) fn placed(self, model: &Model<'_>, scale: &Scale) -> Pool {
        let Enclosure { label, many, is_vertical, shape, lanes } = self;
        let mut round = Extent::default();
        let boxes: Vec<Option<Bounds>> = lanes.iter().map(|(_, lane)| lane.bounds.valid()).collect();
        boxes.iter().flatten().for_each(|bounds| round.take_box(bounds));
        let whole = shape.and_then(|shape| shape.bounds.valid()).or_else(|| round.bounds());
        let place = match (whole, shape) {
            (Some(whole), _) => Place::At(scale.frame(&whole)),
            (None, Some(shape)) => place(shape, scale),
            (None, None) => Place::Corner(scale.corner()),
        };
        // Along the pool: how much of it lies before the lanes. Across it: how thick it is and each lane is.
        let (before, thick) = match (whole, round.bounds()) {
            (Some(whole), Some(lanes)) if is_vertical => (lanes.y - whole.y, whole.width),
            (Some(whole), Some(lanes)) => (lanes.x - whole.x, whole.height),
            (Some(whole), None) => (0.0, if is_vertical { whole.width } else { whole.height }),
            (None, _) => (0.0, 0.0),
        };
        let wanted: Vec<Option<f64>> =
            boxes.iter().map(|bounds| bounds.map(|bounds| scale.length(if is_vertical { bounds.width } else { bounds.height }))).collect();
        let thicknesses = thicknesses(scale.length(thick), &wanted);
        let mut lanes: Vec<_> = lanes.iter().zip(&thicknesses).filter_map(|((at, _), thickness)| model.lane(*at, *thickness)).collect();
        if lanes.is_empty() {
            lanes.push(Lane { label: Label::default(), thickness: scale.length(thick) });
        }
        Pool { label, many, is_vertical, place, strip: strip(scale.length(before)), lanes }
    }
}
