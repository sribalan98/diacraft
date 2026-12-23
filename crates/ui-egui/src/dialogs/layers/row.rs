//! A row of the Layer Properties list: a layer of the page as it was, or one made in the dialog.

use diacraft_engine::draw::layers::Layer;
use serde_json::{Map, Value, json};

/// A row of the Layer Properties list: a layer of the page as it was, or one made in the dialog.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) was: Option<Layer>,
    pub(super) name: String,
    pub(super) visible: bool,
    pub(super) print: bool,
    pub(super) active: bool,
    pub(super) lock: bool,
    pub(super) snap: bool,
    pub(super) glue: bool,
    pub(super) colour: Option<(u8, u8, u8)>,
    pub(super) transparency: f64,
}

impl Row {
    pub(super) fn of(layer: &Layer) -> Row {
        Row {
            was: Some(layer.clone()),
            name: layer.name.clone(),
            visible: layer.visible,
            print: layer.print,
            active: layer.active,
            lock: layer.lock,
            snap: layer.snap,
            glue: layer.glue,
            colour: layer.colour,
            transparency: layer.transparency,
        }
    }

    pub(super) fn made(name: &str) -> Row {
        Row {
            was: None,
            name: name.to_owned(),
            visible: true,
            print: true,
            active: false,
            lock: false,
            snap: true,
            glue: true,
            colour: None,
            transparency: 0.0,
        }
    }

    /// The shapes on the layer (0 for a layer made here).
    pub(super) fn shapes(&self) -> usize {
        self.was.as_ref().map_or(0, |l| l.shapes)
    }

    fn colour_text(colour: Option<(u8, u8, u8)>) -> String {
        colour.map_or_else(|| "none".to_owned(), |(r, g, b)| format!("#{r:02x}{g:02x}{b:02x}"))
    }

    /// The `layer.set` this row needs, or `None` when nothing of it changed.
    pub(super) fn set_params(&self, page: u32) -> Option<Value> {
        let was = self.was.as_ref()?;
        let mut out = Map::new();
        if self.name != was.name {
            out.insert("name".into(), json!(self.name));
        }
        for (key, now, before) in [
            ("visible", self.visible, was.visible),
            ("print", self.print, was.print),
            ("active", self.active, was.active),
            ("lock", self.lock, was.lock),
            ("snap", self.snap, was.snap),
            ("glue", self.glue, was.glue),
        ] {
            if now != before {
                out.insert(key.into(), json!(now));
            }
        }
        if self.colour != was.colour {
            out.insert("color".into(), json!(Row::colour_text(self.colour)));
        }
        if (self.transparency - was.transparency).abs() > 1.0e-9 {
            out.insert("transparency".into(), json!(self.transparency));
        }
        if out.is_empty() {
            return None;
        }
        out.insert("page".into(), json!(page));
        out.insert("layer".into(), json!(was.name));
        Some(Value::Object(out))
    }

    /// The `layer.add` of a layer made in the dialog.
    pub(super) fn add_params(&self, page: u32) -> Value {
        let mut out = Map::new();
        out.insert("page".into(), json!(page));
        out.insert("name".into(), json!(self.name));
        for (key, on, default) in [
            ("visible", self.visible, true),
            ("print", self.print, true),
            ("active", self.active, false),
            ("lock", self.lock, false),
            ("snap", self.snap, true),
            ("glue", self.glue, true),
        ] {
            if on != default {
                out.insert(key.into(), json!(on));
            }
        }
        if self.colour.is_some() {
            out.insert("color".into(), json!(Row::colour_text(self.colour)));
        }
        if self.transparency > 0.0 {
            out.insert("transparency".into(), json!(self.transparency));
        }
        Value::Object(out)
    }
}
