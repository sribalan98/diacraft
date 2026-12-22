//! The box that takes the place of a row's words while its name is typed: Enter or a click away writes it, Escape leaves it.

use egui::text::CCursorRange;
use egui::{Id, Key, Rect, TextEdit, Ui};
use serde_json::{Value, json};

use super::tree::{Line, Node, Tree, full_name};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most characters the box takes: the most a name holds.
const NAME_CHARS: usize = 255;

/// The name box of a row.
pub(super) struct Naming {
    pub node: Node,
    /// What is typed; none until the box is first drawn, which starts it with the row's name.
    text: Option<String>,
    was: String,
    fresh: bool,
}

impl Naming {
    pub fn new(node: Node) -> Naming {
        Naming { node, text: None, was: String::new(), fresh: true }
    }
}

impl DiacraftApp {
    /// Draws the box over the words of the row `line` when it is the row being named, and writes the name when the box is left.
    pub(super) fn explorer_name_box(&mut self, ui: &mut Ui, t: &Tokens, tree: &Tree, line: &Line, area: Rect) {
        let Some(mut naming) = self.ui.panes.explorer.naming.take() else { return };
        if naming.node != line.node {
            self.ui.panes.explorer.naming = Some(naming);
            return;
        }
        if naming.text.is_none() {
            let Some(name) = self.session().document().and_then(|doc| full_name(tree, doc, line)) else { return };
            naming.was.clone_from(&name);
            naming.text = Some(name);
        }
        let field = box_id();
        let ctx = ui.ctx().clone();
        let Some(text) = naming.text.as_mut() else { return };
        if ctx.memory(|m| m.focused()) != Some(field) {
            ctx.memory_mut(|m| m.request_focus(field));
        }
        if naming.fresh {
            let mut state = egui::text_edit::TextEditState::load(&ctx, field).unwrap_or_default();
            state.cursor.set_char_range(Some(CCursorRange::select_all_str(text)));
            state.store(&ctx, field);
            naming.fresh = false;
        }
        let out = ui.put(
            area,
            TextEdit::singleline(text).id(field).font(theme::font(size::LABEL)).text_color(t.text).char_limit(NAME_CHARS).desired_width(area.width()),
        );
        out.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Name"));
        // Escape is the box's: without this egui takes the focus from the box as the frame begins, and the drawing's keys take the Escape.
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(field, egui::EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: true })
        });
        let (escape, enter) = ui.input(|i| (i.key_pressed(Key::Escape), i.key_pressed(Key::Enter)));
        self.note("explorer.name", area, true);
        self.explorer_hold_keys(ui.ctx());
        if !(out.lost_focus() || enter || escape) {
            self.ui.panes.explorer.naming = Some(naming);
            return;
        }
        let typed = naming.text.unwrap_or_default();
        let typed = typed.trim();
        if escape || typed.is_empty() || typed == naming.was {
            return;
        }
        if let Some((command, params)) = command_for(naming.node, typed)
            && let Err(e) = self.execute(command, &params)
        {
            self.set_notice(&e.to_string());
        }
    }
}

fn box_id() -> Id {
    Id::unique("explorer_name_box")
}

/// The command that writes the name `name` to what `node` stands for.
fn command_for(node: Node, name: &str) -> Option<(&'static str, Value)> {
    Some(match node {
        Node::Page(id) => ("page.rename", json!({ "id": id, "name": name })),
        Node::Shape { page, id } => ("shape.rename", json!({ "id": id, "page": page, "name": name })),
        Node::Layer { page, ix } => ("layer.set", json!({ "page": page, "layer": ix, "name": name })),
        Node::Style(id) => ("style.rename", json!({ "id": id, "name": name })),
        Node::Master(id) => ("master.rename", json!({ "master": id, "name": name })),
        Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => return None,
    })
}
