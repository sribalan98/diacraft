//! Rows and sections from the window: the Sections, Rows and Editing
//! groups of the ShapeSheet Design tab and the items of the sheet's right-click menu.
//!
//! Each control sends one of the engine's row and section commands, one undo step each, and a refusal is said in words in the footer
//! and `sheet.last`. What the window knows before it asks greys a control with the engine's own words
//! (`diacraft_engine::draw::sheet_rows::rows_refusal` and `section_refusal`, among them); what it cannot know the engine
//! refuses. What each control does (Insert Row before or after; Delete Row; Insert and Delete Section; Shape Data, Link
//! and Shape Action) is "Rows and sections in the window" and `window.sheetInsertRow` to `window.sheetAddRow` in `docs/commands/sheet.md`.
//! What a control may do is a [`Facts`] of the selection, worked out once for each drawing generation, revision, arrangement and
//! selection in `sheet_prepare`, so that a frame asks no engine and reads no cell.

mod add;
mod facts;

pub(crate) use add::Add;
pub(crate) use facts::Facts;

use diacraft_engine::Result;
use diacraft_engine::doc::{Document, RowKey, SheetKind, ix_to_row_number, row_number_to_ix};
use diacraft_engine::draw::sheet_rows::{rows_refusal, section_refusal};
use diacraft_engine::sheetview::SectionInfo;
use serde_json::{Map, Value, json};

use super::edit::{Then, refusal_words};
use super::view::{Sel, View};
use super::{Last, bad, place_params, word};
use crate::app::DiacraftApp;

/// What a control of the Sections, Rows and Editing groups does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Op {
    InsertRow,
    DeleteRow,
    InsertSection,
    DeleteSection,
    EditFormula,
    Add(Add),
}

/// The section the selection is in, with what the controls need of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SectionFact {
    /// How the outline names it (`Scratch`, `Geometry2`, `Shape Transform`) and what the window titles it.
    pub name: String,
    pub label: String,
    /// A section of rows (a table), not a display group.
    pub rows: bool,
    pub geometry: bool,
    pub can_add_rows: bool,
    pub can_delete: bool,
    /// Why rows cannot be added or deleted, when they cannot (the engine's words).
    pub rows_words: String,
    /// Why the section cannot be deleted, when it cannot (the engine's words).
    pub section_words: String,
    /// The type of the one row that holds the Geometry section alone (`Ellipse`, `InfiniteLine`).
    pub alone: Option<String>,
}

impl DiacraftApp {
    /// Whether `op` can be done now on the sheet on top, or why not: no sheet, a sheet that is gone, or what the selection says.
    pub(crate) fn sheet_op_verdict(&self, op: Op) -> std::result::Result<(), String> {
        let sheet = &self.ui.sheet;
        let Some(tab) = sheet.tabs.get(sheet.active) else { return Err("no ShapeSheet is open".to_owned()) };
        if tab.view.as_ref().is_none_or(View::is_gone) {
            return Err("the sheet is not in the drawing".to_owned());
        }
        match &tab.facts {
            Some((_, facts)) => facts.verdict(op),
            None => Facts::default().verdict(op),
        }
    }

    /// Whether the selection is in a Geometry section: only there does the menu offer Insert Row After.
    pub(crate) fn sheet_in_geometry(&self) -> bool {
        let tab = self.ui.sheet.tabs.get(self.ui.sheet.active);
        tab.and_then(|t| t.facts.as_ref()).and_then(|(_, f)| f.section.as_ref()).is_some_and(|s| s.geometry)
    }

    /// What a window command of the three groups can do now (the registry's `enabled`): the verdict of the control that runs it, and for Shape Data, Link and Shape Action, which share
    /// `window.sheetAddRow` and are told apart by their section, that a sheet is open.
    pub(crate) fn sheet_command_verdict(&self, id: &str) -> std::result::Result<(), String> {
        self.sheet_ctl_verdict(Some(id), "").unwrap_or_else(|| self.sheet_acts_verdict())
    }

    /// What a ribbon control that names one of the row and section commands can do now: `None` for any other control.
    pub(crate) fn sheet_ctl_verdict(&self, command: Option<&str>, args: &str) -> Option<std::result::Result<(), String>> {
        let op = match command? {
            "window.sheetInsertRow" => Op::InsertRow,
            "window.sheetDeleteRow" => Op::DeleteRow,
            "window.sheetInsertSection" => Op::InsertSection,
            "window.sheetDeleteSection" => Op::DeleteSection,
            "window.sheetEditFormula" => Op::EditFormula,
            "window.sheetAddRow" => Op::Add(Add::from_args(args)?),
            _ => return None,
        };
        Some(self.sheet_op_verdict(op))
    }

