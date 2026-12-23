//! A stencil: a named list of masters.

use std::sync::LazyLock;

use super::LEGACY_STENCILS;
use super::catalogue;
use super::{Folder, MASTERS, MasterSpec, Member, family, flowchart, names, shipped_among, tree};

/// The id and the name of the stencil.
pub(crate) const STENCIL_ID: &str = "basic";

/// The stencil's name, as the Shapes window shows it.
pub const STENCIL_NAME: &str = names::stencil("basic");

/// The id of the flowchart stencil.
pub(crate) const FLOWCHART_ID: &str = "flowchart";

/// The flowchart stencil's name, as the Shapes window shows it.
pub const FLOWCHART_NAME: &str = names::stencil("flowchart");

/// The id of the Arrow Shapes stencil, which does not feed the AutoConnect strip.
pub(super) const ARROWS_ID: &str = "arrows";

/// Basic Shapes, of the basic set.
pub(super) const BASIC_STENCIL: StencilSpec = StencilSpec::new(STENCIL_ID, STENCIL_NAME, &tree::GENERAL, &MASTERS, true).quick(&[
    "rectangle",
    "square",
    "circle",
    "ellipse",
    "right_triangle",
    "triangle",
    "rotated_triangle",
    "pentagon",
]);

/// Basic Flowchart Shapes, of the basic set.
pub(super) const FLOWCHART_STENCIL: StencilSpec = StencilSpec::new(FLOWCHART_ID, FLOWCHART_NAME, &tree::FLOWCHART, &flowchart::FLOWCHART, true)
    .quick(&["process", "decision", "predefined_process", "terminator", "document", "data"]);

/// **Every stencil the project registers**, in the order the Shapes window lists them: the stencils of the first batches ([`LEGACY_STENCILS`]) and then each family's (`family::FAMILIES`).
/// A stencil with no masters is not shipped ([`StencilSpec::shipped`]): nothing reads it but `registered`, which the catalogue's own tests use.
pub(super) static ALL_STENCILS: LazyLock<Vec<StencilSpec>> =
    LazyLock::new(|| LEGACY_STENCILS.iter().chain(family::FAMILIES.iter().flat_map(|f| f.stencils.iter())).copied().collect());

/// A stencil: a named list of masters. A family writes one with `StencilSpec::closed` and the words it needs more (`also`, `quick`, `members`).
#[derive(Clone, Copy)]
pub struct StencilSpec {
    /// A lowercase word: `flowchart`.
    pub id: &'static str,
    /// As the Shapes window shows it.
    pub name: &'static str,
    /// The folder of More Shapes it stands in (ours): a category of [`tree`], or a folder inside one. It names the stencil's category.
    pub folder: &'static Folder,
    /// The other folders it stands in too: the same stencil under another path, opened once.
    pub(super) also: &'static [&'static Folder],
    pub(super) masters: &'static [MasterSpec],
    /// Open in a new session: true for the seven stencils of the first batches, false for the new ones (a template opens its own).
    pub default_open: bool,
    /// The Quick Shapes of a drawing that set none, by master id and in order; `None` for the rule.
    pub(super) quick: Option<&'static [&'static str]>,
    /// The listing of a stencil that lists masters of another; empty for a stencil that lists its own.
    pub(crate) members: &'static [Member],
}

impl StencilSpec {
    pub(crate) const fn new(
        id: &'static str,
        name: &'static str,
        folder: &'static Folder,
        masters: &'static [MasterSpec],
        default_open: bool,
    ) -> StencilSpec {
        StencilSpec { id, name, folder, also: &[], masters, default_open, quick: None, members: &[] }
    }

    /// A stencil closed in a new session.
    pub(crate) const fn closed(id: &'static str, name: &'static str, folder: &'static Folder, masters: &'static [MasterSpec]) -> StencilSpec {
        StencilSpec::new(id, name, folder, masters, false)
    }

    /// The stencil also listed under these folders.
    pub(crate) const fn also(self, folders: &'static [&'static Folder]) -> StencilSpec {
        StencilSpec { also: folders, ..self }
    }

    /// The stencil with its own default Quick Shapes: the masters of these ids, in order, at most [`quick::MAX_QUICK_PER_STENCIL`](super::catalogue::quick::MAX_QUICK_PER_STENCIL); an empty list is a default of none.
    pub(crate) const fn quick(self, ids: &'static [&'static str]) -> StencilSpec {
        StencilSpec { quick: Some(ids), ..self }
    }

    /// The stencil listing these masters, in this order: its own and those another stencil defines.
    #[cfg_attr(
        not(any(feature = "stencil-tables", test)),
        expect(
            dead_code,
            reason = "the vocabulary the families of 0.2.6 are written in: the stencils that list another's masters are behind the `stencil-tables` feature, and a build without it and without tests has no other caller"
        )
    )]
    pub(crate) const fn members(self, members: &'static [Member]) -> StencilSpec {
        StencilSpec { members, ..self }
    }

    /// The category More Shapes files it under (ours): the name of the folder at the top of [`StencilSpec::folder`], the words of the template categories
    /// (`General`, `Flowchart`) and `Software and Database`.
    pub(super) fn category(&self) -> &'static str {
        self.folder.category().name
    }

    /// The folders More Shapes lists the stencil in besides [`StencilSpec::folder`].
    pub(super) fn also_in(&self) -> &'static [&'static Folder] {
        self.also
    }

    /// The default Quick Shapes the stencil names, if it names them.
    pub(crate) fn default_quick(&self) -> Option<&'static [&'static str]> {
        self.quick
    }

    /// Whether a listing offers the stencil: it is shipped and lists a master a person can see. A stencil of hidden masters alone is in no list of More Shapes.
    pub fn offered(&self) -> bool {
        self.shipped() && self.listed().any(|m| !m.is_hidden())
    }

    /// The masters the stencil defines, in the order the Shapes window lists them when it lists no others ([`StencilSpec::listed`]).
    pub fn masters(&self) -> &'static [MasterSpec] {
        self.masters
    }

    /// The masters the stencil lists, in order: its own, or the members it names.
    pub fn listed(&self) -> impl ExactSizeIterator<Item = &'static MasterSpec> + Clone + use<> {
        catalogue::current().listed(self)
    }

    /// How many masters the stencil lists that a person sees.
    pub(crate) fn shown_masters(&self) -> usize {
        self.listed().filter(|m| !m.is_hidden()).count()
    }

    /// Whether the stencil has masters. One that has none is registered and not shipped: no command, query or listing reaches it.
    pub fn shipped(&self) -> bool {
        !self.masters.is_empty() || !self.members.is_empty()
    }

    /// Whether the AutoConnect strip takes masters from this stencil: every built-in one but Arrow Shapes ("Not all stencils feed it (the Arrow Shapes
    /// stencil does not)"). The rule the strip follows is `stencil/catalogue/quick.rs`.
    pub(super) fn feeds_strip(&self) -> bool {
        self.id != ARROWS_ID
    }
}

/// The stencils among [`ALL_STENCILS`] that are shipped: the filter is made once.
pub(super) fn shipped_stencils() -> &'static [StencilSpec] {
    static SHIPPED: LazyLock<Vec<StencilSpec>> = LazyLock::new(|| shipped_among(&ALL_STENCILS));
    SHIPPED.as_slice()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/stencil/stencil_spec/tests.rs"]
mod tests;
