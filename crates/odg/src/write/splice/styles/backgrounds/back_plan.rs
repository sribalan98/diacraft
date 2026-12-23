//! What a save of a drawing with background pages does to `styles.xml` and to the pages' master page names.

use super::super::super::super::styling::stylemap::Op;
use crate::read::values::units::LenUnit;
use crate::write::Entries;
use crate::write::splice::styles::backgrounds::NewLayout;
use crate::write::splice::styles::backgrounds::NewMaster;
use std::collections::{HashMap, HashSet};

/// What a save of a drawing with background pages does to `styles.xml` and to the pages' master page names.
#[derive(Debug, Default)]
pub(crate) struct BackPlan {
    pub masters: Vec<NewMaster>,
    pub layouts: Vec<NewLayout>,
    /// The master pages taken out, by place among the styles part's, ascending: those written again and those no longer needed.
    pub removed: Vec<usize>,
    /// Those of them that are gone for good, whose pictures and styles go with them.
    pub gone: Vec<usize>,
    /// A master page that is to name another page layout.
    pub relayout: Vec<(usize, String)>,
    /// A page layout edited where it is.
    pub layout_ops: Vec<(String, Vec<Op>, LenUnit)>,
    /// The master page a `draw:page` of the file names after the save, by its place in the content part's scan.
    pub pages: Vec<(usize, String)>,
    /// The master page each page the model added names, by its place in the model.
    pub added: HashMap<usize, String>,
    /// The places in the model of the foreground pages the plan places.
    pub handled: HashSet<usize>,
    /// The places in the model of the pages of the file that name another master page after the save.
    pub repointed: HashSet<usize>,
    /// The page layouts a master page named before the save and no master page names after it: they are taken out.
    pub dead_layouts: Vec<String>,
    /// What DiaCraft's document file says of the master pages.
    pub entries: Entries,
}

impl BackPlan {
    pub(crate) fn any(&self) -> bool {
        !self.masters.is_empty()
            || !self.layouts.is_empty()
            || !self.removed.is_empty()
            || !self.relayout.is_empty()
            || !self.dead_layouts.is_empty()
            || !self.layout_ops.is_empty()
            || !self.pages.is_empty()
    }
}
