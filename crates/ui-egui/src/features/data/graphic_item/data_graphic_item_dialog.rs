//! The Edit Item dialog while it is open.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use diacraft_engine::draw::data_graphic::definition::{
    ColoringMethod, Horizontal, Item, ItemType, MAX_ASSIGNMENTS, Matches, Operand, OperandKind, Position, Rule, Vertical, default_details,
    initial_rules,
};
use diacraft_engine::formatting::Rgb;
use jiff::civil::Date;

use super::{Editing, Icons, PageField, Route, braced, label_in, new_row, place_of, range_rows, starting_tables, unique_rows};

/// Counts the openings, so that each has a card of its own.
static OPENINGS: AtomicU64 = AtomicU64::new(0);

/// The draft of one type.
#[derive(Clone, Debug)]
pub(super) struct Draft {
    /// The item; a Color by Value item holds the rows of the coloring method that is not shown as its other table, so that choosing that method again shows them.
    pub(super) item: Item,
}

/// The Edit Item dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct DataGraphicItemDialog {
    /// Which opening this is. egui keeps the size and the scroll of a card by its id: with one id for each opening, the card is sized for what it holds and starts at its top.
    pub(super) opening: u64,
    /// The definition the item is in, as the drawing spells it.
    pub(super) name: String,
    /// The page the dialog was opened on, and the shape selected there then, whose rows More Fields... lists.
    pub(super) page: u32,
    pub(super) shape: Option<u32>,
    /// The item's number, from 1; `None` while it is a new item.
    pub(super) index: Option<usize>,
    /// The definition's default position, which Use default position shows.
    pub(super) default: Position,
    /// A Shape Data label in braces, or a formula; empty while none is chosen.
    pub(super) field: String,
    pub(super) fields: Arc<Vec<PageField>>,
    /// The type shown.
    pub(super) kind: ItemType,
    /// One draft for each type, in the order of [`ItemType::ALL`].
    pub(super) drafts: Vec<Draft>,
    /// The row of Color assignments last used: what Delete takes out and Insert follows.
    pub(super) row: Option<usize>,
    pub(super) editing: Option<Editing>,
    /// The edit box that opens takes the keyboard in the next frame.
    pub(super) focus: bool,
    /// The day it is, where the calendar starts.
    today: Date,
    /// What a range row with no fill shows, for the first, second, third and later rows: the drawing theme's fill colour mixed with white.
    pub(super) open_fills: [Option<Rgb>; 4],
    pub(super) icons: Icons,
    /// What the engine said when OK failed.
    pub(super) error: Option<String>,
    /// Whether the dialog changes an item of the draft that Edit Data Graphic holds, and not one of the drawing's own definition: OK gives the item to that dialog and sends nothing.
    pub(super) for_draft: bool,
}

impl DataGraphicItemDialog {
    /// A dialog on item `held` of the definition `name`, or on a new item, opened on `page` with `shape` selected.
    pub(super) fn new(
        name: &str,
        held: Option<(usize, Item)>,
        default: Position,
        own: Option<String>,
        fields: Arc<Vec<PageField>>,
        (page, shape): (u32, Option<u32>),
        today: Date,
    ) -> Self {
        let field = match &held {
            Some((_, item)) => item.field.clone(),
            // A new item starts on a field of the shape it was opened over, else on the page's first.
            None => own.or_else(|| fields.first().map(|f| f.label.clone())).map(|label| braced(&label)).unwrap_or_default(),
        };
        let numeric = label_in(&field).is_some_and(|label| fields.iter().any(|f| f.label == label && f.numeric));
        let kind = held.as_ref().map_or(if numeric { ItemType::DataBar } else { ItemType::Text }, |(_, item)| item.kind);
        let tag = held.as_ref().map(|(_, item)| item.tag.clone()).unwrap_or_default();
        let drafts = ItemType::ALL
            .iter()
            .map(|of| {
                let item = match &held {
                    Some((_, item)) if item.kind == *of => item.clone(),
                    _ if *of == ItemType::IconSet => offered_icon_set(&field, &tag),
                    _ => Item { position: default, tag: tag.clone(), ..Item::new(*of, &field) },
                };
                Draft { item }
            })
            .collect();
        let mut dialog = DataGraphicItemDialog {
            opening: OPENINGS.fetch_add(1, Ordering::Relaxed),
            name: name.to_owned(),
            page,
            shape,
            index: held.as_ref().map(|(at, _)| *at),
            default,
            field,
            fields,
            kind,
            drafts,
            row: None,
            editing: None,
            focus: false,
            today,
            open_fills: [None; 4],
            icons: Icons::default(),
            error: None,
            for_draft: false,
        };
        // The rows a Color by Value item holds already are shown as they are.
        if held.is_none_or(|(_, item)| item.kind != ItemType::ColorByValue) {
            dialog.fill_colours();
        }
        dialog
    }

