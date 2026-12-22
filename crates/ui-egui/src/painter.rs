//! Home > Clipboard > Format Painter: copies the look of the first shape
//! selected and puts it on the next shape the pointer presses.
//!
//! The painter is a mode of the drawing area, as a tool is; its window command is `format.painter`, which the button, the key
//! (Ctrl+Shift+P) and the control channel all reach. What it picks up, the theme links and the sketch it passes on, a double click that
//! keeps it on, several shapes selected and the members of a group are of `docs/commands/format.md`, with
//! of for the sketch's switch. Nothing of the shape's data or its place is copied, and a paint is
//! one undo step: its commands run together as one `command.batch`.

use diacraft_engine::Result;
use diacraft_engine::json_object;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::edit::{Cx, HIT_REACH};

/// What `shape.formatting` answers for a shape and `shape.format` takes: the fill and line, the weight and the pattern of the line, its two ends and their sizes, the corners, the
/// transparency of the fill and the line, and the cap and the compound type of the line (the fill's pattern is picked apart below: `shape.format` takes the hatches only).
const SHAPE_KEYS: [&str; 13] = [
    "fill",
    "line",
    "weight",
    "pattern",
    "begin_arrow",
    "end_arrow",
    "begin_arrow_size",
    "end_arrow_size",
    "rounding",
    "fill_transparency",
    "line_transparency",
    "line_cap",
    "compound",
];

/// What `shape.formatting` answers for a shape and `text.format` takes: the face, the size, the four styles, the colour, the alignment of the lines and of the block.
const TEXT_KEYS: [&str; 9] = ["font", "size", "bold", "italic", "underline", "strike", "color", "align", "valign"];

/// The most groups a press climbs through to the one that holds the shape pressed: a drawing's own nesting is far less, and a loop of parents (a bad file) ends.
const MAX_DEPTH: usize = 64;

/// The sketch's four amounts: the key `shape.formatting` and `shape.sketch` know each by, and its cell.
const SKETCH_AMOUNTS: [(&str, &str); 4] =
    [("amount", "SketchAmount"), ("line", "SketchLineChange"), ("fill", "SketchFillChange"), ("weight", "SketchLineWeight")];

/// The window command whose parameter failures these are.
const PAINTER_ID: &str = "format.painter";

/// What the painter holds: the look it picked up, and whether it stays on after a paint.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Painter {
    /// The parameters of `shape.format` and of `text.format` that make a shape look as the source did (neither holds `ids` or `page`).
    shape: Map<String, Value>,
    text: Map<String, Value>,
    /// The commands after those two that make a shape's gradients, shadow, reflection, glow, soft edges, bevel, 3-D rotation and sketch as the source's are, with their
    /// parameters (`ids` and `page` not among them).
    extra: Vec<(&'static str, Map<String, Value>)>,
    /// The shape the look was taken from, and its page.
    from: (u32, u32),
    /// A double click: the painter stays on after a paint, until Escape or another tool.
    keep: bool,
}

impl Painter {
    /// Whether the painter stays on after a paint.
    pub(crate) fn keeps(&self) -> bool {
        self.keep
    }

    /// The shape the look was taken from.
    pub(crate) fn source(&self) -> u32 {
        self.from.0
    }
}

impl DiacraftApp {
    /// Whether the Format Painter is on.
    pub(crate) fn format_painter_on(&self) -> bool {
        self.ui.edit.painter.is_some()
    }

    /// Whether the painter stays on after a paint (a double click), `None` while it is off: for `window_state`.
    pub(crate) fn format_painter_state(&self) -> Option<Value> {
        self.ui.edit.painter.as_ref().map(|p| json!({"keep": p.keeps(), "from": p.source()}))
    }

