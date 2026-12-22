//! What this family says of the masters of Basic Flowchart that its specification observes: the names of the masters it appended, the
//! former display names, the search words, and what the finisher puts on each (text margins, the Subprocess's handle).

use crate::stencil::family::Alias;

use super::Extra;
use super::controls::{Axis, Handle, Outline, Row::L, Row::M};

/// The display names of the masters this family appended to Basic Flowchart (a child table of the one names API).
pub(in crate::stencil) const NAMES: [(&str, &str); 5] =
    [("external_data", "External Data"), ("custom_1", "Custom 1"), ("custom_2", "Custom 2"), ("custom_3", "Custom 3"), ("custom_4", "Custom 4")];

/// The former display names, as words a search reads: the ids `terminator` and `predefined_process` already find the masters by those names.
pub(super) const ALIASES: [Alias; 2] = [
    Alias::name("Terminator", "terminator").in_stencil("flowchart"),
    Alias::name("Predefined Process", "predefined_process").in_stencil("flowchart"),
];

/// Subprocess's one handle: it moves the two inner lines, keeping its distance from the left (M8).
static SUBPROCESS_HANDLES: [Handle; 1] =
    [Handle { n: 1, x: Axis::share(0.12, 2), y: Axis::share(0.0, 1), glue: true, tip: "Moves the inner dividing lines" }];

/// Subprocess's box and its two lines, the right one as far from the right edge as the left one is from the left.
static SUBPROCESS_OUTLINES: [Outline; 2] = [
    Outline { fill: true, no_show: "", rows: &[M("0", "0"), L("Width", "0"), L("Width", "Height"), L("0", "Height"), L("0", "0")] },
    Outline { fill: false, no_show: "", rows: &[M("{1x}", "0"), L("{1x}", "Height"), M("Width-{1x}", "0"), L("Width-{1x}", "Height")] },
];

/// The fourteen masters of the specification, by identity, in the order of their identities.
pub(super) static EXTRAS: [Extra; 14] = [
    Extra { identity: (2, 1), ..Extra::NONE },
    Extra { identity: (2, 2), ..Extra::NONE },
    Extra { identity: (2, 3), ..Extra::NONE },
    Extra { identity: (2, 4), ..Extra::NONE },
    Extra { identity: (2, 5), ..Extra::NONE },
    Extra { identity: (2, 7), handles: &SUBPROCESS_HANDLES, outlines: &SUBPROCESS_OUTLINES, ..Extra::NONE },
    Extra { identity: (2, 11), ..Extra::NONE },
    Extra { identity: (2, 12), ..Extra::NONE },
    Extra { identity: (2, 13), ..Extra::NONE },
    Extra { identity: (2, 19), ..Extra::NONE },
    Extra { identity: (2, 20), ..Extra::NONE },
    Extra { identity: (2, 21), ..Extra::NONE },
    Extra { identity: (2, 22), ..Extra::NONE },
    Extra { identity: (2, 23), ..Extra::NONE },
];

/// The search words of the masters of Basic Flowchart that the specification gives, by id.
pub(super) fn keywords(id: &str) -> &'static str {
    match id {
        "process" => "step task activity action box rectangle operation",
        "decision" => "branch choice question condition if yes no diamond",
        "terminator" => "start end begin finish stop terminal terminator rounded pill oval stadium",
        "data" => "input output i/o parallelogram data",
        "document" => "document paper report file page wave",
        "predefined_process" => "subprocess sub-process predefined process subroutine procedure call",
        "on_page_reference" => "on-page reference connector circle jump link same page",
        "off_page_reference" => "off-page reference page link continue next page pentagon arrow",
        "database" => "database data store storage disk cylinder records",
        "external_data" => "external data stored outside source",
        "custom_1" | "custom_2" | "custom_3" | "custom_4" => "custom user-defined symbol",
        _ => "",
    }
}