    pub(super) fn title(&self) -> &'static str {
        if self.index.is_some() { "Edit Item" } else { "New Item" }
    }

    /// Whether the dialog changes an item of the draft Edit Data Graphic holds (and not one of the drawing's definition).
    pub(crate) fn is_for_draft(&self) -> bool {
        self.for_draft
    }

    pub(super) fn draft(&self) -> Option<&Draft> {
        self.drafts.get(place_of(self.kind))
    }

    pub(super) fn item_mut(&mut self) -> Option<&mut Item> {
        self.drafts.get_mut(place_of(self.kind)).map(|d| &mut d.item)
    }

    /// The item as OK sends it: the draft of the type shown, on the field chosen.
    pub(super) fn item(&self) -> Option<Item> {
        let mut item = self.draft()?.item.clone();
        item.field = self.field.clone();
        Some(item)
    }

    /// The field of the page the item reads, where it reads one by its label.
    fn page_field(&self) -> Option<&PageField> {
        let label = label_in(&self.field)?;
        self.fields.iter().find(|f| f.label == label).or_else(|| self.fields.iter().find(|f| f.label.eq_ignore_ascii_case(label)))
    }

    /// The coloring methods offered: a unique value for any field, and a range for a number field, or where the item has it.
    pub(super) fn methods(&self) -> Vec<ColoringMethod> {
        let held = self.drafts.get(place_of(ItemType::ColorByValue)).map_or(ColoringMethod::Unique, |d| d.item.coloring);
        let numeric = self.page_field().is_some_and(|f| f.numeric);
        if numeric || held == ColoringMethod::Range { vec![ColoringMethod::Unique, ColoringMethod::Range] } else { vec![ColoringMethod::Unique] }
    }

    /// Why OK is quiet.
    pub(super) fn why(&self) -> Option<&'static str> {
        self.field.trim().is_empty().then_some("Choose a data field.")
    }

    /// Gives the Color by Value draft a row for each value of the field, where it has none, and on a number field the four ranges as its other table.
    fn fill_colours(&mut self) {
        let (values, numeric) = self.page_field().map(|f| (f.values.clone(), f.numeric)).unwrap_or_default();
        let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) else { return };
        if draft.item.assignments.is_empty() && draft.item.coloring == ColoringMethod::Unique {
            let (unique, ranges) = starting_tables(values, numeric);
            draft.item.assignments = unique;
            if draft.item.other_assignments.is_empty() {
                draft.item.other_assignments = ranges;
            }
        }
    }

    /// The item reads `field`, a label in braces or an expression.
    pub(super) fn set_field(&mut self, field: String) {
        if field != self.field {
            self.field = field;
            self.field_changed();
        }
    }

    /// The field changed: the rows of Color by Value are the values of the field, so they are made again.
    fn field_changed(&mut self) {
        if let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) {
            draft.item.coloring = ColoringMethod::Unique;
            draft.item.assignments.clear();
            draft.item.other_assignments.clear();
        }
        self.row = None;
        self.error = None;
        self.fill_colours();
    }

    pub(super) fn set_kind(&mut self, kind: ItemType) {
        self.commit_editing();
        self.kind = kind;
        self.row = None;
        self.error = None;
    }

    pub(super) fn set_style(&mut self, style: &str) {
        self.commit_editing();
        let kind = self.kind;
        if let Some(item) = self.item_mut() {
            item.details = details_for(kind, &item.style, style, &item.details);
            // Rules left as the set before started them give way to those of the new one.
            if kind == ItemType::IconSet && item.rules == initial_rules(&item.style) {
                item.rules = initial_rules(style);
            }
            item.style = style.to_owned();
        }
        self.error = None;
    }

    pub(super) fn set_method(&mut self, method: ColoringMethod) {
        let values = self.page_field().map(|f| f.values.clone()).unwrap_or_default();
        let Some(draft) = self.drafts.get_mut(place_of(ItemType::ColorByValue)) else { return };
        if draft.item.coloring == method {
            return;
        }
        // The rows of the method left are kept as the item's other table, and the rows of the one chosen come back from it.
        std::mem::swap(&mut draft.item.assignments, &mut draft.item.other_assignments);
        draft.item.coloring = method;
        if draft.item.assignments.is_empty() {
            draft.item.assignments = match method {
                ColoringMethod::Range => range_rows(&values),
                ColoringMethod::Unique => unique_rows(values),
            };
        }
        self.row = None;
        self.error = None;
    }

    /// Insert: a blank row after the row last used, or at the end.
    pub(super) fn insert_row(&mut self) {
        let after = self.row;
        let Some(item) = self.item_mut() else { return };
        let len = item.assignments.len();
        if len >= MAX_ASSIGNMENTS {
            return;
        }
        // With no row used the new row goes after the first (three Inserts after the editor opened put three rows between the first two); the new row becomes the active one.
        let at = after.map_or(1.min(len), |r| r.saturating_add(1).min(len));
        // A new value takes the next colour of the generator; a new range is 0 to 0 with no colour, which shows white as the fifth row (Insert added 0, 0 and 255, 255, 255 at the bottom).
        let row = match item.coloring {
            ColoringMethod::Unique => new_row(Matches::Value(String::new()), len),
            ColoringMethod::Range => new_row(Matches::Range { from: "0".to_owned(), to: "0".to_owned() }, len),
        };
        item.assignments.insert(at, row);
        self.row = Some(at);
        self.error = None;
    }

    /// Delete: the row last used goes.
    pub(super) fn delete_row(&mut self) {
        let Some(at) = self.row else { return };
        if let Some(item) = self.item_mut()
            && at < item.assignments.len()
        {
            item.assignments.remove(at);
            self.row = None;
            self.error = None;
        }
    }

    pub(super) fn rule_mut(&mut self, rule: usize) -> Option<&mut Rule> {
        self.item_mut()?.rules.get_mut(rule)
    }

    /// The operand `which` (0 or 1) of rule `rule`.
    pub(super) fn operand_mut(&mut self, rule: usize, which: usize) -> Option<&mut Option<Operand>> {
        let rule = self.rule_mut(rule)?;
        Some(if which == 0 { &mut rule.first } else { &mut rule.second })
    }

    pub(super) fn operand(&self, rule: usize, which: usize) -> Option<&Operand> {
        let rule = self.draft()?.item.rules.get(rule)?;
        if which == 0 { rule.first.as_ref() } else { rule.second.as_ref() }
    }

    /// Keeps what was typed: an operand left blank is none.
    pub(super) fn commit_editing(&mut self) {
        if let Some(Editing::Operand { rule, which, .. }) = self.editing.take()
            && let Some(operand) = self.operand_mut(rule, which)
            && operand.as_ref().is_some_and(|o| o.text.trim().is_empty())
        {
            *operand = None;
        }
    }

    /// Escape: what was there before comes back.
    pub(super) fn cancel_editing(&mut self) {
        match self.editing.take() {
            Some(Editing::Detail { at, before }) => {
                if let Some(detail) = self.item_mut().and_then(|i| i.details.get_mut(at)) {
                    detail.1 = before;
                }
            }
            Some(Editing::Operand { rule, which, before }) => {
                if let Some(operand) = self.operand_mut(rule, which) {
                    *operand = before;
                }
            }
            Some(Editing::OperandField { .. } | Editing::Date { .. }) | None => {}
        }
    }

    /// The route a person chose in a Value list.
    pub(super) fn take_route(&mut self, rule: usize, which: usize, route: Route) {
        self.commit_editing();
        let before = self.operand(rule, which).cloned();
        match route {
            Route::Keep => {}
            Route::Value | Route::Expression => {
                let kind = if route == Route::Value { OperandKind::Value } else { OperandKind::Expression };
                let text = before.as_ref().filter(|o| o.kind == kind).map(|o| o.text.clone()).unwrap_or_default();
                if let Some(operand) = self.operand_mut(rule, which) {
                    *operand = Some(Operand { kind, text });
                }
                self.editing = Some(Editing::Operand { rule, which, before });
                self.focus = true;
            }
            Route::Date => {
                let held = before.filter(|o| o.kind == OperandKind::Date).and_then(|o| Date::strptime("%Y-%m-%d", &o.text).ok());
                self.editing = Some(Editing::Date { rule, which, month: held.unwrap_or(self.today).first_of_month() });
            }
            Route::Field => self.editing = Some(Editing::OperandField { rule, which }),
        }
        self.error = None;
    }
}

/// The details the style `style` starts with, in place of those of the style `before`: a value `old` holds that is not the default of `before` carries over to a detail of the same name.
fn details_for(kind: ItemType, before: &str, style: &str, old: &[(String, String)]) -> Vec<(String, String)> {
    let defaults = default_details(kind, before);
    default_details(kind, style)
        .iter()
        .map(|(name, value)| {
            let changed = |(n, v): &&(String, String)| n == name && !defaults.iter().any(|(d, was)| d == n && was == v);
            let kept = old.iter().find(changed).map(|(_, v)| v.clone());
            ((*name).to_owned(), kept.unwrap_or_else(|| (*value).to_owned()))
        })
        .collect()
}

/// A new Icon Set item as the dialog offers it: at its own position, Right and Top, with Use default position clear, and the rules its set starts with, each equals with no operand.
fn offered_icon_set(field: &str, tag: &str) -> Item {
    let mut item = Item::new(ItemType::IconSet, field);
    item.use_default_position = false;
    item.position = Position { horizontal: Horizontal::Right, vertical: Vertical::Top };
    tag.clone_into(&mut item.tag);
    item
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/graphic_item/data_graphic_item_dialog/tests.rs"]
mod tests;
