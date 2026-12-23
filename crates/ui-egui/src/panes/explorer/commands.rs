//! The window commands of Drawing Explorer: fold a folder, pick a shape, and open a row's name box.

use diacraft_engine::Result;
use diacraft_engine::doc::{Owner, ShapeType};
use diacraft_engine::draw::layers::read_layers;
use serde_json::json;

use super::Branch;
use super::rename::Naming;
use super::tree::Node;
use crate::app::DiacraftApp;
use crate::commands::bad;

impl DiacraftApp {
    /// `window.explorerBranch`: folds or unfolds a branch of the tree, a page, its Shapes or Layers folder, a group or a group's Shapes folder; without `open` it is toggled.
    pub(crate) fn explorer_branch_command(&mut self, name: &str, page: Option<u32>, shape: Option<u32>, open: Option<bool>) -> Result<()> {
        const ID: &str = "window.explorerBranch";
        let page_of = || page.ok_or_else(|| bad(ID, "missing `page`"));
        let node = match name.trim().to_ascii_lowercase().as_str() {
            "page" => Node::Page(page_of()?),
            "layers" => Node::Layers(page_of()?),
            "shapes" => match shape {
                None => Node::Shapes(page_of()?),
                Some(id) => Node::Members { page: page_of()?, id },
            },
            "group" => Node::Shape { page: page_of()?, id: shape.ok_or_else(|| bad(ID, "missing `shape`"))? },
            _ => Node::Branch(Branch::from_name(name).ok_or_else(|| {
                let names: Vec<&str> = Branch::ALL.iter().map(|b| b.word()).chain(["page", "shapes", "layers", "group"]).collect();
                bad(ID, format!("no branch `{}`; the branches are: {}", diacraft_engine::shown(name, 32), names.join(", ")))
            })?),
        };
        let open = open.unwrap_or(!self.ui.panes.explorer.is_open_node(node));
        self.ui.panes.explorer.set_open(node, open);
        Ok(())
    }

    /// `window.explorerPick`: shows the page, selects the shape alone (a member inside its group, a guide as a guide) and brings it into view. No step of the undo history.
    pub(crate) fn explorer_pick_command(&mut self, id: u32, page: Option<u32>) -> Result<()> {
        const ID: &str = "window.explorerPick";
        let page = page.or_else(|| self.current_page()).ok_or_else(|| bad(ID, "no document open"))?;
        let (guide, member, name) = {
            let doc = self.session().document().ok_or_else(|| bad(ID, "no document open"))?;
            let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| bad(ID, format!("page {page} has no shape {id}")))?;
            let shape = doc.shape(&at).ok_or_else(|| bad(ID, format!("page {page} has no shape {id}")))?;
            let name = shape.name.as_deref().or(shape.name_u.as_deref()).map_or_else(|| format!("Sheet.{id}"), |n| diacraft_engine::shown(n, 48));
            (shape.kind == ShapeType::Guide, at.path.len() > 1, name)
        };
        if self.current_page() != Some(page) {
            self.execute("page.select", &json!({ "id": page }))?;
        }
        self.ui.panes.explorer.cursor = Some(Node::Shape { page, id });
        if guide {
            return self.pick_guide(page, id);
        }
        self.ensure_scene(page);
        let (drawn, selectable) = self.ui.edit.scene().map_or((false, false), |scene| (scene.get(id).is_some(), scene.selectable(id)));
        // A refusal is the command's error: a notice set here would go the moment the command succeeds.
        if !drawn && member {
            // A member of a group whose Selection is Group only has no item in the scene: the tree is the way to it.
            self.select_unseen(page, id);
            return Ok(());
        }
        if !drawn {
            return Err(bad(ID, format!("{name} is past what the window draws, so it cannot be selected.")));
        }
        if !selectable {
            return Err(bad(ID, format!("{name} is locked against selection, or its layer is locked or hidden.")));
        }
        self.select(&[id]);
        self.reveal_selection();
        Ok(())
    }

    fn pick_guide(&mut self, page: u32, id: u32) -> Result<()> {
        const ID: &str = "window.explorerPick";
        if !self.ui.show_guides {
            return Err(bad(ID, "Guides are hidden: show them on the View tab to select one."));
        }
        self.select(&[]);
        self.select_found_guides(&[id]);
        if self.ui.edit.selection_page() != Some(page) {
            return Err(bad(ID, "That guide cannot be selected."));
        }
        Ok(())
    }

    /// `window.explorerRename`: opens the name box of a row (F2). A folder, a pattern and a built-in style keep their names, and are refused in words.
    pub(crate) fn explorer_rename_command(&mut self, of: &str, id: u32, page: Option<u32>) -> Result<()> {
        const ID: &str = "window.explorerRename";
        let page = page.or_else(|| self.current_page());
        let page_of = || page.ok_or_else(|| bad(ID, "no document open"));
        let node = match of {
            "page" => Node::Page(id),
            "shape" => Node::Shape { page: page_of()?, id },
            "layer" => Node::Layer { page: page_of()?, ix: id },
            "style" => Node::Style(id),
            "master" => Node::Master(id),
            _ => return Err(bad(ID, "`of` must be page, shape, layer, style or master")),
        };
        let doc = self.session().document().ok_or_else(|| bad(ID, "no document open"))?;
        match node {
            Node::Page(id) => {
                if doc.page(id).is_none() {
                    return Err(bad(ID, format!("there is no page {id}")));
                }
            }
            Node::Shape { page, id } => {
                if doc.page(page).is_none() {
                    return Err(bad(ID, format!("there is no page {page}")));
                }
                if doc.find_shape(Owner::Page(page), id).is_none() {
                    return Err(bad(ID, format!("there is no shape {id}")));
                }
            }
            Node::Layer { page, ix } => {
                if doc.page(page).is_none() {
                    return Err(bad(ID, format!("there is no page {page}")));
                }
                if !read_layers(doc, page).unwrap_or_default().iter().any(|layer| layer.ix == ix) {
                    return Err(bad(ID, format!("there is no layer {ix}")));
                }
            }
            Node::Style(id) => {
                let style = doc.styles.iter().find(|s| s.id == id).ok_or_else(|| bad(ID, format!("there is no style {id}")))?;
                if diacraft_engine::draw::is_built_in_style(style) {
                    return Err(bad(ID, "A built-in style keeps its name."));
                }
            }
            Node::Master(id) => {
                let master = doc.master(id).ok_or_else(|| bad(ID, format!("there is no master {id}")))?;
                if Branch::of_master(master.pattern_flags) != Branch::Masters {
                    return Err(bad(ID, "A pattern keeps its name."));
                }
            }
            Node::Branch(_) | Node::Shapes(_) | Node::Layers(_) | Node::Members { .. } => {
                return Err(bad(ID, "that row cannot be renamed"));
            }
        }
        self.ui.panes.explorer.cursor = Some(node);
        self.ui.panes.explorer.naming = Some(Naming::new(node));
        Ok(())
    }
}