    /// The window state's account of what each control of the three groups can do.
    pub(crate) fn sheet_ops_json(&self) -> Value {
        let ops = [
            ("insertRow", Op::InsertRow),
            ("deleteRow", Op::DeleteRow),
            ("insertSection", Op::InsertSection),
            ("deleteSection", Op::DeleteSection),
            ("editFormula", Op::EditFormula),
            ("shapeData", Op::Add(Add::Data)),
            ("link", Op::Add(Add::Link)),
            ("shapeAction", Op::Add(Add::Action)),
        ];
        let mut out = Map::new();
        for (name, op) in ops {
            out.insert(name.to_owned(), verdict_json(&self.sheet_op_verdict(op)));
        }
        Value::Object(out)
    }

    /// Makes the sheet on top ready and checks `op` for it. → the sheet and what the selection is, or the refusal in words.
    pub(crate) fn sheet_ready(&mut self, id: &str, op: Op) -> Result<(super::Place, Facts)> {
        self.sheet_prepare();
        // A text being typed is committed first, as a press on another cell commits it; one the engine refuses stays in the editor and stops the command.
        if op != Op::EditFormula && self.sheet_editing() {
            if !self.sheet_commit_edit(Then::Stay) {
                return Err(bad(id, "the text being edited was refused: correct it, or cancel the edit, first"));
            }
            self.sheet_prepare();
        }
        self.sheet_op_verdict(op).map_err(|words| bad(id, words))?;
        let tab = self.ui.sheet.tabs.get(self.ui.sheet.active).ok_or_else(|| bad(id, "no ShapeSheet is open"))?;
        Ok((tab.place.clone(), tab.facts.as_ref().map(|(_, f)| f.clone()).unwrap_or_default()))
    }

    /// Runs one of the engine's row or section commands. A refusal is kept for the window state's `sheet.last` and said in the footer, and is handed back as it is.
    pub(crate) fn sheet_run(&mut self, command: &str, params: &Value) -> Result<Value> {
        match self.execute(command, params) {
            Ok(answer) => {
                self.ui.sheet.last = Some(Last::Done(answer.clone()));
                Ok(answer)
            }
            Err(error) => {
                let words = refusal_words(&error);
                self.ui.sheet.last = Some(Last::Refused(words.clone()));
                self.sheet_say(words);
                Err(error)
            }
        }
    }

    /// Selects `sel` in the tab on top (its section is shown and opened) and says `words` in the footer for as long as the selection stays there. `None` leaves nothing selected.
    pub(crate) fn sheet_show(&mut self, sel: Option<Sel>, words: String) {
        let Some(tab) = self.ui.sheet.tabs.get_mut(self.ui.sheet.active) else { return };
        tab.selected = sel;
        if let Some(sel) = &tab.selected {
            // A section Show Sections hides or a fold closes is shown again: what was added or selected is to be seen.
            let (hidden, folded) = (tab.hidden.remove(sel.section()), tab.collapsed.remove(sel.section()));
            if hidden || folded {
                tab.arrange_version += 1;
            }
            tab.ensure_visible = true;
        }
        tab.edit = None;
        tab.note = Some((tab.selected.clone(), words));
    }

    /// The selection after a delete: the row now at `at` in the section `name` (the last when there are fewer), else the section's header, else nothing.
    fn sheet_row_near(&mut self, name: &str, at: usize) -> Option<Sel> {
        self.sheet_prepare();
        let tab = self.ui.sheet.tabs.get(self.ui.sheet.active)?;
        let info = tab.view.as_ref()?.base().sections.iter().find(|s| s.name == name)?;
        Some(match info.rows.get(at).or_else(|| info.rows.last()) {
            Some(row) => Sel::Row { section: info.name.clone(), row: row.clone() },
            None => Sel::Header { section: info.name.clone() },
        })
    }

