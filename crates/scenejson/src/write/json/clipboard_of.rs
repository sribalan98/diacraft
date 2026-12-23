//! A scene as the JSON of the clipboard: its type, its elements and its pictures.

use serde::ser::{Serialize, SerializeMap, Serializer};

use super::{Elements, Pictures};
use crate::write::Scene;

pub(super) struct ClipboardOf<'a>(pub(super) &'a Scene);
impl Serialize for ClipboardOf<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(3))?;
        map.serialize_entry("type", "excalidraw/clipboard")?;
        map.serialize_entry("elements", &Elements(self.0))?;
        map.serialize_entry("files", &Pictures(self.0))?;
        map.end()
    }
}