    /// Whether the command `format.painter` can run now: it needs a shape to copy, and it can always be put down.
    pub(crate) fn format_painter_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.painter.is_none() && self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else {
            Ok(())
        }
    }

    /// `format.painter`: picks the look of the first shape selected up (`on` true, or none while it is off), or puts the painter down (`on` false, or none while it
    /// is on); `keep` keeps it on after a paint; `to` paints those shapes with what it holds, as a press on each would.
    pub(crate) fn format_painter_command(&mut self, on: Option<bool>, keep: bool, to: Option<Vec<u32>>) -> Result<()> {
        if let Some(ids) = to {
            return self.paint_ids(&ids, keep);
        }
        let want = on.unwrap_or(!self.format_painter_on());
        if !want {
            self.ui.edit.painter = None;
            return Ok(());
        }
        self.pick_up(keep)
    }

    /// Picks the look of the first shape selected up. With more shapes selected the others are painted at once.
    fn pick_up(&mut self, keep: bool) -> Result<()> {
        let (page, ids) = self.selection_target("format.painter")?;
        let Some(&source) = ids.first() else { return Err(bad(PAINTER_ID, "nothing is selected")) };
        // The painter is a mode: a tool that was on is put down.
        self.set_tool(crate::edit::Tool::Pointer);
        self.ensure_scene(page);
        if self.ui.edit.scene().and_then(|s| s.get(source)).is_some_and(|item| item.parent.is_some()) {
            return Err(bad(
                PAINTER_ID,
                "the Format Painter cannot copy from a shape that is in a group: select the group, or a shape that is not in one",
            ));
        }
        let answer = self.execute("shape.formatting", &json!({"ids": [source], "page": page}))?;
        let look = answer
            .get("shapes")
            .and_then(Value::as_array)
            .and_then(|shapes| shapes.first())
            .ok_or_else(|| bad(PAINTER_ID, "the shape has no formatting to copy"))?;
        let (shape, text) = held_from(look);
        let painter = Painter { shape, text, extra: extras_from(look), from: (source, page), keep };
        let others: Vec<u32> = ids.iter().copied().filter(|id| *id != source).collect();
        if others.is_empty() {
            self.ui.edit.painter = Some(painter);
            return Ok(());
        }
        // Source first, the others painted: no mode unless the button was double-clicked.
        self.paint(&painter, page, &others)?;
        self.ui.edit.painter = keep.then_some(painter);
        Ok(())
    }

    /// Paints `ids` of the page on view with what the painter holds, and puts it down unless it stays on.
    fn paint_ids(&mut self, ids: &[u32], keep: bool) -> Result<()> {
        let Some(painter) = self.ui.edit.painter.clone() else {
            return Err(bad(PAINTER_ID, "the Format Painter is not on: choose it first, with a shape selected, and then paint"));
        };
        let page = self.current_page().ok_or_else(|| bad(PAINTER_ID, "no document open"))?;
        self.paint(&painter, page, ids)?;
        if !(keep || painter.keeps()) {
            self.ui.edit.painter = None;
        }
        Ok(())
    }

    /// One `command.batch`: `shape.format`, `text.format`, the gradients, the shadow, the five effects and the sketch of `ids` with the look held, as one undo step. A look
    /// with nothing in one of them leaves it out.
    fn paint(&mut self, painter: &Painter, page: u32, ids: &[u32]) -> Result<()> {
        let mut steps: Vec<Value> = Vec::with_capacity(11);
        let own = [("shape.format", &painter.shape), ("text.format", &painter.text)];
        let extra = painter.extra.iter().map(|(command, held)| (*command, held));
        for (command, held) in own.into_iter().chain(extra) {
            if held.is_empty() {
                continue;
            }
            let mut params = held.clone();
            params.insert("ids".to_owned(), json!(ids));
            params.insert("page".to_owned(), json!(page));
            steps.push(json!({"command": command, "params": params}));
        }
        if steps.is_empty() {
            return Err(bad(PAINTER_ID, "the shape has no formatting to copy"));
        }
        self.execute("command.batch", &json!({"commands": steps, "label": "Paste Format"})).map(|_| ())
    }

    /// A press on the drawing area while the painter is on: the shape under the pointer (the group it is in, as a group is painted whole) is painted; a press on the
    /// bare page changes nothing. **The press is the painter's either way**, so no drag, no rubber band and no selection start under it.
    pub(crate) fn paint_press(&mut self, cx: &Cx, p: crate::edit::geom::P) {
        let Some(scene) = self.ui.edit.scene() else { return };
        let Some(mut target) = scene.hit(p, cx.reach(HIT_REACH)).map(|item| item.id) else { return };
        for _ in 0..MAX_DEPTH {
            match scene.get(target).and_then(|item| item.parent) {
                Some(parent) => target = parent,
                None => break,
            }
        }
        if let Err(e) = self.paint_ids(&[target], false) {
            self.set_notice(&e.to_string());
        }
    }
}

