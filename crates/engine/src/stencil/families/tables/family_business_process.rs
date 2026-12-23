//! The Business Process stencils: Compliance, EPC Diagram, Fault Tree Analysis, Cause and Effect Diagram, Audit Diagram, IT Service Management,
//! Process Improvement Flowchart, House of Quality, TQM Diagram, Value Stream Map, Work Flow Diagram and Drill-down Diagram Shapes: 243 masters in 12
//! stencils, series 448 to 459, closed in a new session, under Business > Business Process (the drill-down set under Business > Drill-down Diagram).
//!
//! The masters follow `/*.md`, with the family's rules: what was observed of each (M1 to M14)
//! is data in [`tables`], written by a generator from the specs, and every drawing is DiaCraft's own, from each master's look words (M18).
//! Generic titles replace the framework names, and the reference titles stay input keys. [`tables`] holds
//! the masters and the finisher's facts ([`spec::Extra`]), [`figures`] and [`lines`] the outlines, [`finish`] what the generic build does not write,
//! [`pictures`] the pictograms on the workflow family's pen, and [`house`] the House of Quality.

mod figures;
mod finish;
mod house;
mod lines;
mod pictures;
mod spec;
mod tables;

use diacraft_doc::Shape;

use crate::stencil::family::Family;
use crate::stencil::{MasterSpec, StencilSpec, Units, names, tree};

/// The registration of the family.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    stencil_aliases: &tables::REFERENCE_TITLES,
    master_names: &tables::NAMES,
    series: &tables::SERIES,
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish_master),
    ..Family::EMPTY
};

/// The twelve stencils, smallest first in build order and in the order of the reference's Business Process folder in More Shapes. Each takes the catalogue's own Quick Shapes rule (the first
/// four shown masters that are not lines): the specs leave the reference's divider open (each spec's Q1).
static STENCILS: [StencilSpec; 12] = [
    stencil("compliance", &tables::COMPLIANCE),
    stencil("epc", &tables::EPC),
    stencil("fault-tree", &tables::FAULT_TREE),
    stencil("cause-effect", &tables::CAUSE_EFFECT),
    stencil("audit", &tables::AUDIT),
    stencil("it-service", &tables::IT_SERVICE),
    stencil("process-improvement", &tables::PROCESS_IMPROVEMENT),
    stencil("house-of-quality", &tables::HOUSE_OF_QUALITY),
    stencil("tqm", &tables::TQM),
    stencil("value-stream", &tables::VALUE_STREAM),
    stencil("work-flow-diagram", &tables::WORK_FLOW_DIAGRAM),
    StencilSpec::closed("drill-down", names::in_table(&tables::STENCIL_NAMES, "drill-down"), &tree::DRILL_DOWN, &tables::DRILL_DOWN),
];

const fn stencil(id: &'static str, held: &'static [MasterSpec]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&tables::STENCIL_NAMES, id), &tree::BUSINESS_PROCESS, held)
}

/// The finisher's facts of a master of this family, by its identity (the table is in the order of the identities).
fn extra_of(spec: &MasterSpec) -> Option<&'static spec::Extra> {
    let table = &tables::EXTRAS;
    table.binary_search_by_key(&spec.identity, |e| e.identity).ok().and_then(|at| table.get(at))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`finish`]). Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(extra) = extra_of(spec) {
        finish::finish(spec, extra, units, shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_business_process/tests.rs"]
mod tests;
