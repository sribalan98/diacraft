//! The crop of a picture element as JSON: its box and the picture's natural size, in pixels.

use serde::ser::{Serialize, SerializeMap, Serializer};

use super::Num;
use crate::write::{Crop, place};

pub(super) struct Cropped<'a>(pub(super) &'a Crop);
impl Serialize for Cropped<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Crop { x, y, width, height, natural } = *self.0;
        let mut map = s.serialize_map(None)?;
        for (name, n) in [("x", x), ("y", y), ("width", width), ("height", height), ("naturalWidth", natural.0), ("naturalHeight", natural.1)] {
            map.serialize_entry(name, &Num(place::px(n)))?;
        }
        map.end()
    }
}
