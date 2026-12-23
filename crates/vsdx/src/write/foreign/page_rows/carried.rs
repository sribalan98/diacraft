//! The relationship rows of one new part.

use diacraft_doc::ShapeList;
use diacraft_opc::name::fold;

use super::lead::Lead;

/// The most characters of a page's name that a warning repeats.
const MAX_NAME_CHARS: usize = 80;

/// The rows a new part is given for its shapes, in order, with their ids, and the shapes written in its place when a `Rel` was given or changed.
#[derive(Default)]
pub(in crate::write) struct Carried {
    pub rows: Vec<(String, Lead)>,
    pub shapes: Option<ShapeList>,
    /// How many shapes are written without what their relationships lead to, since the drawing holds two things or more it may be ([`super::Led::Unclear`]).
    pub(super) unclear: usize,
}

impl Carried {
    /// The parts inside the package the rows lead to, folded.
    pub(in crate::write) fn reached(&self) -> impl Iterator<Item = String> + '_ {
        self.rows.iter().filter(|(_, lead)| !lead.external).map(|(_, lead)| fold(&lead.target))
    }

    /// What the save says of the shapes written without their objects: `what` the part is made for, a page or a master, and its name. `None` when there are none.
    pub(in crate::write) fn words(&self, what: &str, name: &str) -> Option<String> {
        let (shapes, was, their, one) = match self.unclear {
            0 => return None,
            1 => ("1 shape".to_owned(), "was", "its embedded object", "it"),
            n => (format!("{n} shapes"), "were", "their embedded objects", "each of them"),
        };
        let name: String = name.chars().take(MAX_NAME_CHARS).collect();
        Some(format!(
            "{shapes} of the {what} \"{name}\" {was} saved without {their}: more than one object fits {one}, and the drawing does not say which is the right one"
        ))
    }
}
