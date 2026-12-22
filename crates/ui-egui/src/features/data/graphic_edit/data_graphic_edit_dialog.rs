//! The Edit Data Graphic or New Data Graphic dialog while it is open.

use std::sync::Arc;

use diacraft_engine::draw::data_graphic::definition::{Definition, Item, ItemType};
use diacraft_engine::shown;
use serde_json::{Value, json};

use crate::features::data::graphic_item::{PageField, item_params};

use super::Scope;

/// The Edit Data Graphic or New Data Graphic dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct DataGraphicEditDialog {
    /// Which opening this is: each has a card of its own.
    pub(super) opening: u64,
    /// The data graphic as the drawing spells it; `None` while New Data Graphic has made none.
    pub(super) name: Option<String>,
    /// The page the dialog was opened on, and the shapes selected there then (at most [`MAX_HOSTS`](diacraft_engine::draw::data_graphic::MAX_HOSTS)).
    pub(super) page: u32,
    pub(super) shapes: Vec<u32>,
    /// The definition as the dialog shows it; the drawing's own is changed by OK and Apply alone.
    pub(super) draft: Definition,
    /// The definition as the dialog opened or as Apply last left it: Apply waits for the draft to differ from it.
    pub(super) original: Definition,
    /// The data fields of the page, for the lists of the table.
    pub(super) fields: Arc<Vec<PageField>>,
    /// The row last used: what Edit Item, Delete and the arrows work on.
    pub(super) row: Option<usize>,
    pub(super) scope: Scope,
    /// What the engine said when OK or Apply failed.
    pub(super) error: Option<String>,
    /// The question of New Data Graphic, "Apply this data graphic to the selected shapes?", while it is on the screen: whether the press that raised it was OK (the dialog closes) and not Apply.
    pub(super) asking: Option<bool>,
}

impl DataGraphicEditDialog {
    pub(super) fn title(&self) -> String {
        match &self.name {
            Some(name) => format!("Edit Data Graphic: {}", shown(name, 64)),
            None => "New Data Graphic".to_owned(),
        }
    }

    /// Why OK and Apply are quiet.
    pub(super) fn why(&self) -> Option<&'static str> {
        (self.name.is_none() && self.draft.items.is_empty()).then_some("Add an item with New Item.")
    }

    /// Whether anything is changed since the dialog opened or Apply last sent it: the draft, or Only selected shapes chosen.
    pub(super) fn changed(&self) -> bool {
        !self.draft.same_content(&self.original) || self.scope == Scope::Selected
    }

    /// Whether Apply can be pressed: there is something to send, and the data graphic can be made.
    pub(super) fn can_apply(&self) -> bool {
        self.why().is_none() && self.changed()
    }

    /// Only selected shapes needs a shape, and a data graphic that has been made.
    pub(super) fn scope_enabled(&self) -> bool {
        self.name.is_some() && !self.shapes.is_empty()
    }

    /// Whether the row `at` holds an item that draws: a Color by Value item draws no member, and a move of one, or past one, changes nothing.
    fn draws(&self, at: usize) -> bool {
        self.draft.items.get(at).is_some_and(|i| i.kind != ItemType::ColorByValue)
    }

    /// Move Up is live on an item that draws and has another that draws above it: not on the first row, and not on a Color by Value item.
    pub(super) fn can_up(&self) -> bool {
        self.row.is_some_and(|at| self.draws(at) && at.checked_sub(1).is_some_and(|above| self.draws(above)))
    }

    /// Move Down is live on an item that draws and has another that draws below it.
    pub(super) fn can_down(&self) -> bool {
        self.row.is_some_and(|at| self.draws(at) && self.draws(at.saturating_add(1)))
    }

    /// The Position column of an item: Default, or its two places, and blank for a Color by Value item, which has none.
    pub(super) fn position_caption(item: &Item) -> String {
        if item.kind == ItemType::ColorByValue {
            String::new()
        } else if item.use_default_position {
            "Default".to_owned()
        } else {
            format!("{}, {}", item.position.horizontal.caption(), item.position.vertical.caption())
        }
    }

    /// Gives the items their defaults after the draft changed, and finds the row again. A new item stays where it was added, at the end, until the definition is written: the table lists a
    /// Color by Value item first only when it opens on a written definition.
    pub(super) fn settle_around(&mut self, item: &Item) {
        self.draft.follow_defaults();
        self.row = self.draft.items.iter().position(|i| i.same_content(item));
    }

    pub(super) fn delete_row(&mut self) {
        let Some(at) = self.row.filter(|at| *at < self.draft.items.len()) else { return };
        self.draft.items.remove(at);
        self.row = (!self.draft.items.is_empty()).then(|| at.min(self.draft.items.len().saturating_sub(1)));
        self.error = None;
    }

    pub(super) fn move_row(&mut self, up: bool) {
        let Some(at) = self.row else { return };
        let to = if up { at.checked_sub(1) } else { at.checked_add(1) };
        if let Some(to) = to
            && self.draft.move_item(at, to)
        {
            self.row = Some(to);
            self.error = None;
        }
    }

    /// The commands OK and Apply send for the draft: `(command, params)`. New Data Graphic's `give` is whether the shapes selected get the data graphic it makes.
    pub(super) fn commands(&self, next_name: &str, give: bool) -> Vec<(&'static str, Value)> {
        let items: Vec<Value> = self.draft.items.iter().map(item_params).collect();
        let position = json!({"horizontal": self.draft.default_position.horizontal.word(), "vertical": self.draft.default_position.vertical.word()});
        match &self.name {
            Some(name) => {
                let mut params = json!({
                    "name": name, "items": items, "default_position": position, "show_border": self.draft.show_border, "hides_text": self.draft.hides_text,
                });
                if let (Scope::Selected, Some(map)) = (self.scope, params.as_object_mut()) {
                    map.insert("scope".to_owned(), json!(self.scope.word()));
                    map.insert("ids".to_owned(), json!(self.shapes));
                    map.insert("page".to_owned(), json!(self.page));
                }
                vec![("data_graphic.edit", params)]
            }
            None => {
                let define = json!({
                    "name": next_name, "items": items, "default_position": position, "show_border": self.draft.show_border, "hides_text": self.draft.hides_text,
                });
                let mut out = vec![("data_graphic.define", define)];
                // The new data graphic goes to the shapes selected, where the person says so.
                if give && !self.shapes.is_empty() {
                    out.push(("data_graphic.apply", json!({"graphic": next_name, "ids": self.shapes, "page": self.page})));
                }
                out
            }
        }
    }
}
