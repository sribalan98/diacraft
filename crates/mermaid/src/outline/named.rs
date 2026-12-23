//! The outlines that `@{ shape: ... }` asks for, by their short names and aliases.

use super::{Asked, Outline};

/// The names whose outline the drawing has, or has a stand-in for. Every other name, documented or not, is a box.
const NAMES: [Row; 29] = [
    (Outline::Process, false, &["rect", "proc", "process", "rectangle"]),
    (Outline::Rounded, true, &["rounded", "event"]),
    (Outline::Terminator, false, &["stadium", "pill", "terminal"]),
    (Outline::Subroutine, false, &["fr-rect", "framed-rectangle", "subproc", "subprocess", "subroutine"]),
    (Outline::Cylinder, false, &["cyl", "cylinder", "database", "db"]),
    (Outline::Circle, false, &["circle", "circ"]),
    (Outline::Asymmetric, true, &["odd"]),
    (Outline::Decision, false, &["diam", "decision", "diamond", "question"]),
    (Outline::Hexagon, false, &["hex", "hexagon", "prepare"]),
    (Outline::LeanRight, false, &["lean-r", "lean-right", "in-out"]),
    (Outline::LeanLeft, false, &["lean-l", "lean-left", "out-in"]),
    (Outline::Trapezoid, false, &["trap-b", "trapezoid", "trapezoid-bottom", "priority"]),
    (Outline::ManualOperation, false, &["trap-t", "trapezoid-top", "inv-trapezoid", "manual"]),
    (Outline::DoubleCircle, true, &["dbl-circ", "double-circle"]),
    (Outline::Document, false, &["doc", "document"]),
    (Outline::Documents, false, &["docs", "documents", "st-doc", "stacked-document"]),
    (Outline::Delay, false, &["delay", "half-rounded-rectangle"]),
    (Outline::Display, false, &["curv-trap", "curved-trapezoid", "display"]),
    (Outline::InternalStorage, false, &["win-pane", "window-pane", "internal-storage"]),
    (Outline::ManualInput, false, &["sl-rect", "sloped-rectangle", "manual-input"]),
    (Outline::CrossedCircle, false, &["cross-circ", "crossed-circle", "summary"]),
    (Outline::Triangle, false, &["tri", "triangle", "extract"]),
    (Outline::FlippedTriangle, false, &["flip-tri", "flipped-triangle", "manual-file"]),
    (Outline::Text, false, &["text"]),
    (Outline::SmallCircle, true, &["sm-circ", "small-circle", "start"]),
    (Outline::Circle, true, &["fr-circ", "framed-circle", "stop"]),
    (Outline::FilledCircle, true, &["f-circ", "filled-circle", "junction"]),
    (Outline::Document, true, &["lin-doc", "lined-document", "tag-doc", "tagged-document"]),
    (Outline::Cylinder, true, &["h-cyl", "horizontal-cylinder", "das", "lin-cyl", "lined-cylinder", "disk"]),
];

/// A row of the table: the outline, whether it stands in for a closer one, and its names.
type Row = (Outline, bool, &'static [&'static str]);

/// The outline called `name`. A name the drawing has no outline for is a box, counted by the name.
pub(crate) fn named(name: &str) -> Asked<'_> {
    let row = NAMES.iter().find(|(_, _, names)| names.contains(&name));
    let (outline, is_stand_in) = row.map_or((Outline::Process, true), |(outline, is_stand_in, _)| (*outline, *is_stand_in));
    Asked { outline, stands_for: is_stand_in.then_some(name) }
}
