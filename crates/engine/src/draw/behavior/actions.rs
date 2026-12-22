//! A shape's shortcut menu: the rows of its `Actions` section as a menu shows them, and which of them DiaCraft runs (ours).
//!
//! **No formula of a menu row is worked out to build the menu, and no code of a file is run.** An item runs a behaviour that its built-in master declares (`own`) when the
//! row holds no formula or the one the declaration gives. Any other item runs when its `Action` formula sets cells, or is the one call `DOCMD(<id>)` with a number that
//! [`Effect::of_command_id`] has a command of ours for (`formula` walks it; `set_cells` runs it when the item is chosen). Every other item is listed and refused in words.
//!
//! **The menu** ([`menu`]). A row that is `Invisible` or has no text is left out. The rows go by `SortKey` (numbers first, compared as numbers, then text in any letter case, empty read as 0,
//! equal keys in row order). A row with `FlyoutChild` stands in the submenu of the nearest row above it that has none, and is left out with it (`tree`). The items whose text starts with a
//! percent sign are last on the menu or in their submenu (`label` reads the marks). At most [`MAX_ACTIONS`] rows are read: a shape with more is refused in words.

pub(crate) mod apply;
mod formula;
mod item;
mod label;
mod own;
mod reason;
pub(crate) mod set_cells;

#[cfg(any(test, feature = "test-support"))]
pub use crate::test_support::actions as testing;
pub use item::Item;
pub use label::AccessKey;
pub use own::{Behaviour, Bound, Dialog, Handler, Literal, Local, MAX_STEP, Maker, RowBehaviour, drop_dialog, own_dialog_names, row_dialog};
pub use reason::Reason;

use diacraft_doc::{Document, FormulaSlot, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_formula::Formula;
use diacraft_sort::SharedSort as _;

use crate::draw::worked::{RowView, Worked};
use crate::draw::{Problem, require_shape};
pub(crate) use own::{declared_rows_of, row_of};

/// The most `Actions` rows a shape's menu is read from.
pub const MAX_ACTIONS: usize = 256;
/// The most characters of a row's menu text.
const MAX_TEXT_CHARS: usize = 256;
/// The most bytes of an `Action` formula that is held against the one a declaration gives.
const MAX_DECLARED_BYTES: usize = 256;
/// The most parts of formulas one menu looks at. The parser's own limit for one formula is an eighth of it; the menu of a file made to be slow ends here.
const MAX_MENU_NODES: usize = 1 << 20;

/// What a menu item does, of the things DiaCraft has a command for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// The formula's `SETF` calls write cells of the drawing.
    SetCells,
    /// The Shape Data window (`DOCMD(1312)`). It writes nothing: the window opens it.
    ShapeData,
    FlipVertical,
    FlipHorizontal,
    BringForward,
    BringToFront,
    SendBackward,
    SendToBack,
}

/// A sort key as it is ordered: numbers first by their value (an empty key is 0), then text in any letter case.
#[derive(Clone, Debug)]
enum Key {
    Number(f64),
    Text(String),
}

/// A row as the menu is made from it.
struct Row {
    /// The row is `Invisible`, or has no text: no menu shows it.
    hidden: bool,
    /// The row stands in the submenu of the nearest row above it that does not.
    flyout: bool,
    /// The row's own cell that keeps it from being chosen, whatever its formula.
    held: Option<Reason>,
    key: Key,
    item: Item,
    /// The rows of its submenu, once they are grouped.
    under: Vec<Row>,
}

impl Effect {
    /// The effect of the application command `id`, for the ids name that DiaCraft has a command for.
    pub fn of_command_id(id: u32) -> Option<Effect> {
        Some(match id {
            1045 => Effect::BringForward,
            1046 => Effect::BringToFront,
            1047 => Effect::SendBackward,
            1048 => Effect::SendToBack,
            1057 => Effect::FlipVertical,
            1058 => Effect::FlipHorizontal,
            1312 => Effect::ShapeData,
            _ => return None,
        })
    }

    /// The word a command answers.
    pub fn word(self) -> &'static str {
        match self {
            Effect::SetCells => "set_cells",
            Effect::ShapeData => "shape_data",
            Effect::FlipVertical => "flip_vertical",
            Effect::FlipHorizontal => "flip_horizontal",
            Effect::BringForward => "bring_forward",
            Effect::BringToFront => "bring_to_front",
            Effect::SendBackward => "send_backward",
            Effect::SendToBack => "send_to_back",
        }
    }
}

/// Whether the formula of a row is the one a declaration gives: as written, without the white space at its ends and one leading `=`.
fn same_formula(declared: &str, held: &str) -> bool {
    let plain = |text: &'_ str| {
        let text = text.trim();
        text.strip_prefix('=').unwrap_or(text).trim().to_owned()
    };
    declared.len() <= MAX_DECLARED_BYTES && held.len() <= MAX_DECLARED_BYTES && plain(declared) == plain(held)
}