    /// `window.sheetInsertRow`: a row after the selected one (`at: after`, the ribbon's), or before it (`at: before`, the menu's Insert Row).
    pub(crate) fn sheet_insert_row_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        let at = match word(id, p, "at")? {
            None | Some("after") => "after",
            Some("before") => "before",
            Some(_) => return Err(bad(id, "`at` must be after or before")),
        };
        let (place, facts) = self.sheet_ready(id, Op::InsertRow)?;
        let section = facts.section.ok_or_else(|| bad(id, "no section is selected"))?;
        let mut params = place_params(&place);
        if let Some(map) = params.as_object_mut() {
            map.insert("section".to_owned(), json!(section.name));
            if let Some(row) = &facts.row {
                map.insert(at.to_owned(), row_ref(section.geometry, row));
            }
        }
        let answer = self.sheet_run("sheet.add_row", &params)?;
        let label = answer.get("label").and_then(Value::as_str).unwrap_or("").to_owned();
        let words = format!("Inserted row {label} of {}.{}", section.label, renumber_words(&answer));
        self.sheet_show(new_row_of(&answer), words);
        Ok(())
    }

    /// `window.sheetDeleteRow`: the selected row goes.
    pub(crate) fn sheet_delete_row_command(&mut self, id: &str) -> Result<()> {
        let (place, facts) = self.sheet_ready(id, Op::DeleteRow)?;
        let (Some(section), Some(row)) = (facts.section, facts.row) else { return Err(bad(id, "no row is selected")) };
        let position = self
            .ui
            .sheet
            .tabs
            .get(self.ui.sheet.active)
            .and_then(|t| t.view.as_ref())
            .and_then(|v| v.base().sections.iter().find(|s| s.name == section.name))
            .and_then(|info| info.rows.iter().position(|r| *r == row))
            .unwrap_or(0);
        let mut params = place_params(&place);
        if let Some(map) = params.as_object_mut() {
            map.insert("section".to_owned(), json!(section.name));
            map.insert("row".to_owned(), row_ref(section.geometry, &row));
        }
        let answer = self.sheet_run("sheet.delete_row", &params)?;
        let label = answer.get("label").and_then(Value::as_str).unwrap_or("").to_owned();
        let mut words = format!("Deleted row {label} of {}.{}", section.label, renumber_words(&answer));
        if answer.get("how").and_then(Value::as_str) == Some("marked") {
            words.push_str(" A master or a style gives it, so the sheet now marks it deleted.");
        }
        let near = self.sheet_row_near(&section.name, position);
        self.sheet_show(near, words);
        Ok(())
    }

    /// `window.sheetDeleteSection`: the section of the selected cell goes.
    pub(crate) fn sheet_delete_section_command(&mut self, id: &str) -> Result<()> {
        let (place, facts) = self.sheet_ready(id, Op::DeleteSection)?;
        let section = facts.section.ok_or_else(|| bad(id, "no section is selected"))?;
        let mut params = place_params(&place);
        if let Some(map) = params.as_object_mut() {
            map.insert("section".to_owned(), json!(section.name));
        }
        self.sheet_run("sheet.delete_section", &params)?;
        self.sheet_show(None, format!("Deleted {}.", section.label));
        Ok(())
    }

    /// `window.sheetAddRow`: the Editing group's Shape Data, Link and Shape Action: a row at the end of the section, which is made first, with its one row, when the sheet has none.
    pub(crate) fn sheet_add_row_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        let text = word(id, p, "section")?.ok_or_else(|| bad(id, "missing `section`"))?;
        let add = Add::from_word(text).ok_or_else(|| bad(id, "`section` must be Prop, Hyperlink or Actions"))?;
        let (place, _) = self.sheet_ready(id, Op::Add(add))?;
        let has =
            self.ui.sheet.tabs.get(self.ui.sheet.active).and_then(|t| t.view.as_ref()).is_some_and(|v| v.base().section(add.section()).is_some());
        let mut params = place_params(&place);
        if let Some(map) = params.as_object_mut() {
            map.insert("section".to_owned(), json!(add.section()));
        }
        let (command, verb) = if has { ("sheet.add_row", "Inserted row") } else { ("sheet.add_section", "Inserted section with row") };
        let answer = self.sheet_run(command, &params)?;
        let first = answer
            .get("label")
            .or_else(|| answer.get("rows").and_then(Value::as_array).and_then(|r| r.first()))
            .map_or_else(String::new, |l| l.as_str().map_or_else(|| l.to_string(), str::to_owned));
        let words = format!("{verb} {first} of {}.{}", add.label(), renumber_words(&answer));
        self.sheet_show(new_row_of(&answer), words);
        Ok(())
    }
}

