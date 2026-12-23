//! Which section a cell is in: its name and, for `Geometry`, its `IX`.

use super::Section;
use crate::sheet::name::SectionName;

/// Which section a cell is in: its name and, for `Geometry`, its `IX`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SectionKey {
    pub name: SectionName,
    pub ix: Option<u32>,
}

impl SectionKey {
    /// A key for the section `name`: give an `ix` for `Geometry`.
    pub fn new(name: &str, ix: Option<u32>) -> SectionKey {
        SectionKey { name: SectionName::new(name), ix }
    }

    /// Whether `section` is the one this key names: the same name and the same `IX`, exactly. A key with no `IX` names a section with
    /// none (every section but `Geometry`); it does not name the first `Geometry` section, which would merge a local `Geometry` 3
    /// with the master's `Geometry` 0.
    pub(super) fn matches(&self, section: &Section) -> bool {
        section.name == self.name && section.ix == self.ix
    }
}