fn cut(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

fn truth(row: &RowView<'_, '_>, name: &str) -> bool {
    row.number(name).is_some_and(|n| n != 0.0) || row.text(name).is_some_and(|t| t.trim().eq_ignore_ascii_case("true"))
}

fn order(a: &Key, b: &Key) -> std::cmp::Ordering {
    match (a, b) {
        (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
        (Key::Number(_), Key::Text(_)) => std::cmp::Ordering::Less,
        (Key::Text(_), Key::Number(_)) => std::cmp::Ordering::Greater,
        (Key::Text(a), Key::Text(b)) => a.cmp(b),
    }
}

fn sort_key(text: &str) -> Key {
    let t = text.trim();
    if t.is_empty() {
        return Key::Number(0.0);
    }
    t.parse::<f64>().ok().filter(|n| n.is_finite()).map_or_else(|| Key::Text(cut(t).to_lowercase()), Key::Number)
}

/// What an item with the formula `formula` does, or why it cannot be chosen, where no declaration is the row's.
fn asked(formula: Option<&Formula>, held: Option<Reason>, nodes: &mut usize) -> (Option<Effect>, Option<Reason>) {
    let Some(formula) = formula else { return (None, Some(Reason::NoCommand)) };
    match formula::runs(formula, nodes) {
        Ok(runs) => (Some(runs.effect()), held),
        Err(reason) => (None, Some(held.unwrap_or(reason))),
    }
}

/// Every row of the menu of shape `id` of `page`, hidden rows too, in row order.
fn rows(doc: &Document, page: u32, id: u32) -> Result<Vec<Row>, Problem> {
    let at = require_shape(doc, page, id)?;
    let section = SectionKey::new("Actions", None);
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let found = match res.effective_rows_within(&sheet, &section, MAX_ACTIONS) {
        None => return Ok(Vec::new()),
        Some(Err(n)) => return Err(Problem::failed(format!("the shape's Actions section has {n} rows, and at most {MAX_ACTIONS} are read"))),
        Some(Ok(rows)) => rows,
    };
    let worked = Worked::new(doc);
    let declared = own::declared_rows_of(doc, page, id);
    let mut nodes = MAX_MENU_NODES;
    let mut out = Vec::with_capacity(found.len());
    for effective in &found {
        let RowKey::Name(name) = &effective.key else { continue };
        let row = worked.row(&sheet, &section, effective);
        let menu = cut(&row.text("Menu").unwrap_or_default());
        // The formula where the sheet finds it, as it is written; `No Formula` and a constant of 0 are no command (the default does nothing).
        let formula = match row.found("Action").and_then(|r| r.formula.cell).map(|c| &c.formula) {
            Some(FormulaSlot::Local(formula)) => Some(&**formula).filter(|f| !matches!(f.source.trim(), "" | "0")),
            _ => None,
        };
        // The declaration is the row's where the row holds no formula of its own, or the very one the declaration gives.
        let mine = own::row_of(&declared, name)
            .filter(|d| formula.is_none_or(|held| d.formula.is_some_and(|given| same_formula(given, held.source.trim()))));
        let held =
            [("Disabled", Reason::Disabled), ("ReadOnly", Reason::ReadOnly)].into_iter().find(|(cell, _)| truth(&row, cell)).map(|(_, why)| why);
        let (effect, why) = if mine.is_some() { (None, held) } else { asked(formula, held, &mut nodes) };
        let marked = label::read(&menu);
        let item = Item {
            row: name.to_string(),
            at_bottom: marked.at_bottom,
            label: marked.label,
            access: marked.access,
            // A choice whose row holds no `Checked` cell is checked while its cell holds its value.
            checked: match mine.map(|d| d.behaviour) {
                Some(Behaviour::Choose { cell, value })
                    if !row.found("Checked").is_some_and(|c| c.value.cell.is_some() || c.formula.cell.is_some()) =>
                {
                    apply::holds(doc, page, id, cell, value)?
                }
                _ => truth(&row, "Checked"),
            },
            begins_group: marked.separator || truth(&row, "BeginGroup"),
            effect,
            own: mine.map(|d| d.behaviour.word()),
            why,
            menu,
            submenu: Vec::new(),
        };
        let key = sort_key(&row.text("SortKey").unwrap_or_default());
        let hidden = truth(&row, "Invisible") || item.label.is_empty();
        out.push(Row { hidden, flyout: truth(&row, "FlyoutChild"), held, key, item, under: Vec::new() });
    }
    Ok(out)
}

/// **The menu tree**. Which of the two steps comes first is decided here alone, and each works in either place: the rows go in the order of their sort keys, then
/// those of a submenu under the nearest row above them, in that order, that is in none.
fn tree(mut rows: Vec<Row>) -> Vec<Item> {
    sort(&mut rows);
    rows = grouped(rows);
    shown(rows)
}

/// Puts `rows` in the order of their sort keys, equal keys in the order they came in, and the rows under each of them likewise.
fn sort(rows: &mut [Row]) {
    for row in &mut *rows {
        row.under.shared_sort_by(|a, b| order(&a.key, &b.key));
    }
    rows.shared_sort_by(|a, b| order(&a.key, &b.key));
}

/// Puts each row of a submenu under the nearest row above it that is in none. A row with no such row above it stays on the menu.
fn grouped(rows: Vec<Row>) -> Vec<Row> {
    let mut tops: Vec<Row> = Vec::new();
    for row in rows {
        match tops.last_mut().filter(|top| row.flyout && !top.flyout) {
            Some(top) => top.under.push(row),
            None => tops.push(row),
        }
    }
    tops
}

/// The items of `rows`: a hidden row is left out with the rows under it, and those that stand at the bottom come last.
fn shown(rows: Vec<Row>) -> Vec<Item> {
    let (bottom, rest): (Vec<Row>, Vec<Row>) = rows.into_iter().filter(|row| !row.hidden).partition(|row| row.item.at_bottom);
    rest.into_iter().chain(bottom).map(|row| with_submenu(row.item, row.held, shown(row.under))).collect()
}

/// `item` with the submenu `children`. An item with one runs nothing itself, so only its own cells keep it from opening (`held`), and then nothing inside can be chosen either.
fn with_submenu(mut item: Item, held: Option<Reason>, mut children: Vec<Item>) -> Item {
    if children.is_empty() {
        return item;
    }
    if held.is_some() {
        for child in &mut children {
            child.why = held;
        }
    }
    item.effect = None;
    item.own = None;
    item.why = held;
    item.submenu = children;
    item
}

/// The menu of shape `id` on `page`, in the order it shows, each item with those of its submenu.
pub fn menu(doc: &Document, page: u32, id: u32) -> Result<Vec<Item>, Problem> {
    Ok(tree(rows(doc, page, id)?))
}

/// The item of the menu that names the row `row` (in any letter case), in a submenu or not: refused in words when the shape has no such row or the row is not on the menu.
pub fn item(doc: &Document, page: u32, id: u32, row: &str) -> Result<Item, Problem> {
    let rows = rows(doc, page, id)?;
    let known = rows.iter().any(|r| r.item.row.eq_ignore_ascii_case(row));
    for mut top in tree(rows) {
        if top.row.eq_ignore_ascii_case(row) {
            return Ok(top);
        }
        if let Some(at) = top.submenu.iter().position(|child| child.row.eq_ignore_ascii_case(row)) {
            return Ok(top.submenu.swap_remove(at));
        }
    }
    let row = crate::error::shown(row);
    Err(Problem::bad(if known {
        format!("the row `{row}` is not on the shape's menu")
    } else {
        format!("shape {id} has no menu row `{row}` (see shape.actions)")
    }))
}

/// The declared row through which the shape's size goes back to the default one, and the declared rows of its menu, for the command that asks for it directly: refused in words for a shape whose
/// built-in master declares no such effect, and where the shape holds the row disabled, read only or with a formula that is not the declared one. A hidden row refuses nothing.
pub(crate) fn restoring_row(doc: &Document, page: u32, id: u32) -> Result<(&'static str, Vec<RowBehaviour>), Problem> {
    require_shape(doc, page, id)?;
    let declared = own::declared_rows_of(doc, page, id);
    let row = declared
        .iter()
        .find(|d| matches!(d.behaviour, Behaviour::RestoreDefaultSize))
        .ok_or_else(|| Problem::failed(format!("shape {id} has no default size of its stencil to go back to")))?
        .row;
    // The row as the sheet holds it, hidden or not: its own state is not overridden.
    if let Some(item) = rows(doc, page, id)?.into_iter().map(|r| r.item).find(|item| item.row.eq_ignore_ascii_case(row)) {
        let why = match (&item.why, item.own) {
            (Some(why), _) => Some(why.words()),
            (None, None) => Some("the row holds a command of its own".to_owned()),
            (None, Some(_)) => None,
        };
        if let Some(why) = why {
            return Err(Problem::failed(format!("Set to Default Size cannot be chosen: {why}")));
        }
    }
    Ok((row, declared))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/catalog_tests.rs"]
mod catalog_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/contract_tests.rs"]
mod contract_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/effect_tests.rs"]
mod effect_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/scale_tests.rs"]
mod scale_tests;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/behavior/actions/tests.rs"]
mod tests;
