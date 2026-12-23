//! Drawing Explorer: a tree of the document: the foreground and background pages, each
//! with its Shapes and Layers folders, the styles, the masters and the patterns.
//!
//! A page's row goes to the page (`page.select`), a shape's selects it (`window.explorerPick`), F2 renames (`window.explorerRename`) and folders
//! open and close (`window.explorerBranch`). A right click on the drawing, a page, a shape, a style or a master opens its ShapeSheet;
//! a master's is its first top-level shape's. The work is bounded (counted by tests through
//! `test_support/work.rs`): the tree is made once for each revision, a folder's names are read when it is open, and only the rows in view are
//! drawn. Ours, where no specification settles it: a master whose pattern flags name a fill pattern, a line pattern or a line end is listed
//! under that name and not under Masters, and a page `UIVisibility` hides is listed, as the page tabs list it.

mod branch;
mod commands;
mod rename;
mod rows;
mod sheet_of;
mod tree;

pub use branch::Branch;

use std::collections::{HashMap, HashSet};

use egui::{Align2, Key, Modifiers, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::edit::keyboard::keyboard_menu::{MenuAgain, opened_again};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, paint_button_bg};
use crate::work;

use diacraft_engine::EngineError;
use diacraft_engine::doc::{CellAddr, Document, Resolver, ShapeType, SheetRef};
use rename::Naming;
use rows::{Glyph, Look, ROW_H, element_of};
use sheet_of::SheetOf;
use tree::{Line, Node, Tree};

/// What the tree remembers: the branches and folders the person has folded or opened, the tree as it was made for the last revision, the row last picked and the
/// name being typed.
#[derive(Default)]
pub(crate) struct ExplorerState {
    chosen: HashMap<Branch, bool>,
    open: HashSet<Node>,
    /// Counts the folds and unfolds, so that the rows are laid out again after one.
    version: u64,
    tree: Option<Tree>,
    menu: Option<MenuAgain>,
    cursor: Option<Node>,
    naming: Option<Naming>,
    /// The last pass in which a row of the tree or its name box held the keyboard.
    keys_pass: Option<u64>,
}

/// What a press on a row asks for; done when every row is drawn, so that the tree does not change under them.
enum Act {
    Toggle(Node),
    Pick(Node),
}

impl ExplorerState {
    /// A drawing replaced the open one: the tree of the old one is not shown for the new. The branches the person folded or unfolded stay as they are.
    pub(crate) fn forget_tree(&mut self) {
        self.tree = None;
        self.open.clear();
        self.version += 1;
        self.cursor = None;
        self.naming = None;
    }

    pub fn is_open(&self, branch: Branch) -> bool {
        self.chosen.get(&branch).copied().unwrap_or(branch.unfolded_at_first())
    }

    fn is_open_node(&self, node: Node) -> bool {
        match node {
            Node::Branch(branch) => self.is_open(branch),
            node => self.open.contains(&node),
        }
    }

    fn set_open(&mut self, node: Node, open: bool) {
        match node {
            Node::Branch(branch) => {
                self.chosen.insert(branch, open);
            }
            node if open => {
                self.open.insert(node);
            }
            node => {
                self.open.remove(&node);
            }
        }
        self.version += 1;
    }
}

impl DiacraftApp {
    /// The window state's word for the branches that are unfolded.
    pub(crate) fn explorer_state(&self) -> Value {
        json!(Branch::ALL.iter().filter(|b| self.ui.panes.explorer.is_open(**b)).map(|b| b.word()).collect::<Vec<_>>())
    }

    /// Whether a row of the tree or its name box holds the keyboard, so that the drawing's keys stand aside.
    pub(crate) fn explorer_keys_held(&self, ctx: &egui::Context) -> bool {
        self.ui.panes.explorer.keys_pass.is_some_and(|pass| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1)
    }

    fn explorer_hold_keys(&mut self, ctx: &egui::Context) {
        self.ui.panes.explorer.keys_pass = Some(ctx.cumulative_pass_nr());
    }

