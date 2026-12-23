//! What the layers make of one shape ([`page_standing`](crate::draw::page::layers::page_standing)).

/// What the layers make of one shape ([`page_standing`](crate::draw::page::layers::page_standing)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    /// Every layer it is on is hidden: it is not drawn, and not selected.
    pub hidden: bool,
    /// Some layer it is on is locked: it is not selected, moved or edited.
    pub locked: bool,
    /// No layer it is on prints.
    pub off_paper: bool,
    /// No layer it is on lets others snap to it.
    pub no_snap: bool,
    /// No layer it is on lets a connector glue to it.
    pub no_glue: bool,
}

impl Standing {
    /// Whether the shape is as a shape on no layer is: nothing in it differs.
    pub fn is_plain(&self) -> bool {
        *self == Standing::default()
    }
}
