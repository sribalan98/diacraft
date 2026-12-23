//! One element of a scene as JSON: the fields all elements have and those of its type.

use serde::ser::{Serialize, SerializeMap, Serializer};

use super::{Bound, Cropped, Held, Num, Point, Round, Said};
use crate::scene::Element;
use crate::write::{Crop, place};

/// What a finished element has beside the fields of its record.
pub(in crate::write) struct Written {
    pub id: String,
    pub seed: u64,
    pub nonce: u64,
    pub index: String,
    pub groups: Vec<String>,
    pub bound: Vec<(String, &'static str)>,
    pub container: Option<String>,
    pub ends: [Option<String>; 2],
    pub autosize: bool,
    pub closed: bool,
    pub crop: Option<Crop>,
}

pub(super) struct Out<'a> {
    pub(super) element: &'a Element,
    pub(super) written: &'a Written,
    pub(super) now: i64,
}

impl Out<'_> {
    /// The fields that only elements of this type have.
    fn own_fields<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
        let Out { element: e, written: w, .. } = self;
        match e.kind.as_str() {
            "text" => {
                map.serialize_entry("text", &e.text)?;
                map.serialize_entry("fontSize", &Said(&e.font_size))?;
                map.serialize_entry("fontFamily", &Said(&e.font_family))?;
                map.serialize_entry("textAlign", &Said(&e.text_align))?;
                map.serialize_entry("verticalAlign", &Said(&e.vertical_align))?;
                map.serialize_entry("containerId", &w.container)?;
                map.serialize_entry("originalText", &e.original_text)?;
                map.serialize_entry("autoResize", &w.autosize)?;
                map.serialize_entry("lineHeight", &Said(&e.line_height))?;
                if let Some(share) = e.label_position {
                    map.serialize_entry("labelPosition", &Num(place::px(share)))?;
                }
            }
            "line" | "arrow" => {
                map.serialize_entry("points", &e.points.iter().map(Point).collect::<Vec<_>>())?;
                let [start, end] = &w.ends;
                for (name, binding, target) in [("startBinding", &e.start_binding, start), ("endBinding", &e.end_binding, end)] {
                    map.serialize_entry(name, &binding.as_ref().zip(target.as_deref()).map(|(binding, target)| Held(binding, target)))?;
                }
                // Both are always written: the source editor draws an arrowhead for an end that an arrow does not name.
                map.serialize_entry("startArrowhead", &Said(&e.start_arrow))?;
                map.serialize_entry("endArrowhead", &Said(&e.end_arrow))?;
                if e.kind == "arrow" {
                    map.serialize_entry("elbowed", &false)?;
                } else {
                    map.serialize_entry("polygon", &w.closed)?;
                }
            }
            "image" => {
                map.serialize_entry("fileId", &e.file)?;
                map.serialize_entry("status", "saved")?;
                map.serialize_entry("scale", &e.scale.iter().map(|n| n.map(Num)).collect::<Vec<_>>())?;
                map.serialize_entry("crop", &w.crop.as_ref().map(Cropped))?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl Serialize for Out<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Out { element: e, written: w, now } = self;
        let mut map = s.serialize_map(None)?;
        map.serialize_entry("id", &w.id)?;
        map.serialize_entry("type", &e.kind)?;
        for (name, n) in [("x", e.x), ("y", e.y), ("width", e.width), ("height", e.height), ("angle", e.angle)] {
            map.serialize_entry(name, &Num(n))?;
        }
        for (name, setting) in [
            ("strokeColor", &e.stroke),
            ("backgroundColor", &e.background),
            ("fillStyle", &e.fill_style),
            ("strokeWidth", &e.stroke_width),
            ("strokeStyle", &e.stroke_style),
            ("roughness", &e.roughness),
            ("opacity", &e.opacity),
        ] {
            map.serialize_entry(name, &Said(setting))?;
        }
        map.serialize_entry("groupIds", &w.groups)?;
        map.serialize_entry("frameId", &e.frame)?;
        map.serialize_entry("index", &w.index)?;
        map.serialize_entry("roundness", &e.corner.kind.zip(e.corner.value).map(|(kind, value)| Round(kind, value)))?;
        map.serialize_entry("seed", &w.seed)?;
        map.serialize_entry("version", &1)?;
        map.serialize_entry("versionNonce", &w.nonce)?;
        map.serialize_entry("isDeleted", &false)?;
        map.serialize_entry("boundElements", &w.bound.iter().map(Bound).collect::<Vec<_>>())?;
        map.serialize_entry("updated", now)?;
        // The schema's "creation time unknown".
        map.serialize_entry("created", &None::<i64>)?;
        map.serialize_entry("link", &e.link)?;
        map.serialize_entry("locked", &e.locked)?;
        self.own_fields(&mut map)?;
        map.end()
    }
}