    pub(super) fn explorer_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let key = (self.ui.generation, self.session.revision());
        // The tree is made again only when the drawing is another revision of another generation.
        let counted = self.ui.panes.explorer.tree.take().filter(|tree| tree.key == key);
        let mut tree = match counted {
            Some(tree) => tree,
            None => match self.session.document() {
                Some(doc) => Tree::counted(doc, key),
                None => {
                    ui.add(egui::Label::new(egui::RichText::new("No drawing open.").font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                    return;
                }
            },
        };
        if let Some(doc) = self.session.document() {
            let state = &self.ui.panes.explorer;
            tree.lay_out(doc, state.version, &|node| state.is_open_node(node));
        }
        // A name box whose row is not listed any more is dropped.
        let gone = self.ui.panes.explorer.naming.as_ref().is_some_and(|n| !tree.lines.iter().any(|l| l.node == n.node));
        if gone {
            self.ui.panes.explorer.naming = None;
        }
        let mut focused = self.drawing_row(ui, t);
        let (acts, rows_focused) = self.tree_rows(ui, t, &mut tree);
        focused |= rows_focused;
        for act in acts {
            self.explorer_act(act);
        }
        if focused {
            self.explorer_hold_keys(ui.ctx());
            if self.ui.panes.explorer.naming.is_none() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2)) {
                self.explorer_f2();
            }
        }
        self.ui.panes.explorer.tree = Some(tree);
    }

    /// Draws the rows in view, and takes the room the others would have. → what was pressed, and whether one of the rows holds the keyboard.
    fn tree_rows(&mut self, ui: &mut Ui, t: &Tokens, tree: &mut Tree) -> (Vec<Act>, bool) {
        let gap = ui.spacing().item_spacing.y;
        let stride = ROW_H + gap;
        let total = tree.lines.len();
        let (top, clip) = (ui.cursor().top(), ui.clip_rect());
        let row_at = |y: f32| (((y - top) / stride).max(0.0) as usize).min(total);
        let (first, last) = (row_at(clip.top()), row_at(clip.bottom()).saturating_add(1).min(total));
        let space = |ui: &mut Ui, rows: usize| {
            if rows > 0 {
                let height = rows as f32 * stride - gap;
                ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            }
        };
        let marked = self.explorer_marks();
        let current = self.current_page();
        let mut acts = Vec::new();
        let mut focused = false;
        space(ui, first);
        let lines = tree.lines.get(first..last).unwrap_or_default().to_vec();
        for (line, (words, glyph)) in lines.iter().zip(self.explorer_looks(tree, &lines)) {
            let selected = match line.node {
                Node::Page(page) => Some(page) == current,
                Node::Shape { page, id } => Some(page) == current && marked.contains(&id),
                _ => false,
            };
            let row = rows::draw(ui, t, line, &Look { words: &words, glyph, marked: selected });
            focused |= row.row.has_focus() || row.arrow.as_ref().is_some_and(egui::Response::has_focus);
            let name = element_of(line.node);
            self.note(name.clone(), row.row.rect, true);
            if let Some(arrow) = &row.arrow {
                self.note(format!("explorer.toggle.{}", name.trim_start_matches("explorer.")), arrow.rect, true);
            }
            self.row_pressed(line, &row, &mut acts);
            if let Some(of) = SheetOf::of(line.node) {
                self.sheet_row_menu(&row.row, of);
            }
            self.explorer_name_box(ui, t, tree, line, row.words);
        }
        space(ui, total.saturating_sub(last));
        (acts, focused)
    }

    /// The words and the icon of each of the rows `lines`, read with one resolver of the drawing for them all.
    fn explorer_looks(&self, tree: &mut Tree, lines: &[Line]) -> Vec<(String, Glyph)> {
        let Some(doc) = self.session.document() else { return lines.iter().map(|_| (String::new(), Glyph::None)).collect() };
        work::count(|w| w.explorer_resolvers_made += 1);
        let resolver = Resolver::new(doc);
        lines.iter().map(|line| (tree.caption(doc, line), glyph_of(doc, &resolver, tree, line))).collect()
    }

    /// What a press on a row or on its arrow asks for.
    fn row_pressed(&mut self, line: &Line, row: &rows::Row, acts: &mut Vec<Act>) {
        if row.arrow.as_ref().is_some_and(egui::Response::clicked) {
            acts.push(Act::Toggle(line.node));
        }
        let folder_row = matches!(line.node, Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. });
        if row.row.clicked() {
            row.row.request_focus();
            self.ui.panes.explorer.cursor = Some(line.node);
            if !folder_row {
                acts.push(Act::Pick(line.node));
            } else if line.folder && !row.row.double_clicked() {
                // A folder's row opens and closes it; the second click of a double click does not close it again.
                acts.push(Act::Toggle(line.node));
            }
        }
        if !folder_row && line.folder && row.row.double_clicked() {
            acts.push(Act::Toggle(line.node));
        }
    }

    /// The shapes selected on the page on view, whose rows are marked.
    fn explorer_marks(&mut self) -> HashSet<u32> {
        let current = self.current_page();
        if self.ui.edit.selection_page() != current {
            return HashSet::new();
        }
        self.ui.edit.selection().iter().chain(self.selected_guide_ids()).copied().collect()
    }

    fn explorer_act(&mut self, act: Act) {
        let done = match act {
            Act::Toggle(node) => {
                let open = !self.ui.panes.explorer.is_open_node(node);
                self.ui.panes.explorer.set_open(node, open);
                return;
            }
            Act::Pick(Node::Page(id)) => self.execute("page.select", &json!({ "id": id })),
            Act::Pick(Node::Shape { page, id }) => self.execute("window.explorerPick", &json!({ "id": id, "page": page })),
            Act::Pick(_) => return,
        };
        if let Err(e) = done {
            self.set_notice(&refusal_words(&e));
        }
    }

    /// F2 on the row last picked: its name box, or why it has none.
    fn explorer_f2(&mut self) {
        let params = match self.ui.panes.explorer.cursor {
            None => return,
            Some(Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. }) => {
                self.set_notice("Folders keep their names.");
                return;
            }
            Some(Node::Page(id)) => json!({ "of": "page", "id": id }),
            Some(Node::Shape { page, id }) => json!({ "of": "shape", "page": page, "id": id }),
            Some(Node::Layer { page, ix }) => json!({ "of": "layer", "page": page, "id": ix }),
            Some(Node::Style(id)) => json!({ "of": "style", "id": id }),
            Some(Node::Master(id)) => json!({ "of": "master", "id": id }),
        };
        if let Err(e) = self.execute("window.explorerRename", &params) {
            self.set_notice(&refusal_words(&e));
        }
    }

    /// The first row, the drawing: a right click opens its ShapeSheet. → whether it holds the keyboard.
    fn drawing_row(&mut self, ui: &mut Ui, t: &Tokens) -> bool {
        let name = self.display_name();
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListItem, true, &name));
        paint_button_bg(ui, r, &resp, true, false, t, 3);
        let clip = ui.painter().with_clip_rect(r);
        clip.text(pos2(r.left() + 8.0, r.center().y), Align2::LEFT_CENTER, &name, theme::font_strong(size::LABEL), t.text);
        self.note("explorer.drawing", r, true);
        self.sheet_row_menu(&resp, SheetOf::Document);
        if resp.clicked() {
            resp.request_focus();
            self.ui.panes.explorer.cursor = None;
        }
        resp.has_focus()
    }

    /// The right-click menu of a row that has a sheet: Show ShapeSheet.
    fn sheet_row_menu(&mut self, resp: &egui::Response, of: SheetOf) {
        let t = Tokens::get(&resp.ctx);
        let mut chosen = false;
        let popup = egui::Popup::context_menu(resp);
        let popup = opened_again(popup, resp, &mut self.ui.panes.explorer.menu);
        popup.show(|ui| {
            ui.set_width(170.0);
            let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
            widgets::name_button(&row, true, "Show ShapeSheet");
            paint_button_bg(ui, rect, &row, true, false, &t, 3);
            ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, "Show ShapeSheet", theme::font(size::LABEL), t.text);
            self.note("explorer.menu.sheet", rect, true);
            if row.clicked() {
                chosen = true;
                ui.close();
            }
        });
        if !chosen {
            return;
        }
        let params = match of {
            SheetOf::Document => json!({"of": "document"}),
            SheetOf::Page(id) => json!({"of": "page", "page": id}),
            SheetOf::Shape { page, id } => json!({"of": "shape", "page": page, "id": id}),
            SheetOf::Style(id) => json!({"of": "style", "style": id}),
            SheetOf::Master(id) => {
                // The master's first top-level shape that is not deleted, where its cells are; a master with none has its page sheet.
                let shape = self.session().document().and_then(|d| d.master(id)).and_then(|m| m.shapes.iter().find(|s| !s.del).map(|s| s.id));
                match shape {
                    Some(shape) => json!({"of": "master", "master": id, "id": shape}),
                    None => json!({"of": "master", "master": id}),
                }
            }
        };
        if let Err(e) = self.execute("window.shapesheet", &params) {
            self.set_notice(&e.to_string());
        }
    }
}