fn section_fact(view: &View, doc: &Document, kind: SheetKind, info: &SectionInfo) -> SectionFact {
    let geometry = info.key.as_ref().is_some_and(|k| k.name.as_str() == "Geometry");
    let rows_words = if info.can_add_rows {
        String::new()
    } else {
        info.display.map_or_else(|| format!("{} rows cannot be added or deleted here", info.label), rows_refusal)
    };
    let section_words = if info.can_delete {
        String::new()
    } else {
        info.display.and_then(|d| section_refusal(d, kind)).unwrap_or_else(|| format!("{} has nothing to delete here", info.label))
    };
    // A section that holds an Ellipse or an Infinite Line row holds it alone: the one row's type says it.
    let alone = (geometry && info.rows_total == 1)
        .then(|| view.row_type_of(doc, info, 0))
        .flatten()
        .filter(|t| matches!(t.as_str(), "Ellipse" | "InfiniteLine"));
    SectionFact {
        name: info.name.clone(),
        label: info.label.clone(),
        rows: info.key.is_some(),
        geometry,
        can_add_rows: info.can_add_rows,
        can_delete: info.can_delete,
        rows_words,
        section_words,
        alone,
    }
}

/// What the selection `sel` of `view` is, for the controls.
pub(crate) fn facts_of(view: &View, doc: &Document, kind: SheetKind, sel: Option<&Sel>) -> Facts {
    let Some(sel) = sel else { return Facts::default() };
    let row = match sel {
        Sel::Row { row, .. } | Sel::Cell { row: Some(row), .. } => Some(row.clone()),
        _ => None,
    };
    let section = view.base().sections.iter().find(|s| s.name == sel.section()).map(|info| section_fact(view, doc, kind, info));
    Facts { section, row, cell: matches!(sel, Sel::Cell { .. }) }
}

/// The reference spelling of a row, as the engine's `after`, `before` and `row` take it: a name, or the number a reference gives it.
fn row_ref(geometry: bool, row: &RowKey) -> Value {
    match row {
        RowKey::Name(name) => json!(name.as_ref()),
        RowKey::Ix(ix) => ix_to_row_number(geometry, *ix).map_or(Value::Null, |n| json!(n)),
    }
}

/// The key of the row an answer names: a name, or the number a reference gives it.
fn row_key_of(value: &Value, geometry: bool) -> Option<RowKey> {
    match value {
        Value::String(name) => Some(RowKey::name(name)),
        Value::Number(n) => Some(RowKey::Ix(row_number_to_ix(geometry, u32::try_from(n.as_u64()?).ok()?)?)),
        _ => None,
    }
}

/// The row a `sheet.add_row` or `sheet.add_section` answer made, as a selection: the row, else the first row of the new section.
fn new_row_of(answer: &Value) -> Option<Sel> {
    let section = answer.get("section")?.as_str()?;
    let geometry = section.starts_with("Geometry");
    let row = answer.get("row").or_else(|| answer.get("rows").and_then(Value::as_array).and_then(|rows| rows.first()))?;
    Some(Sel::Row { section: section.to_owned(), row: row_key_of(row, geometry)? })
}

/// `n` and its noun, in the plural unless it is one.
fn counted(n: u64, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

/// What the footer says about the rows an insert or a delete numbered again, and the rows an instance took as its own first.
fn renumber_words(answer: &Value) -> String {
    let n = |path: &[&str]| -> u64 {
        let mut at = answer.get("renumbered");
        for key in path {
            at = at.and_then(|v| v.get(*key));
        }
        at.and_then(Value::as_u64).unwrap_or(0)
    };
    let (rows, formulas, copied) = (n(&["rows"]), n(&["formulas"]), n(&["copied", "rows"]));
    let mut out = String::new();
    let moved = format!(" {} after it {} numbered again", counted(rows, "row"), if rows == 1 { "was" } else { "were" });
    if rows > 0 && formulas > 0 {
        let follow = if formulas == 1 { "formula follows" } else { "formulas follow" };
        out.push_str(&format!("{moved}, and {formulas} {follow} the rows that moved."));
    } else if rows > 0 {
        out.push_str(&format!("{moved}."));
    }
    if copied > 0 {
        out.push_str(&format!(" The sheet took its own copy of the {} it inherits first.", counted(copied, "row")));
    }
    if let Some(note) = answer.get("note").and_then(Value::as_str) {
        out.push(' ');
        out.push_str(note);
    }
    out
}

/// What the Ops are in the window state: `{ok, reason}` for each.
pub(crate) fn verdict_json(verdict: &std::result::Result<(), String>) -> Value {
    match verdict {
        Ok(()) => json!({"ok": true, "reason": Value::Null}),
        Err(reason) => json!({"ok": false, "reason": reason}),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/sheet/rows/tests.rs"]
mod tests;
