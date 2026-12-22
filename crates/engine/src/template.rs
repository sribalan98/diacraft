//! Built-in templates with per-unit page setups and ordered stencil lists.
//! Files created from a built-in template use the same VSTX reader and writer as external templates.

pub mod sample;
pub mod startup_wizard;

mod build;
mod catalogue;
mod names;
mod search;
mod variants;

pub use build::{Built, build, build_variant, needs};
pub use catalogue::{BLANK, FEATURED, PageSpec, Seed, Start, TemplateSpec, find, is_path, origin, registered, system_units, templates};
pub use names::{MAX_NAMES, STENCILS_CHILD, StencilNames, set_stencil_names, stencil_names, stencils_of_masters, stencils_to_prefetch};
pub use search::{MAX_SEARCH_CHARS, search};

#[cfg_attr(not(test), expect(unused_imports, reason = "read by the engine's tests"))]
pub(crate) use catalogue::from_import_name;
pub(crate) use names::{DrawingStencils, stencils_of_drawing, stencils_opened_by};
pub(crate) use variants::{TemplateVariant, variants_of};

pub(crate) use build::document;
pub(crate) use names::set_stencil_names_keeping;
pub(crate) use variants::draw as draw_variant;

/// Shared validation before synchronous built-in creation or an asynchronous template-file read.
pub fn requested_units(params: &serde_json::Value) -> crate::Result<crate::stencil::Units> {
    use crate::stencil::Units;
    match crate::cmd::optional_text(params, "units", "file.new")? {
        None => Ok(system_units()),
        Some("metric") => Ok(Units::Metric),
        Some("us") => Ok(Units::Us),
        Some(_) => Err(crate::error::bad("file.new", "units must be metric or us")),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/template/tests.rs"]
mod tests;
