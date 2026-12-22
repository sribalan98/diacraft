//! An element bound to another as JSON: the other's id and type.

use serde::ser::{Serialize, SerializeMap, Serializer};

pub(super) struct Bound<'a>(pub(super) &'a (String, &'static str));
impl Serialize for Bound<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(2))?;
        map.serialize_entry("id", &self.0.0)?;
        map.serialize_entry("type", self.0.1)?;
        map.end()
    }
}
