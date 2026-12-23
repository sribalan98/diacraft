//! The custom properties a program writes into a file of its own accord. They say nothing of the drawing, so no list of the drawing's properties shows them, a comparison does
//! not tell of them and no other type of file takes them; the `.vsdx` writer keeps what a `.vsdx` file held of them.

/// Their names.
pub const PROGRAM_PROPERTIES: [&str; 5] = [
    // The build of the program that made the file.
    "BuildNumberCreated",
    // The build of the program that saved it last.
    "BuildNumberEdited",
    // Whether the program that saved it works in metric units.
    "IsMetric",
    // A request that the program that opens the file calculate it again.
    "RecalcDocument",
    // When the file was last worked on.
    "TimeEdited",
];

/// Whether the custom property `name` is one a program writes for itself, whatever its case and the blanks round it.
#[must_use]
pub fn is_program_property(name: &str) -> bool {
    let name = name.trim();
    PROGRAM_PROPERTIES.iter().any(|own| own.eq_ignore_ascii_case(name))
}
