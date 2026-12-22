//! The Layer Properties dialog while it is open.

use diacraft_engine::draw::layers::Layer;
use serde_json::{Value, json};

use super::{NewLayer, Row};

/// The colour a layer is given when its Color box is ticked and no swatch was chosen: the table's second colour is white, the third red.
const DEFAULT_SWATCH: i64 = 2;

/// The Layer Properties dialog while it is open.
pub(crate) struct PropertiesDialog {
    pub(super) page: u32,
    pub(super) rows: Vec<Row>,
    /// The layers of the page taken out in the dialog: their names, and whether their shapes go too.
    removed: Vec<(String, bool)>,
    pub(super) selected: Option<usize>,
    pub(super) renaming: Option<usize>,
    /// The box of the layer being renamed has had the keyboard.
    pub(super) rename_focused: bool,
    /// The New Layer dialog over this one, while it is open.
    pub(super) new_layer: Option<NewLayer>,
    /// The row Remove asked about, while its question is on.
    pub(super) confirm: Option<usize>,
    pub(super) unreferenced: bool,
    /// The swatch last chosen, for the Color box of a row that has none.
    pub(super) swatch: Option<(u8, u8, u8)>,
    pub(super) error: Option<String>,
}

impl PropertiesDialog {
    pub(super) fn new(page: u32, layers: &[Layer]) -> PropertiesDialog {
        PropertiesDialog {
            page,
            rows: layers.iter().map(Row::of).collect(),
            removed: Vec::new(),
            selected: None,
            renaming: None,
            rename_focused: false,
            new_layer: None,
            confirm: None,
            unreferenced: false,
            swatch: None,
            error: None,
        }
    }

    /// The commands OK and Apply send, in one `command.batch`: `layer.delete` for each layer removed, `layer.set` for each layer changed, `layer.add`
    /// for each layer made, and `layer.delete {unreferenced}` when that box is ticked. Layers are named by their names, which are unique on a page, so the
    /// removals do not move the numbers the rest are found by.
    pub(super) fn commands(&self) -> Vec<(&'static str, Value)> {
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        for (name, shapes) in &self.removed {
            out.push(("layer.delete", json!({"page": self.page, "layer": name, "shapes": if *shapes { "delete" } else { "keep" }})));
        }
        for row in &self.rows {
            if let Some(params) = row.set_params(self.page) {
                out.push(("layer.set", params));
            }
        }
        for row in self.rows.iter().filter(|r| r.was.is_none()) {
            out.push(("layer.add", row.add_params(self.page)));
        }
        if self.unreferenced {
            out.push(("layer.delete", json!({"page": self.page, "unreferenced": true})));
        }
        out
    }

    /// Rename... and a double press: row `at` gets the box that renames it.
    pub(super) fn rename(&mut self, at: Option<usize>) {
        self.renaming = at;
        self.rename_focused = false;
    }

    /// Takes row `at` out, with its shapes or without them.
    pub(super) fn remove(&mut self, at: usize, with_shapes: bool) {
        if at >= self.rows.len() {
            return;
        }
        let row = self.rows.remove(at);
        if let Some(was) = row.was {
            self.removed.push((was.name, with_shapes));
        }
        self.selected = None;
        self.renaming = None;
        self.confirm = None;
    }

    /// OK of the New Layer dialog: the layer joins the list, selected, and is made by this dialog's OK or Apply.
    pub(super) fn add(&mut self, name: &str) {
        self.rows.push(Row::made(name));
        self.selected = Some(self.rows.len().saturating_sub(1));
    }

    /// The first colour of the table that the swatch row would choose, for a Color box that is ticked with none chosen.
    pub(super) fn colour_for_box(&self, table: &[(u8, u8, u8)]) -> Option<(u8, u8, u8)> {
        self.swatch.or_else(|| table.get(usize::try_from(DEFAULT_SWATCH).unwrap_or(0)).copied())
    }
}