/// `shape.formatting`'s look of one shape as the parameters of the two commands that set it. A key the look has no value for (a face the cells do not name: `null`) is left
/// out, so that a paint never writes a value the source did not show.
fn held_from(look: &Value) -> (Map<String, Value>, Map<String, Value>) {
    let pick = |keys: &[&str]| -> Map<String, Value> {
        json_object(keys.iter().filter_map(|k| look.get(*k).filter(|v| !v.is_null()).map(|v| ((*k).to_owned(), v.clone()))))
    };
    let mut shape = pick(&SHAPE_KEYS);
    // A hatch or stipple, or a solid fill, is a pattern `shape.format` takes (with the colour between its marks); a gradient the old way and a master are not.
    if look.get("fill_pattern").and_then(Value::as_u64).is_some_and(|n| (1..=24).contains(&n)) {
        for key in ["fill_pattern", "fill_background"] {
            if let Some(v) = look.get(key).filter(|v| !v.is_null()) {
                shape.insert(key.to_owned(), v.clone());
            }
        }
    }
    // DiaCraft's own styles are named by their ids, and the numbers they stand on are not sent beside them (`shape.format` refuses the two together). A custom end that is not one of them
    // names a master the painter cannot send, and is left as the target has it.
    for (number, named) in [("pattern", "dash_style"), ("begin_arrow", "begin_marker"), ("end_arrow", "end_marker")] {
        if let Some(id) = look.get(named).filter(|v| v.is_string()) {
            shape.remove(number);
            shape.insert(named.to_owned(), id.clone());
        } else if number != "pattern" && shape.get(number).and_then(Value::as_u64).is_some_and(|n| n > 45) {
            shape.remove(number);
        }
    }
    // A line that has no weight (a shape with no line) holds none: `shape.format` takes a weight above 0.
    if shape.get("weight").and_then(Value::as_f64).is_some_and(|w| w <= 0.0) {
        shape.remove("weight");
    }
    (shape, pick(&TEXT_KEYS))
}

/// The theme link `shape.formatting` gives for the effect `key` (`effects_theme`), where it gives one.
fn effect_theme<'a>(look: &'a Value, key: &str) -> Option<&'a Value> {
    look.get("effects_theme").and_then(|links| links.get(key)).filter(|link| link.is_object())
}

/// Whether a theme link names the cell `cell`.
fn names_cell(link: &Value, cell: &str) -> bool {
    link.get("cells").and_then(Value::as_array).is_some_and(|cells| cells.iter().any(|c| c.as_str() == Some(cell)))
}

