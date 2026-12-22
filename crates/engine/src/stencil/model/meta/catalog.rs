//! What the catalogue holds of a master.

use crate::draw::actions::Dialog;
use crate::stencil::dress::FieldDef;

use super::{ActionRow, Pattern, Sizes, UserRow};

/// What the catalogue holds of a master.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Catalog {
    pub sizes: Sizes,
    /// The Shape Data rows, which the master's dress writes (`dress::Dress::data` names the same table).
    pub data: &'static [FieldDef],
    pub actions: &'static [ActionRow],
    pub user: &'static [UserRow],
    /// The layers a drop puts the shape on, as the source names them. Data only: the drop applies them where a task builds it.
    pub layers: &'static [&'static str],
    /// The connection points the source gives, where they are not as DiaCraft's own masters have them.
    pub points: Points,
    /// What no source says yet, in words.
    pub unknown: &'static [&'static str],
    /// The dialog a drop a person makes asks for (`draw::actions`); `None` for none.
    pub on_drop: Option<Dialog>,
    /// The report a drop of the master runs in place of placing a shape (`crate::report`): `Some(&report::DOOR_SCHEDULE)` on a
    /// report master; `None` for every other master.
    pub report: Option<&'static crate::report::Report>,
    /// What the master is as a pattern: a fill pattern or a line pattern, with its mode, which the master's `PatternFlags` says; `None` for a master that is no pattern.
    pub pattern: Option<Pattern>,
}

/// Which rules the catalogue's tests hold a master's connection points to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Points {
    /// DiaCraft's: at least four on a two-dimensional master, each on the outline and facing away from it, none on a one-dimensional one.
    Ours,
    /// What the master's source gives: this many, wherever it puts them (the master's own tests hold their places).
    Observed(u16),
}

impl Catalog {
    /// An entry that holds nothing: the base of a family's table.
    pub(crate) const NONE: Catalog = Catalog {
        sizes: Sizes::Own,
        data: &[],
        actions: &[],
        user: &[],
        layers: &[],
        points: Points::Ours,
        unknown: &[],
        on_drop: None,
        report: None,
        pattern: None,
    };
}
