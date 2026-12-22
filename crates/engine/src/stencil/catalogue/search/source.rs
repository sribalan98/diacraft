//! One stencil of the search.

use serde_json::Value;

use crate::stencil::StencilSpec;
use crate::stencil::bundled_rows::Bundled;
use crate::stencil::opened::OpenedStencil;

use super::{Group, name_key};

/// One stencil of the search.
pub(super) enum Source<'a> {
    Builtin(&'static StencilSpec, bool),
    /// A bundled stencil that is not open, read from the stencil index.
    Closed(&'static Bundled),
    File(&'a OpenedStencil),
}

impl Source<'_> {
    /// Where the stencil's group stands: the open stencils first and the closed ones after, each by the stencil's name; in one group a stencil
    /// DiaCraft ships before a stencil file of the same name, and two built-in stencils of one name by the folder that tells them apart. Two stencil files of one name stay in the
    /// order they were opened in, as the sort is stable.
    pub(super) fn order_key(&self) -> (bool, String, bool, String) {
        match self {
            Source::Builtin(spec, open) => (!*open, name_key(spec.name), false, name_key(&crate::stencil::title_in_list(spec))),
            Source::Closed(row) => (true, name_key(row.title), false, String::new()),
            Source::File(stencil) => (false, name_key(stencil.name()), stencil.bundled().is_none(), String::new()),
        }
    }

    /// The group the stencil's matches are listed in. A bundled stencil is listed as a stencil file is (`builtin` false), so its masters are named with the stencil's id, open or not.
    pub(super) fn group(&self, masters: Vec<Value>) -> Group {
        match self {
            Source::Builtin(spec, open) => {
                Group { id: spec.id.to_owned(), name: crate::stencil::title_in_list(spec), builtin: true, open: *open, masters }
            }
            Source::Closed(row) => Group { id: row.id.to_owned(), name: row.title.to_owned(), builtin: false, open: false, masters },
            Source::File(stencil) => Group { id: stencil.id().to_owned(), name: stencil.name().to_owned(), builtin: false, open: true, masters },
        }
    }
}