/// The commands that give a shape the gradients, the shadow and the five effects the look has: a gradient the source paints is made again (`on`, its layout, angle and stops),
/// a shadow too, and a reflection, glow, soft edge, bevel and 3-D rotation; a source with no effect of one of them takes that effect away (the command's own way, `preset`
/// `none` or the bevel's two `none` sides). **The cells of the shadow and the effects that follow the theme on the source are the theme's call on the shape painted**
/// (`theme`), in place of the constants. A source with no gradient needs no command: the colour `shape.format` sets turns the target's gradient off.
fn extras_from(look: &Value) -> Vec<(&'static str, Map<String, Value>)> {
    let mut out = Vec::new();
    for (key, target) in [("gradient", "fill"), ("line_gradient", "line")] {
        let Some(g) = look.get(key).and_then(Value::as_object) else { continue };
        let mut params = Map::new();
        params.insert("target".to_owned(), json!(target));
        params.insert("on".to_owned(), json!(true));
        for from in ["direction", "angle", "rotate_with_shape", "stops"] {
            if let Some(v) = g.get(from) {
                params.insert(from.to_owned(), v.clone());
            }
        }
        out.push(("shape.gradient", params));
    }
    let mut shadow = Map::new();
    let link = look.get("shadow_theme").filter(|link| link.is_object());
    match look.get("shadow").and_then(Value::as_object) {
        Some(s) => {
            shadow.insert("on".to_owned(), json!(true));
            for (from, to) in [
                ("color", "color"),
                ("transparency", "transparency"),
                ("size", "size"),
                ("blur", "blur"),
                ("angle", "angle"),
                ("distance", "distance"),
            ] {
                if let Some(v) = s.get(from) {
                    shadow.insert(to.to_owned(), v.clone());
                }
            }
            // The cells the theme answers are the call on the shape painted, with the numbers it reads; the constants above go to the cells it does not answer.
            if let Some(link) = link {
                shadow.insert("theme".to_owned(), link.clone());
            }
        }
        // The source draws none. Where the theme is what says so, the shape painted asks the theme too; where the source says so itself, the shadow is taken away.
        None => match link.filter(|link| names_cell(link, "ShdwPattern")) {
            Some(link) => {
                shadow.insert("theme".to_owned(), link.clone());
            }
            None => {
                shadow.insert("on".to_owned(), json!(false));
            }
        },
    }
    out.push(("shape.shadow", shadow));
    out.extend(effects_from(look));
    out.extend(sketch_from(look).map(|params| ("shape.sketch", params)));
    out
}

/// What `shape.sketch` is sent to give a shape the source's sketch, with `only`, which keeps defaults and a new seed out. **A source that draws one**: the switch it
/// draws with is the shape painted's own constant, so it stays sketched when the drawing's switch or theme gives no sketch any more; each of the four amounts is sent as the source
/// takes it: the theme's call where the theme answers it (`theme`), else the value drawn, and one the source takes from a style is named in `from_style`, so that a shape that reads
/// the same from its own styles goes on reading them. **The seed is never sent**: `shape.sketch` with `only` and the switch on leaves the shape painted the seed it
/// holds, or gives it its first. **A source that draws none** sends the cells it holds (a switch held as off, its amounts) and no other, and one that holds none sends nothing.
fn sketch_from(look: &Value) -> Option<Map<String, Value>> {
    let non_empty = |key: &str| look.get(key).and_then(Value::as_object).filter(|cells| !cells.is_empty());
    let mut params = match non_empty("sketch") {
        Some(drawn) => {
            let link = effect_theme(look, "sketch");
            let held = look.get("sketch_held");
            let mut params = json_object(["on"].into_iter().filter_map(|key| drawn.get(key).map(|v| (key.to_owned(), v.clone()))));
            let mut from_style = Vec::new();
            for (key, cell) in SKETCH_AMOUNTS {
                if link.is_some_and(|link| names_cell(link, cell)) {
                    continue;
                }
                let Some(v) = drawn.get(key) else { continue };
                params.insert(key.to_owned(), v.clone());
                if held.and_then(|held| held.get(key)).is_none() {
                    from_style.push(json!(key));
                }
            }
            if !from_style.is_empty() {
                params.insert("from_style".to_owned(), Value::Array(from_style));
            }
            if let Some(link) = link {
                params.insert("theme".to_owned(), link.clone());
            }
            params
        }
        None => {
            let mut held = non_empty("sketch_held")?.clone();
            held.remove("seed");
            if held.is_empty() {
                return None;
            }
            held
        }
    };
    params.insert("only".to_owned(), json!(true));
    Some(params)
}

