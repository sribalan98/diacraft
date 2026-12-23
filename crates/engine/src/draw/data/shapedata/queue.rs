//! What a call writes: the cell writes, the units to put on the `Value` cells after, and how many values are written.

use diacraft_calc::SetatrefTarget;
use diacraft_doc::{Cell, CellEdit, CellWrite, SheetRef, Value, WriteOrigin};

use super::{Field, Final, Kind, Stored, Write, cell_write};

#[derive(Default)]
pub(super) struct Queue {
    pub(super) writes: Vec<Write>,
    pub(super) unit_patches: Vec<(String, Option<String>)>,
    pub(super) values: usize,
}

impl Queue {
    /// The cells of a new row.
    pub(super) fn made(&mut self, sheet: &SheetRef, f: &Final) {
        let (field, row) = (&f.field, f.field.row.as_str());
        let text_cell = |s: &str| Cell::constant(Value::from_text(s));
        let value = f.value.clone().unwrap_or_else(|| Stored::clear(field.kind));
        let mut value_cell = text_cell(&value.v);
        if let Some(u) = &value.u {
            value_cell = value_cell.with_unit(u);
        }
        let mut put = |cell: &str, c: Cell, origin: WriteOrigin| self.writes.push(cell_write(sheet, row, cell, CellEdit::Cell(c), origin));
        put("Value", value_cell, WriteOrigin::AutomationForce);
        put("Label", text_cell(&field.label), WriteOrigin::Drawing);
        put("Prompt", text_cell(&field.prompt), WriteOrigin::Drawing);
        put("Type", text_cell(&field.kind.code().to_string()), WriteOrigin::Drawing);
        put("Format", text_cell(&field.format), WriteOrigin::Drawing);
        put("SortKey", text_cell(&field.sort_key), WriteOrigin::Drawing);
        put("Invisible", text_cell(flag_text(field.invisible)), WriteOrigin::Drawing);
        put("Verify", text_cell(flag_text(field.ask)), WriteOrigin::Drawing);
        if let Some(lang) = &field.lang_id {
            put("LangID", text_cell(lang), WriteOrigin::Drawing);
        }
        // A new date field holds a calendar, 0 unless one is given; a new field of another type holds none.
        if field.kind == Kind::Date {
            put("Calendar", text_cell(&field.calendar.unwrap_or(0).to_string()), WriteOrigin::Drawing);
        }
        self.values += usize::from(f.value.as_ref().is_some_and(|v| !v.v.is_empty()));
    }

    /// The cells of a row the shape has that differ from what it reads now. `linked` says the row is a field linking filled (`DataLinked` 1): a value typed into it takes it out of the
    /// link, so a refresh that does not overwrite keeps what was typed. `end` is where the value goes when the row's formula is a `SETATREF` call.
    pub(super) fn changed(&mut self, sheet: &SheetRef, f: &Final, now: &Field, linked: bool, end: SetatrefTarget) {
        let (field, row) = (&f.field, f.field.row.as_str());
        let mut put = |cell: &str, text: &str| {
            self.writes.push(cell_write(sheet, row, cell, CellEdit::Value(Value::from_text(text)), WriteOrigin::Drawing));
        };
        if field.label != now.label {
            put("Label", &field.label);
        }
        if field.type_code != now.type_code
            && let Some(code) = field.type_code
        {
            put("Type", &code.to_string());
        }
        if field.format != now.format {
            put("Format", &field.format);
        }
        if field.prompt != now.prompt {
            put("Prompt", &field.prompt);
        }
        if field.sort_key != now.sort_key {
            put("SortKey", &field.sort_key);
        }
        if field.invisible != now.invisible {
            put("Invisible", flag_text(field.invisible));
        }
        if field.ask != now.ask {
            put("Verify", flag_text(field.ask));
        }
        if field.lang_id != now.lang_id
            && let Some(lang) = &field.lang_id
        {
            put("LangID", lang);
        }
        if field.calendar != now.calendar
            && let Some(calendar) = field.calendar
        {
            put("Calendar", &calendar.to_string());
        }
        let Some(value) = &f.value else { return };
        // A row whose formula is `SETATREF` of a cell of its own sheet keeps it, and the value entered goes to that cell: a duct's width
        // row that reads the duct's height sizes the duct. Only a value entered goes: a change of type that reads the value again writes nothing there.
        if end != SetatrefTarget::Not {
            // A call that names no cell keeps its formula, and the value goes nowhere.
            if f.given
                && (value.v != now.value || value.u != now.unit)
                && let SetatrefTarget::Cell(other, addr) = end
            {
                let mut cell = Cell::constant(Value::from_text(&value.v));
                if let Some(u) = &value.u {
                    cell = cell.with_unit(u);
                }
                self.writes.push((other, CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }));
                self.values += 1;
                if linked {
                    self.unlink_field(sheet, row);
                }
            }
            return;
        }
        // The same text again is no write, unless it changes the unit or removes a formula (an entered value replaces any formula).
        if value.v == now.value && now.formula.is_none() && value.u == now.unit {
            return;
        }
        self.writes.push(cell_write(sheet, row, "Value", CellEdit::Value(Value::from_text(&value.v)), WriteOrigin::AutomationForce));
        // The write keeps the unit the row's own cell has, and a row that is the master's has none of its own yet: the unit is put on the cell as it is now.
        self.unit_patches.push((row.to_owned(), value.u.clone()));
        self.values += 1;
        // A value read again as a new type is no value typed.
        if linked && f.given {
            self.unlink_field(sheet, row);
        }
    }

    fn unlink_field(&mut self, sheet: &SheetRef, row: &str) {
        self.writes.push(cell_write(sheet, row, "DataLinked", CellEdit::Value(Value::from_text("0")), WriteOrigin::AutomationForce));
    }
}

/// What a cell that says yes or no holds.
pub(crate) fn flag_text(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}
