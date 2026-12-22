//! The roundness of an element as JSON: its type and its value.

use serde::ser::{Serialize, SerializeMap, Serializer};

use super::Num;

pub(super) struct Round(pub(super) f64, pub(super) f64);
impl Serialize for Round {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(2))?;
        map.serialize_entry("type", &Num(self.0))?;
        map.serialize_entry("value", &Num(self.1))?;
        map.end()
    }
}
