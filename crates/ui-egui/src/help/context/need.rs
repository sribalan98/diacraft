//! A place of the window that needs a row of the help map: any of `any_of` will do (a control's own row or its group's), and the first names it.

use super::{Place, place_text};

/// A place of the window that needs a row of the help map: any of `any_of` will do (a control's own row or its group's), and the first names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub any_of: Vec<String>,
}

impl Need {
    pub fn name(&self) -> &str {
        self.any_of.first().map_or("", String::as_str)
    }

    pub(super) fn one(place: &Place) -> Need {
        Need { any_of: vec![place_text(place)] }
    }
}
