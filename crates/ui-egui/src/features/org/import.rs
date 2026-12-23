//! Map a chosen employee file by column position before sending it to the engine. The file, its table and the import's own reading of it are read beside the window's thread
//! (`features/data/reads.rs`).
use crate::features::data::file::chooser_closed;
use crate::features::data::reads::DataRead;
use crate::files::chooser::{Answer, Chooser};
use crate::files::file_dialog::FileDialog;
use crate::{FileHost, FilePicker, Want, backstage::startup_wizard::Body};
use crate::{app::DiacraftApp, backstage::startup_wizard::Setup};
use diacraft_engine::stencil::Units;
use diacraft_engine::{
    FileWork, FilesRead,
    data::{SourceKind, Table},
    org_import::{self, EmployeeSource, Mapping, Preview},
};
use egui::{ComboBox, Ui};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Source,
    Table,
    Mapping,
    Pages,
    Decision,
}

pub(crate) struct Import {
    step: Step,
    path: String,
    format: Option<&'static str>,
    source: Option<Arc<EmployeeSource>>,
    choice: usize,
    headers: bool,
    table: Option<Table>,
    mapping: Option<Mapping>,
    summary: Option<Preview>,
    empty: bool,
    allow_empty: bool,
    dismiss: bool,
    picker: Option<FilePicker>,
    host: Option<Arc<dyn FileHost>>,
    /// The chooser of the employee file, until it answers.
    pending: Option<Chooser>,
    /// Browse was pressed and the window has not started the chooser.
    wanted: bool,
    held: Option<PathBuf>,
    picker_error: Option<String>,
}

impl Import {
    pub fn new(allow_empty: bool, picker: Option<FilePicker>, host: Option<Arc<dyn FileHost>>) -> Self {
        Self {
            step: Step::Source,
            path: String::new(),
            format: None,
            source: None,
            choice: 0,
            headers: true,
            table: None,
            mapping: None,
            summary: None,
            empty: false,
            allow_empty,
            dismiss: false,
            picker,
            host,
            pending: None,
            wanted: false,
            held: None,
            picker_error: None,
        }
    }

    fn release(&mut self) {
        if let (Some(host), Some(path)) = (&self.host, self.held.take()) {
            host.release(&path);
        }
    }

    fn file(&mut self, ui: &mut Ui) {
        if self.allow_empty {
            ui.radio_value(&mut self.empty, false, "Import an employee file");
            ui.radio_value(&mut self.empty, true, "Start with an empty chart");
            if self.empty {
                return;
            }
        }
        ui.label("Employee file");
        ui.add(egui::TextEdit::singleline(&mut self.path).hint_text("CSV, TSV or XLSX file path").char_limit(4096).desired_width(f32::INFINITY));
        if (self.picker.is_some() || self.host.is_some()) && ui.add_enabled(self.pending.is_none(), egui::Button::new("Browse…")).clicked() {
            self.picker_error = None;
            self.wanted = true;
        }
        if let Some(answer) = self.pending.as_mut().and_then(Chooser::take) {
            self.pending = None;
            self.take_file(answer);
        }
        if let Some(e) = &self.picker_error {
            ui.label(e);
        }
        ComboBox::from_label("Format").selected_text(self.format.unwrap_or("From extension")).show_ui(ui, |ui| {
            ui.selectable_value(&mut self.format, None, "From extension");
            for f in ["csv", "tsv", "xlsx"] {
                ui.selectable_value(&mut self.format, Some(f), f.to_uppercase());
            }
        });
    }

    /// What the chooser of the employee file answered.
    fn take_file(&mut self, answer: Answer) {
        let path = match answer {
            Answer::Chosen(path) => path,
            Answer::Nothing => return,
            Answer::Failed => {
                self.picker_error = Some(chooser_closed().to_owned());
                return;
            }
        };
        self.release();
        if let Some(name) = path.to_str() {
            self.path = name.into();
        } else {
            self.path.clear();
            self.picker_error = Some("The selected file name is not valid text.".into());
        }
        if self.host.is_some() {
            self.held = Some(path);
        }
    }

    fn table_choices(&mut self, ui: &mut Ui) {
        let Some(source) = &self.source else { return };
        let choices = source.source.choices();
        ComboBox::from_label("Table").selected_text(choices.get(self.choice).map_or("", |c| c.name.as_str())).show_ui(ui, |ui| {
            for (i, c) in choices.iter().enumerate() {
                let label = match c.kind {
                    SourceKind::Text => c.name.clone(),
                    SourceKind::Worksheet => format!("Sheet · {}", c.name),
                    SourceKind::NamedRange => {
                        format!("Range · {} · {} ({})", c.name, c.sheet.as_deref().unwrap_or(""), c.scope.as_deref().unwrap_or("workbook"))
                    }
                };
                ui.selectable_value(&mut self.choice, i, label);
            }
        });
        ui.checkbox(&mut self.headers, "First row contains column headings");
    }

