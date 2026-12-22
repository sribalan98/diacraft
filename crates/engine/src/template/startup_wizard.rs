//! The four built-in templates with interactive setup. File paths and other catalogue entries
//! never select a wizard. Only File > New opens one; the command accepts its completed input.

mod prepared;
mod progress;

pub use prepared::Prepared;

pub use progress::Progress;

use serde_json::Value;

use crate::error::bad;
use crate::{Result, template::TemplateSpec};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartupWizard {
    OrganizationChart,
    DrillDown,
    SpacePlan,
    SiteMap,
}

/// A page-only finish or completed input to the template's own diagram builder.
pub(crate) enum Completion<'a> {
    Empty,
    Input(&'static crate::CommandSpec, &'a Value),
}

impl StartupWizard {
    /// Match the catalogue's canonical id after discovery has resolved the name and stencils.
    pub fn for_template(spec: &TemplateSpec) -> Option<Self> {
        match spec.id {
            "organization_chart_wizard" => Some(Self::OrganizationChart),
            "drill_down_diagram" => Some(Self::DrillDown),
            "space_plan" => Some(Self::SpacePlan),
            "web_site_map" => Some(Self::SiteMap),
            _ => None,
        }
    }

    /// The feature owns this command, including validation, units and its editable output.
    /// Callers supply only its parameters. They cannot select another command to run.
    pub fn command(self) -> &'static str {
        match self {
            Self::OrganizationChart => "orgchart.import",
            Self::DrillDown => "drilldown.create",
            Self::SpacePlan => "spaceplan.setup",
            Self::SiteMap => "sitemap.create",
        }
    }
}

impl StartupWizard {
    pub(crate) fn completion(self, value: &Value) -> Result<Completion<'_>> {
        const ID: &str = "file.new";
        let invalid = || bad(ID, "wizard must contain either empty: true or one input object");
        let object = value.as_object().filter(|object| object.len() == 1).ok_or_else(invalid)?;
        if object.get("empty").and_then(Value::as_bool) == Some(true) {
            return Ok(Completion::Empty);
        }
        let input = object.get("input").filter(|value| value.is_object()).ok_or_else(invalid)?;
        // This is a command envelope, not a file format. Source readers own their byte and row
        // limits. The journal's bounded walk caps in-memory input before a builder sees it.
        const INPUT_BYTES: usize = 4 * 1024 * 1024;
        if crate::journal::entry_bytes(ID, input, INPUT_BYTES) > INPUT_BYTES {
            return Err(bad(ID, "wizard input exceeds the 4 MiB parameter budget"));
        }
        let command = crate::find_command(self.command())
            .ok_or_else(|| crate::error::failed(ID, format!("This build does not provide {}.", self.command())))?;
        Ok(Completion::Input(command, input))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/template/startup_wizard/tests.rs"]
mod tests;
