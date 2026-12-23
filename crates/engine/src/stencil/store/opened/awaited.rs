//! A bundled stencil whose file the browser has not given yet: the drawing names it, or a person asked for it.

use serde_json::{Value, json};

use crate::stencil::bundled_rows;

/// A bundled stencil whose file the browser has not given yet: the drawing names it, or a person asked for it. The window lists it by its title, with "Loading…" or
/// the failure where its shapes will be, until the file is here and it is opened ([`crate::Session::open_arrived_stencils`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Awaited {
    pub(super) row: &'static str,
    /// The stencils listed before it: it is opened after the last of them that is open then, and first when none is.
    pub(super) before: Vec<&'static str>,
    /// What the open of the drawing said of it in its warnings, which stops being true once it is open.
    pub(super) note: Option<String>,
}

impl Awaited {
    /// The stencil's id.
    pub fn id(&self) -> &'static str {
        self.row
    }

    /// The stencils listed before it, in their order.
    pub fn before(&self) -> &[&'static str] {
        &self.before
    }

    /// What the open of the drawing said of it in its warnings.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// What a listing says of it while its file is not here: as a bundled stencil is listed, with no master (the index holds how many there are, and not which).
    pub fn listing(&self) -> Option<Value> {
        let row = bundled_rows::find(self.row)?;
        let mut listing = bundled_rows::listing_json(row);
        if let Some(map) = listing.as_object_mut() {
            map.insert("masters".to_owned(), Value::Array(Vec::new()));
            map.insert("masters_total".to_owned(), json!(row.masters));
        }
        Some(listing)
    }
}
