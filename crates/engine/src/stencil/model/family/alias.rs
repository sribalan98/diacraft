//! A name a master is also found by (ours): an imported or former display name, or a former id.

/// A name a master is also found by (ours): an imported or former display name, or a former id. A drop, a lookup and the saved Quick Shapes take it, and the master a drawing
/// holds is never changed by it. The order of a lookup is the ids and names of the masters that are shown, then the aliases, then the hidden masters.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Alias {
    /// What the caller writes, compared as an id or a name is (letter case aside, a space and a hyphen as an underscore).
    pub key: &'static str,
    /// The id of the master it means.
    pub master: &'static str,
    /// The one stencil the alias holds in (a master that moved: found where it was); `None` everywhere.
    pub stencil: Option<&'static str>,
    /// Whether a search reads the key as words of the master (a name is, an id is not).
    pub searched: bool,
}

impl Alias {
    /// An imported or former display name.
    pub(crate) const fn name(key: &'static str, master: &'static str) -> Alias {
        Alias { key, master, stencil: None, searched: true }
    }

    /// A former or additional id.
    pub(crate) const fn id(key: &'static str, master: &'static str) -> Alias {
        Alias { key, master, stencil: None, searched: false }
    }

    /// The alias held in the stencil `stencil` only.
    pub(crate) const fn in_stencil(self, stencil: &'static str) -> Alias {
        Alias { stencil: Some(stencil), ..self }
    }
}
