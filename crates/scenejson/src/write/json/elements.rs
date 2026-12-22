//! The elements of a scene as a JSON list.

use serde::ser::{Serialize, SerializeSeq, Serializer};

use super::Out;
use crate::write::Scene;

pub(super) struct Elements<'a>(pub(super) &'a Scene);
impl Serialize for Elements<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut list = s.serialize_seq(Some(self.0.elements.len()))?;
        for (element, written) in &self.0.elements {
            list.serialize_element(&Out { element, written, now: self.0.now })?;
        }
        list.end()
    }
}