    fn choose_fields(&mut self, ui: &mut Ui) {
        let (Some(table), Some(map)) = (&self.table, &mut self.mapping) else {
            return;
        };
        let names = &table.headers;
        for (text, index) in [("Employee identifier", &mut map.identifier), ("Reports to", &mut map.reports_to), ("Display name", &mut map.name)] {
            ComboBox::from_label(text).selected_text(label(names, *index)).show_ui(ui, |ui| {
                for i in 0..names.len() {
                    ui.selectable_value(index, i, label(names, i));
                }
            });
        }
        ComboBox::from_label("Display title").selected_text(map.title.map_or_else(|| "None".into(), |i| label(names, i))).show_ui(ui, |ui| {
            ui.selectable_value(&mut map.title, None, "None");
            for i in 0..names.len() {
                ui.selectable_value(&mut map.title, Some(i), label(names, i));
            }
        });
        ui.label("Include in Shape Data");
        egui::ScrollArea::vertical().max_height(148.0).show(ui, |ui| {
            for i in 0..names.len() {
                let mut selected = map.properties.contains(&i);
                if ui.checkbox(&mut selected, label(names, i)).changed() {
                    if selected {
                        map.properties.push(i);
                    } else {
                        map.properties.retain(|n| *n != i);
                    }
                }
            }
        });
    }
}

impl DiacraftApp {
    pub fn with_employee_picker(mut self, picker: crate::FilePicker) -> Self {
        self.ui.new_page.employee_picker = Some(picker);
        self
    }

    /// The chooser of the employee file the wizard's Browse asked for: the page's in the browser, else the desktop's on a thread of its own.
    pub(crate) fn choose_employee_file(&mut self, ctx: &egui::Context) -> Result<Chooser, String> {
        if let Some(busy) = self.file_dialog_busy() {
            return Err(busy);
        }
        if let Some(chooser) = self.host_chooser(ctx, FileDialog::EmployeeTable, Want::EmployeeTable) {
            return Ok(chooser);
        }
        let picker = self.ui.new_page.employee_picker.clone().ok_or("This build has no file chooser: type the path of the file.")?;
        self.start_chooser(ctx, FileDialog::EmployeeTable, "diacraft-employee-file", move || picker())
    }

    pub(crate) fn open_employee_import(&mut self) {
        let Some(page) = self.current_page() else { return };
        let Some(doc) = self.session.document() else { return };
        let units = Units::of_page(doc, page);
        self.ui.new_page.wizard = Setup::new(self, "organization_chart_wizard", units, Some((page, self.session.revision())));
    }

    /// Has the employee file read for its import on the page `page` of the drawing at `revision`. → what the command is given, and the read.
    pub(crate) fn finish_employee_import(&mut self, page: u32, revision: u64, completion: Value) -> Result<(Value, DataRead), String> {
        self.same_drawing(revision)?;
        let mut input = completion.get("input").cloned().ok_or("Employee input is missing.")?;
        let object = input.as_object_mut().ok_or("The employee input is not an object.")?;
        object.insert("page".to_owned(), json!(page));
        let read = self.read_for_command("orgchart.import", &input).map_err(|e| e.to_string())?;
        Ok((input, read.ok_or("Employee input is missing.")?))
    }

    /// The employee file was read: its chart comes into the drawing, unless the drawing has changed since the import was opened.
    pub(crate) fn imported_employees(&mut self, revision: u64, input: &Value, read: FilesRead) -> Result<(), String> {
        self.same_drawing(revision)?;
        let answer = self.execute_read("orgchart.import", input, read).map_err(|e| e.to_string())?;
        if let Some(page) = answer["pages"].as_array().and_then(|pages| pages.first()).and_then(Value::as_u64).and_then(|p| u32::try_from(p).ok()) {
            self.ui.page = Some(page);
        }
        Ok(())
    }

    fn same_drawing(&self, revision: u64) -> Result<(), String> {
        if self.session.revision() == revision { Ok(()) } else { Err("The drawing changed. Reopen Import to use the current drawing.".into()) }
    }
}

impl Drop for Import {
    fn drop(&mut self) {
        // A chooser still up is left to the window, which lets go of the file it answers with (`files/chooser.rs`).
        self.release();
    }
}

