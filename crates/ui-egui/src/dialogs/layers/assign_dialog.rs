//! The Assign to Layer dialog while it is open.

use serde_json::{Value, json};

use super::{AssignRow, NewLayer, Tri};

/// Whether the layer named in the New Layer dialog that Assign to Layer opens by itself starts ticked in the Layer dialog. Provisional until the reference's own answer is
/// read (R34 (a)). A layer made with New... starts ticked either way.
const PROMPT_LAYER_STARTS_TICKED: bool = true;

/// The Assign to Layer dialog while it is open.
pub(crate) struct AssignDialog {
    pub(super) page: u32,
    pub(super) ids: Vec<u32>,
    pub(super) rows: Vec<AssignRow>,
    /// The New Layer dialog over this one, while it is open.
    pub(super) new_layer: Option<NewLayer>,
    pub(super) preserve: bool,
    pub(super) error: Option<String>,
}

impl AssignDialog {
    /// The commands OK sends: the layers made, then the assignment that turns boxes on and the one that turns them off.
    pub(super) fn commands(&self) -> Vec<(&'static str, Value)> {
        let mut out: Vec<(&'static str, Value)> = Vec::new();
        for row in self.rows.iter().filter(|r| r.ix.is_none()) {
            out.push(("layer.add", json!({"page": self.page, "name": row.name})));
        }
        let named = |want: Tri| -> Vec<String> { self.rows.iter().filter(|r| r.now == want && r.now != r.start).map(|r| r.name.clone()).collect() };
        for (mode, layers) in [("add", named(Tri::On)), ("remove", named(Tri::Off))] {
            if !layers.is_empty() {
                out.push((
                    "layer.assign",
                    json!({"page": self.page, "ids": self.ids, "layers": layers, "mode": mode, "preserve_members": self.preserve}),
                ));
            }
        }
        out
    }

    /// A press on the box of row `at`: it turns on, or off when it was on, so a mixed box turns on. A box left mixed sends nothing.
    pub(super) fn cycle(&mut self, at: usize) {
        if let Some(row) = self.rows.get_mut(at) {
            row.now = if row.now == Tri::On { Tri::Off } else { Tri::On };
        }
    }

    /// OK of the New Layer dialog: the layer joins the list, and is made with the assignment by this dialog's own OK, in one step (provisional until the reference's own
    /// answer is read, R34 (a)). `prompt` says that the dialog opened by itself, on a page with no layer.
    pub(super) fn add(&mut self, name: String, prompt: bool) {
        let now = if prompt && !PROMPT_LAYER_STARTS_TICKED { Tri::Off } else { Tri::On };
        self.rows.push(AssignRow { ix: None, name, locked: false, start: Tri::Off, now });
    }
}