/// The icon of a row.
fn glyph_of(doc: &Document, resolver: &Resolver<'_>, tree: &Tree, line: &Line) -> Glyph {
    match line.node {
        Node::Page(_) => Glyph::Page,
        Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => Glyph::Folder,
        Node::Layer { .. } => Glyph::Layer,
        Node::Style(_) => Glyph::Style,
        Node::Master(_) => Glyph::Master,
        Node::Shape { .. } => {
            let Some((shape, at)) = tree.shape_of(doc, line).zip(tree.shape_ref(line)) else { return Glyph::Shape };
            match shape.kind {
                ShapeType::Guide => Glyph::Guide,
                _ if is_one_d(resolver, &SheetRef::Shape(at)) => Glyph::Connector,
                ShapeType::Group => Glyph::Group,
                _ => Glyph::Shape,
            }
        }
    }
}

/// Whether a shape has two ends: a connector or a line.
fn is_one_d(resolver: &Resolver<'_>, sheet: &SheetRef) -> bool {
    ["BeginX", "EndX"]
        .iter()
        .all(|name| resolver.resolve(sheet, &CellAddr::direct(name)).is_some_and(|f| f.formula.cell.is_some() || f.value.cell.is_some()))
}

/// The words of a refused command for the status bar: its own, without the name of the command.
fn refusal_words(e: &EngineError) -> String {
    match e {
        EngineError::BadParams { msg, .. } => msg.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/explorer/tests.rs"]
mod tests;
