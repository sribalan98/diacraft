//! The end of an arrow held by an element, as JSON: the element, the mode, the fixed point and the focus.

use serde::ser::{Serialize, SerializeMap, Serializer};

use super::{Num, Point};
use crate::scene::Binding;

pub(super) struct Held<'a>(pub(super) &'a Binding, pub(super) &'a str);
impl Serialize for Held<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Held(binding, target) = self;
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("elementId", target)?;
        map.serialize_entry("mode", &binding.mode)?;
        let fixed = binding.fixed_point.and_then(|[x, y]| x.zip(y)).map(|(x, y)| [x, y]);
        map.serialize_entry("fixedPoint", &fixed.as_ref().map(Point))?;
        map.serialize_entry("focus", &binding.focus.map(Num))?;
        map.serialize_entry("gap", &binding.gap.map(Num))?;
        map.end()
    }
}
