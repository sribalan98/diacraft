//! A scene as a whole JSON file: its envelope, its state, its elements and its pictures.

use diacraft_color::Rgba;
use serde::ser::{Serialize, SerializeMap, Serializer};

use super::{Elements, Pictures};
use crate::write::Scene;

/// The `source` every file names, from every build.
pub const SOURCE: &str = "https://diacraft.dev";

pub(super) struct FileOf<'a>(pub(super) &'a Scene, pub(super) Rgba);
impl Serialize for FileOf<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        struct State(Rgba);
        impl Serialize for State {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let Rgba { r, g, b, .. } = self.0;
                s.collect_map([("viewBackgroundColor", format!("#{r:02x}{g:02x}{b:02x}"))])
            }
        }
        let mut map = s.serialize_map(Some(6))?;
        map.serialize_entry("type", "excalidraw")?;
        map.serialize_entry("version", &2)?;
        map.serialize_entry("source", SOURCE)?;
        map.serialize_entry("elements", &Elements(self.0))?;
        map.serialize_entry("appState", &State(self.1))?;
        map.serialize_entry("files", &Pictures(self.0))?;
        map.end()
    }
}
