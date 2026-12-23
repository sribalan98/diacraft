//! The search words of the built-in masters, by the master's id (in `docs/commands/stencils.md`). A built-in master is made in code
//! and holds no `ShapeKeywords` cell, and no drawing is written with these words.
//!
//! The second batch's masters and the Embellishments have a table each: their id is `<stencil id>.<name>`, and [`of`] asks the table of the family
//! whose id is the part before the dot, so that each family edits its own file. Any other id is looked up in the first seven stencils' table below.

use crate::stencil::{
    bpmn, c4, chen, cloud, computers, crows_foot, embellishments, network, uml_activity, uml_class, uml_component, uml_sequence, uml_state,
    uml_usecase,
};

/// The families after the first seven stencils, by the stencil id their masters' ids begin with: the second batch's and the Embellishments.
const FAMILIES: [(&str, Table); 14] = [
    ("uml-class", uml_class::keywords),
    ("uml-usecase", uml_usecase::keywords),
    ("uml-sequence", uml_sequence::keywords),
    ("uml-activity", uml_activity::keywords),
    ("uml-state", uml_state::keywords),
    ("uml-component", uml_component::keywords),
    ("bpmn", bpmn::keywords),
    ("c4", c4::keywords),
    ("network", network::keywords),
    ("computers", computers::keywords),
    ("cloud", cloud::keywords),
    ("crows-foot", crows_foot::keywords),
    ("chen", chen::keywords),
    ("embellishments", embellishments::keywords),
];

/// The words of the masters of the first seven stencils, by the master's id.
const FIRST_SEVEN: &[(&str, &str)] = &[
    // Basic Shapes.
    ("rectangle", "box rectangular block"),
    ("square", "box block four sided"),
    ("ellipse", "oval egg"),
    ("circle", "round disc dot"),
    ("triangle", "three sided delta"),
    ("right_triangle", "wedge ramp slope"),
    ("diamond", "rhombus lozenge decision choice"),
    ("pentagon", "five sided"),
    ("hexagon", "six sided"),
    ("octagon", "eight sided stop sign"),
    ("parallelogram", "slanted rhomboid skew"),
    ("trapezoid", "trapezium"),
    // Basic Flowchart.
    ("process", "step action task operation box"),
    ("decision", "branch choice question yes no diamond"),
    ("terminator", "start end stop begin finish oval stadium"),
    ("data", "input output io parallelogram"),
    ("document", "paper report page"),
    ("multiple_documents", "papers reports pages stack"),
    ("predefined_process", "subroutine subprocess call"),
    ("manual_input", "keyboard typed entry"),
    ("manual_operation", "hand by"),
    ("preparation", "setup initialise initialize hexagon"),
    ("on_page_reference", "connector join link circle"),
    ("off_page_reference", "connector join link page"),
    ("database", "storage disk cylinder data store"),
    ("internal_storage", "memory buffer"),
    ("delay", "wait pause"),
    ("display", "screen monitor show output"),
    ("summing_junction", "sum add circle cross"),
    ("or", "either alternative circle plus"),
    // Decorative Shapes.
    ("decorative.star-5", "five point star favourite favorite rating"),
    ("decorative.star-6", "six point star hexagram"),
    ("decorative.star-8", "eight point star"),
    ("decorative.burst", "explosion splash flash callout"),
    ("decorative.heart", "love like favourite favorite"),
    ("decorative.lightning-bolt", "flash electric power energy"),
    ("decorative.cross", "plus add medical"),
    ("decorative.ribbon", "banner award scroll"),
    // Arrow Shapes.
    ("arrows.right", "next forward direction pointer"),
    ("arrows.left", "back previous direction pointer"),
    ("arrows.up", "rise increase direction pointer"),
    ("arrows.down", "fall decrease direction pointer"),
    ("arrows.left-right", "both two way double horizontal"),
    ("arrows.up-down", "both two way double vertical"),
    ("arrows.four-way", "move all directions compass"),
    ("arrows.bent", "turn corner elbow"),
    // Gane-Sarson.
    ("gane-sarson.interface", "external entity source sink terminator actor"),
    ("gane-sarson.process", "transform function bubble"),
    ("gane-sarson.data-store", "file storage repository"),
    ("gane-sarson.data-flow", "arrow connector line"),
];

/// A family's table: the master's id → its search words.
type Table = fn(&str) -> &'static str;

/// The search words of the built-in master with this id, space separated, or `""`.
pub(in crate::stencil) fn of(master_id: &str) -> &'static str {
    of_in(&FAMILIES, master_id)
}

/// [`of`] over the families given: an id whose part before the first `.` names one is answered by that family's table, and any other by the first seven stencils' table.
fn of_in(families: &[(&str, Table)], master_id: &str) -> &'static str {
    if let Some((prefix, _)) = master_id.split_once('.')
        && let Some((_, table)) = families.iter().find(|(id, _)| *id == prefix)
    {
        return table(master_id);
    }
    first_seven(master_id)
}

/// The words [`FIRST_SEVEN`] holds for the master, or `""`.
fn first_seven(master_id: &str) -> &'static str {
    FIRST_SEVEN.iter().find(|(id, _)| *id == master_id).map_or("", |(_, words)| *words)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/catalogue/keywords/tests.rs"]
mod tests;
