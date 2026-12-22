//! The rows a new part is given for its shapes, in order, with their ids, and the shapes written in its place when a `Rel` was given or changed.

use diacraft_doc::ShapeList;
use diacraft_opc::name::fold;

use super::lead::Lead;

/// The rows a new part is given for its shapes, in order, with their ids, and the shapes written in its place when a `Rel` was given or changed.
#[derive(Default)]
pub(in crate::write) struct Carried {
    pub rows: Vec<(String, Lead)>,
    pub shapes: Option<ShapeList>,
}

impl Carried {
    /// The parts inside the package the rows lead to, folded.
    pub(in crate::write) fn reached(&self) -> impl Iterator<Item = String> + '_ {
        self.rows.iter().filter(|(_, lead)| !lead.external).map(|(_, lead)| fold(&lead.target))
    }
}
