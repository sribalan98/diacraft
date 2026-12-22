//! Which ShapeSheet section each element of a sheet stands for, and which cells it may hold.
//!
//! The format writes a section as an element with a name of its own, and a cell as an element named as the cell. The names of the cells are the
//! index's, which the model's catalogue holds: no list of cells is kept here.

use diacraft_doc::{cell_info, display_group};

/// The elements, with the index's sections whose cells each holds.
const SINGLE: [(&str, &[&str]); 22] = [
    ("XForm", &["Shape Transform"]),
    ("XForm1D", &["1-D Endpoints"]),
    ("Align", &["Alignment"]),
    ("Line", &["Line Format"]),
    ("Fill", &["Fill Format"]),
    ("TextBlock", &["Text Block Format"]),
    ("TextXForm", &["Text Transform"]),
    ("Event", &["Events"]),
    ("Protection", &["Protection"]),
    ("LayerMem", &["Layer Membership"]),
    ("StyleProp", &["Style Properties"]),
    // The format keeps the glue cells in this element too: it has no element of their own for them.
    ("Misc", &["Miscellaneous", "Glue Info"]),
    ("Help", &["Miscellaneous"]),
    ("Group", &["Group Properties"]),
    ("Layout", &["Shape Layout"]),
    ("Foreign", &["Foreign Image Info"]),
    ("Image", &["Image Properties"]),
    ("PageProps", &["Page Properties"]),
    ("RulerGrid", &["Ruler & Grid"]),
    ("PrintProps", &["Print Properties"]),
    ("PageLayout", &["Page Layout"]),
    ("DocProps", &["Document Properties"]),
];

/// The elements, with the section whose row each is.
const ROWS: [(&str, &str); 15] = [
    ("Char", "Character"),
    ("Para", "Paragraph"),
    ("Tabs", "Tabs"),
    ("Scratch", "Scratch"),
    ("Connection", "Connection"),
    (CONNECTION_ABCD, "Connection"),
    ("Field", "Field"),
    ("Control", "Control"),
    ("Act", "Actions"),
    ("Layer", "Layer"),
    ("User", "User"),
    ("Prop", "Property"),
    ("Hyperlink", "Hyperlink"),
    ("Reviewer", "Reviewer"),
    ("SmartTagDef", "ActionTag"),
];

/// A connection point row that names four of its cells by letters.
pub(crate) const CONNECTION_ABCD: &str = "ConnectionABCD";

/// The section of the people who reviewed a drawing. The model's list of rows has none of its cells, so they are named here.
const REVIEWER: &str = "Reviewer";
const REVIEWER_CELLS: [&str; 5] = ["Name", "Initials", "Color", "ReviewerID", "CurrentIndex"];

/// The comments of the 2003 edition: no section of the model holds them.
const ANNOTATION: &str = "Annotation";

/// The rows of a geometry section, by the name each has in the model too.
const GEOMETRY_ROWS: [&str; 10] =
    ["MoveTo", "LineTo", "ArcTo", "InfiniteLine", "Ellipse", "EllipticalArcTo", "SplineStart", "SplineKnot", "PolylineTo", "NURBSTo"];

/// The cells a geometry section holds itself.
const GEOMETRY_CELLS: [&str; 5] = ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"];

/// The cells of a `Char` row that this format has and the index has no name for.
const LEGACY_CHAR_CELLS: [&str; 6] = ["Highlight", "Locale", "LocalizeFont", "Perpendicular", "RTLText", "UseVertical"];

/// What an element under a sheet is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holds {
    /// The cells of sections that have one row: they stand directly under the sheet. The index's names of the sections.
    Cells(&'static [&'static str]),
    /// One row of the section named.
    Row(&'static str),
    /// One geometry section, with rows of its own.
    Geometry,
    /// A row of a section the model has no place for.
    LeftOut,
}

/// Whether `name` is a cell that only this format has, in the row element `element`.
pub(crate) fn is_legacy_char_cell(element: &str, name: &str) -> bool {
    element == "Char" && LEGACY_CHAR_CELLS.contains(&name)
}

/// What the element called `name` holds, `None` for a name that is no section.
pub(crate) fn section(name: &str) -> Option<Holds> {
    if name == "Geom" {
        return Some(Holds::Geometry);
    }
    if name == ANNOTATION {
        return Some(Holds::LeftOut);
    }
    if let Some((_, groups)) = SINGLE.iter().find(|(element, _)| *element == name) {
        return Some(Holds::Cells(groups));
    }
    ROWS.iter().find(|(element, _)| *element == name).map(|(_, section)| Holds::Row(section))
}

/// Whether the index lists the cell `name` in one of the sections `groups`.
pub(crate) fn lists(groups: &[&str], name: &str) -> bool {
    display_group(name).is_some_and(|group| groups.contains(&group))
}

/// The name the index gives the cell that a row of `element` calls `name`, or `None` for a cell it does not list in `section`.
pub(crate) fn row_cell<'n>(element: &str, section: &str, name: &'n str) -> Option<&'n str> {
    let name = match (element, name) {
        (CONNECTION_ABCD, "A") => "DirX",
        (CONNECTION_ABCD, "B") => "DirY",
        (CONNECTION_ABCD, "C") => "Type",
        (CONNECTION_ABCD, "D") => "AutoGen",
        _ => name,
    };
    let listed = if section == REVIEWER { REVIEWER_CELLS.contains(&name) } else { cell_info(Some(section), name).listed };
    listed.then_some(name)
}

/// The type of the geometry row an element called `name` is.
pub(crate) fn geometry_row(name: &str) -> Option<&'static str> {
    GEOMETRY_ROWS.iter().find(|row| **row == name).copied()
}

/// Whether a geometry section holds the cell `name` itself.
pub(crate) fn geometry_cell(name: &str) -> bool {
    GEOMETRY_CELLS.contains(&name)
}

/// Whether a geometry row holds the cell `name`.
pub(crate) fn geometry_row_cell(name: &str) -> bool {
    !geometry_cell(name) && cell_info(Some("Geometry"), name).listed
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/sections/tests.rs"]
mod tests;
