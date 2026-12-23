//! Which display groups a sheet shows (settled;  `docs/commands/sheet.md` lists the groups of each kind of sheet).
//!
//! A shape shows every group of a shape but **1-D Endpoints** only on a one-dimensional shape, **Alignment** and **Text Transform**
//! only when one of their cells is there, **Group Properties** only on a group, **Foreign Image Info** only on a foreign object and
//! **Layer Membership** only when the shape holds it; Glue Info and Image Properties show on every shape. A page's sheet adds Ruler &
//! Grid, a style Style Properties and Group Properties. "Holds a cell of" is the sheet's **own** cells; an inherited cell counts only
//! for Alignment, Text Transform, Layer Membership and the one-dimensional shape, the **probes** ([`Counts::probes`](super::Counts)): at most 18
//! cells looked up whatever the sheet holds, so that listing the sections costs no cell of the rows. `all: true` shows the groups of the sheet's own
//! kind that these rules leave out.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Resolver, ShapeType, Sheet, SheetKind, SheetRef, display_group};

use super::Counts;

/// The cells of Alignment, of Text Transform and of Layer Membership: the three groups a shape shows when it has one, own or inherited.
const ALIGNMENT: [&str; 6] = ["AlignBottom", "AlignCenter", "AlignLeft", "AlignMiddle", "AlignRight", "AlignTop"];
const TEXT_TRANSFORM: [&str; 7] = ["TxtAngle", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtPinX", "TxtPinY", "TxtWidth"];
const END_POINTS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// What decides which display groups a sheet shows.
#[derive(Debug)]
pub(crate) struct Facts {
    pub kind: SheetKind,
    /// A master's page sheet (a page's has Ruler & Grid, a master's does not).
    pub master_page: bool,
    pub group: bool,
    pub foreign: bool,
    pub one_d: bool,
    pub alignment: bool,
    pub text_transform: bool,
    pub layer_member: bool,
    /// The display groups the sheet's own cells belong to.
    pub held: HashSet<&'static str>,
}

impl Facts {
    /// The facts of `sheet`, whose own sheet is `local`. A shape's facts take at most 18 probes through the resolver.
    pub(crate) fn of(res: &Resolver<'_>, sheet: &SheetRef, local: &Sheet, counts: &mut Counts) -> Facts {
        let kind = SheetKind::of(sheet);
        let held: HashSet<&'static str> = local.cells.keys().filter_map(|name| display_group(name.as_str())).collect();
        let mut facts = Facts {
            kind,
            master_page: matches!(sheet, SheetRef::Master(_)),
            group: false,
            foreign: false,
            one_d: false,
            alignment: false,
            text_transform: false,
            layer_member: false,
            held,
        };
        if let SheetRef::Shape(at) = sheet {
            if let Some(shape) = res.shape(at) {
                facts.group = shape.kind == ShapeType::Group;
                facts.foreign = shape.kind == ShapeType::Foreign || shape.foreign.is_some();
            }
            let mut probe = |name: &str| {
                counts.probes = counts.probes.saturating_add(1);
                res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some())
            };
            facts.one_d = END_POINTS.iter().all(|name| probe(name));
            facts.alignment = ALIGNMENT.iter().any(|name| probe(name));
            facts.text_transform = TEXT_TRANSFORM.iter().any(|name| probe(name));
            facts.layer_member = probe("LayerMember");
        }
        facts
    }
}

/// Whether the display group `label` shows on the sheet the facts describe.
pub(crate) fn group_shown(label: &str, f: &Facts, all: bool) -> bool {
    let held = f.held.contains(label);
    match label {
        "Document Properties" => f.kind == SheetKind::Document || held,
        "Style Properties" => f.kind == SheetKind::Style || held,
        "Page Properties" | "Page Layout" | "Print Properties" => f.kind == SheetKind::Page || held,
        "Ruler & Grid" => (f.kind == SheetKind::Page && !f.master_page) || held,
        _ => match f.kind {
            SheetKind::Shape => match label {
                "1-D Endpoints" => f.one_d || all,
                "Alignment" => f.alignment || all,
                "Group Properties" => f.group || all,
                "Foreign Image Info" => f.foreign || all,
                "Text Transform" => f.text_transform || all,
                "Layer Membership" => f.layer_member || all,
                _ => true,
            },
            SheetKind::Style if label == "Group Properties" => true,
            SheetKind::Page | SheetKind::Document | SheetKind::Style => held || all,
        },
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/sheetview/show/tests.rs"]
mod tests;
