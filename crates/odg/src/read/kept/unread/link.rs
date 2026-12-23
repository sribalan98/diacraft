//! A container on the way to what is kept: its name as written and, for a master page, the attribute that says which one.

use diacraft_container::xml::El;

/// A container on the way to what is kept: its name as written and, for a master page, the attribute that says which one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Link<'a> {
    pub name: &'a str,
    pub id: Option<(&'a str, &'a str)>,
}

impl<'a> Link<'a> {
    /// A container known by its name alone.
    pub(crate) fn of(el: &'a El) -> Link<'a> {
        Link { name: el.name.as_str(), id: None }
    }
}
