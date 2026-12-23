//! The drawing File > New is setting up: its template, units, page and the stencils it still waits for, and the file its page waits for.

use diacraft_engine::startup_wizard::StartupWizard;
use diacraft_engine::stencil::Units;
use diacraft_engine::template;
use serde_json::{Value, json};

use super::{Body, Job};
use crate::app::DiacraftApp;
use crate::features::data::reads::DataRead;

/// A file a setup waits for.
pub(super) enum Reading {
    /// The page on view has it read before the next page can show.
    Page(DataRead),
    /// The import into the drawing on view: what its command is given, and its file.
    Import(Value, DataRead),
}

pub(crate) struct Setup {
    pub(super) spec: &'static template::TemplateSpec,
    pub(super) body: Box<dyn Body>,
    pub(super) units: Units,
    pub(crate) error: Option<String>,
    pub(super) job: Option<Job>,
    pub(super) reading: Option<Reading>,
    /// The stencils the last wait could not get, and their words: a setup whose drawing needs one says so.
    pub(super) failed: Vec<(String, String)>,
    /// Ribbon imports are one undoable edit to the original page and drawing.
    pub(super) existing: Option<(u32, u64)>,
    pub(super) scope: diacraft_engine::file_access::ScopeHandle,
}

impl Setup {
    pub(crate) fn new(app: &DiacraftApp, id: &str, units: Units, existing: Option<(u32, u64)>) -> Option<Self> {
        let spec = template::find(id)?;
        let kind = StartupWizard::for_template(spec)?;
        let body: Box<dyn Body> = match kind {
            StartupWizard::OrganizationChart => Box::new(crate::features::org::import::Import::new(
                existing.is_none(),
                app.ui.new_page.employee_picker.clone(),
                app.hosting.host.clone(),
            )),
            other => Box::new(other),
        };
        Some(Self {
            spec,
            body,
            units: spec.start(units).units,
            error: None,
            job: None,
            reading: None,
            failed: Vec::new(),
            existing,
            scope: diacraft_engine::file_access::ScopeHandle::capture(),
        })
    }

    /// Feature dialogs supply {input: ...} here once their source and mapping are ready.
    pub(super) fn parameters(&self, completion: Value) -> Value {
        json!({"template": self.spec.id, "units": self.units.word(), "wizard": completion})
    }
}
