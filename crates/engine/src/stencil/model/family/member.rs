//! One master of a stencil's listing ([`StencilSpec::members`](crate::stencil::StencilSpec::members)(crate::stencil::StencilSpec::members)): a master of its own or one another stencil defines.

use super::Context;

/// One master of a stencil's listing ([`StencilSpec::members`](crate::stencil::StencilSpec::members)): a master of its own or one another stencil defines.
#[derive(Clone, Copy)]
pub(crate) struct Member {
    /// The id of the master.
    pub id: &'static str,
    /// What differs in this stencil.
    pub context: Option<&'static Context>,
}

impl Member {
    /// The master `id` as it is.
    pub(crate) const fn of(id: &'static str) -> Member {
        Member { id, context: None }
    }

    /// The master `id`, with what differs in this stencil.
    pub(crate) const fn with(id: &'static str, context: &'static Context) -> Member {
        Member { id, context: Some(context) }
    }
}