/// The commands that give a shape the five effects of `shape.formatting` (`reflection`, `glow`, `soft_edges`, `bevel` and `rotation_3d`) as the look has them, or take one away
/// where the source has none, with the theme link of each of the first four that has one (the 3-D rotation has no theme cell). A bevel's unknown profile (a
/// number the command has no word for) is left as the target has it, unless it is the top one and the theme answers it.
fn effects_from(look: &Value) -> Vec<(&'static str, Map<String, Value>)> {
    let mut out = Vec::with_capacity(5);
    for (key, command, fields) in [
        ("reflection", "shape.reflection", &["transparency", "size", "blur", "distance"][..]),
        ("glow", "shape.glow", &["colour", "size", "transparency"][..]),
        ("soft_edges", "shape.soft_edges", &["size"][..]),
    ] {
        let mut params = Map::new();
        match look.get(key).and_then(Value::as_object) {
            Some(effect) => {
                for field in fields {
                    if let Some(v) = effect.get(*field).filter(|v| !v.is_null()) {
                        params.insert((*field).to_owned(), v.clone());
                    }
                }
            }
            None => {
                params.insert("preset".to_owned(), json!("none"));
            }
        }
        if let Some(link) = effect_theme(look, key) {
            params.insert("theme".to_owned(), link.clone());
        }
        out.push((command, params));
    }
    let mut bevel = Map::new();
    let link = effect_theme(look, "bevel");
    if let Some(link) = link {
        bevel.insert("theme".to_owned(), link.clone());
    }
    match look.get("bevel").and_then(Value::as_object) {
        Some(b) => {
            // A profile number the command has no word for (8 and 12) cannot be sent: leave the target's bevel as it is.
            let named = |word: &str, kind: &str| b.get(kind).and_then(Value::as_u64).unwrap_or(0) == 0 || b.get(word).is_some_and(Value::is_string);
            let top = named("top", "top_type") || link.is_some_and(|link| names_cell(link, "BevelTopType"));
            if top && named("bottom", "bottom_type") {
                for (from, to) in [
                    ("top", "top"),
                    ("top_width", "top_width"),
                    ("top_height", "top_height"),
                    ("bottom", "bottom"),
                    ("bottom_width", "bottom_width"),
                    ("bottom_height", "bottom_height"),
                    ("depth_colour", "depth_colour"),
                    ("depth_size", "depth_size"),
                    ("contour_colour", "contour_colour"),
                    ("contour_size", "contour_size"),
                    ("material", "material"),
                    ("lighting", "lighting"),
                    ("lighting_angle", "lighting_angle"),
                ] {
                    if let Some(v) = b.get(from).filter(|v| !v.is_null()) {
                        bevel.insert(to.to_owned(), v.clone());
                    }
                }
                out.push(("shape.bevel", bevel));
            }
        }
        None => {
            bevel.insert("top".to_owned(), json!("none"));
            bevel.insert("bottom".to_owned(), json!("none"));
            out.push(("shape.bevel", bevel));
        }
    }
    let mut rotation = Map::new();
    match look.get("rotation_3d").and_then(Value::as_object) {
        Some(t) => {
            // `shape.rotation_3d` has no field for the type: a perspective above 0 gives the target type 2, and a source of another type cannot be made the same on a shape
            // whose type is 0. The angles and the other settings are copied as they are.
            for key in ["x", "y", "z", "perspective", "keep_text_flat", "distance_from_ground"] {
                if let Some(v) = t.get(key).filter(|v| !v.is_null()) {
                    rotation.insert(key.to_owned(), v.clone());
                }
            }
            out.push(("shape.rotation_3d", rotation));
        }
        None => {
            rotation.insert("preset".to_owned(), json!("none"));
            out.push(("shape.rotation_3d", rotation));
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/painter/tests.rs"]
mod tests;