impl Body for Import {
    fn asks_for_file(&mut self) -> bool {
        std::mem::take(&mut self.wanted)
    }

    fn chooses(&mut self, chooser: Result<Chooser, String>) {
        match chooser {
            Ok(chooser) => self.pending = Some(chooser),
            Err(words) => self.picker_error = Some(words),
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        match self.step {
            Step::Source => self.file(ui),
            Step::Table => self.table_choices(ui),
            Step::Mapping => self.choose_fields(ui),
            Step::Pages => {
                if let Some(p) = &self.summary {
                    ui.label(format!("{} employees across {} {}.", p.employees, p.pages, if p.pages == 1 { "page" } else { "pages" }));
                }
                ui.label("Place each executive and their reports on a separate page.");
            }
            Step::Decision => {
                if let Some(p) = &self.summary {
                    ui.label(format!("Missing supervisors: {}. Employees in or reporting into a cycle: {}.", p.missing, p.unreachable));
                    ui.label(format!("Create {} positions from the branches that can be placed?", p.employees));
                }
                if ui.button("No").clicked() {
                    self.dismiss = true;
                }
            }
        }
    }

    fn dismiss(&self) -> bool {
        self.dismiss
    }

    fn forward_label(&self) -> &'static str {
        match self.step {
            Step::Source if self.empty => "Finish",
            Step::Pages => "Finish",
            Step::Decision => "Yes",
            _ => "Next",
        }
    }

    fn back(&mut self) -> bool {
        self.step = match self.step {
            Step::Source => return false,
            Step::Table => Step::Source,
            Step::Mapping => Step::Table,
            Step::Pages => Step::Mapping,
            Step::Decision => Step::Pages,
        };
        true
    }

    fn reads(&self) -> Option<FileWork> {
        match (self.step, &self.source) {
            (Step::Source, _) if !self.empty => Some(FileWork::employees(&self.path, self.format)),
            (Step::Table, Some(source)) => Some(FileWork::employee_table(Arc::clone(source), self.choice, self.headers)),
            _ => None,
        }
    }

    fn takes(&mut self, read: FilesRead) -> Result<(), String> {
        if self.step == Step::Source {
            self.source = Some(Arc::new(read.into_employees().map_err(|e| e.to_string())?));
            self.choice = 0;
            self.step = Step::Table;
        } else {
            let table = read.into_employee_table().map_err(|e| e.to_string())?;
            if self.table.as_ref() != Some(&table) {
                self.mapping = Some(defaults(&table));
            }
            self.table = Some(table);
            self.step = Step::Mapping;
        }
        Ok(())
    }

    fn advance(&mut self) -> Result<Option<Value>, String> {
        match self.step {
            Step::Source if self.empty => return Ok(Some(json!({"empty":true}))),
            // The file and its table are read first (`reads`).
            Step::Source | Step::Table => return Err("Choose an employee file.".to_owned()),
            Step::Mapping => {
                self.summary = Some(
                    org_import::preview(self.table.as_ref().ok_or("Select a table.")?, self.mapping.as_ref().ok_or("Map the columns.")?)
                        .map_err(|e| e.to_string())?,
                );
                self.step = Step::Pages;
            }
            Step::Pages if self.summary.as_ref().is_some_and(Preview::needs_decision) => self.step = Step::Decision,
            Step::Pages | Step::Decision => {
                return Ok(Some(
                    json!({"input":{"path":self.path,"format":self.format,"choice":self.choice,"headers":self.headers,"mapping":self.mapping,
                    "fingerprint":self.source.as_ref().map(|s|&s.fingerprint),"disconnected":if self.step==Step::Decision {"yes"} else {"reject"}}}),
                ));
            }
        }
        Ok(None)
    }
}

fn label(names: &[String], i: usize) -> String {
    format!("{} · {}", i + 1, names.get(i).map_or("", String::as_str))
}

fn defaults(table: &Table) -> Mapping {
    let exact = |words: &[&str]| words.iter().find_map(|s| table.field(s).ok());
    let identifier = exact(&["Identifier", "ID", "Position", "Name"]).unwrap_or(0);
    let name = exact(&["Name"]).unwrap_or(identifier);
    let reports_to = exact(&["Reports To", "Manager", "Supervisor"]).unwrap_or(1);
    let title = exact(&["Title"]);
    let mut properties = vec![identifier, name];
    properties.extend(title);
    properties.sort_unstable();
    properties.dedup();
    Mapping { identifier, reports_to, name, title, properties }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/org/import/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/org/import/seams.rs"]
mod seams;
