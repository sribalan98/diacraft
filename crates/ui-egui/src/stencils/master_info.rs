//! One master of a stencil.

use crate::stencils::tile_ends::Ends;

use super::{Home, PatternUse};

/// One master of a stencil.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterInfo {
    /// What `shape.drop` takes as `master`.
    pub id: String,
    pub name: String,
    /// The default size in inches.
    pub width: f64,
    pub height: f64,
    /// A one-dimensional connector; zero height is intentional.
    pub one_d: bool,
    /// Whether the AutoConnect strip may offer it: `stencil.list`'s `autoconnect`, false for a part of a structure and a master of a stencil that does not feed the strip;
    /// true when the list says nothing.
    pub autoconnect: bool,
    /// Whether its drop is put in a structure (`stencil.list`'s `part`: a Swimlane, a Separator, a stencil file's master typed `Container` or `List`): let go on an AutoConnect
    /// arrow, it is dropped as any drop of it is, and joined to nothing.
    pub part: bool,
    /// Whether its drop runs a report and places no shape of its own (`stencil.list`'s `report`): its tile is its own figure, and the report is never run for it.
    pub report: bool,
    /// The id of the stencil file it is in, which `shape.drop` takes as `stencil`; `None` for a built-in stencil.
    pub stencil: Option<String>,
    /// The built-in stencil a drop of it names as `stencil`, where its membership there differs (`stencil.list`'s `member_of`); `None` for any other master.
    pub member_of: Option<String>,
    /// Whether the engine says it has an icon (`stencil.list`'s `icon` is not null).
    pub icon: bool,
    /// The stencil the master is in, for a master listed in a stencil that gathers the masters of several (the Quick Shapes stencil and the search results): the heading it stands
    /// under and the stencil an Add to Quick Shapes names. `None` for a master listed in its own stencil.
    pub home: Option<Home>,
    /// The line ends and the pattern of a one-dimensional master of the engine's own (`stencil.list`'s `ends`), which its tile draws; `None` where the list says none.
    pub ends: Option<Ends>,
    /// What the master says of itself (`Prompt`, or a list's `prompt`): the tile's accessible description.
    pub prompt: Option<String>,
    /// What the master is as a pattern (`stencil.list`'s `pattern`): its patterns join the end of the Format Shape pane's pattern list or dash list while its stencil is
    /// open. `None` for a master that is no pattern.
    pub pattern: Option<PatternUse>,
}

impl MasterInfo {
    /// Whether the tile draws the master's line ends and pattern (`tile_ends.rs`): a master of the engine's own that is one-dimensional, a connector or a figure drawn
    /// along a line. A one-dimensional master of a stencil file keeps its own outline, whatever direction it has, and its list gives it no ends.
    pub fn directed_preview(&self) -> bool {
        self.stencil.is_none() && self.one_d
    }

    /// What the figures and icons of masters are kept by, and what tells a tile apart: the master's id, for a stencil file the stencil's as well, and for a built-in master listed with a
    /// membership of its own (`member_of`) that stencil's: a search lists a master that two stencils share once for each, and the two tiles are two.
    pub fn key(&self) -> String {
        match (&self.stencil, &self.member_of) {
            (Some(stencil), _) => format!("{stencil}\u{1}{}", self.id),
            (None, Some(member_of)) => format!("{member_of}\u{2}{}", self.id),
            (None, None) => self.id.clone(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/master_info/tests.rs"]
mod tests;
