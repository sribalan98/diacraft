//! The Icons stencils: Accessibility, Body Parts, Bugs, Holidays, Landscape, Process and Puzzles and Games, 160 masters in seven stencils under More
//! Shapes > Icons, series 1030 to 1036 (`/`).
//!
//! The rules are (S-R2, S-R7: 97 masters draw a Tabler Icons outline icon, MIT, from `stencil::icon_data`, which `cargo
//! xtask icons` imports from the pinned files of `assets/icons/tabler/`, and 63 draw DiaCraft's own picture in the set's stroke style, `own/`; no
//! icon of an older set, no application art and no brand mark), (S-R3 to S-R5: a group of the glyph and its outline form),
//! (S-R2, [`masters::ALIASES`]) and (S-R2). [`masters`] is written from the specs, [`art`] holds what each
//! master draws and the pen of the own drawings, and [`build`] is the finisher.

pub(in crate::stencil) mod art;
pub(in crate::stencil) mod build;
mod masters;

mod own {
    pub(in crate::stencil) mod body;
    pub(in crate::stencil) mod bugs;
    pub(in crate::stencil) mod games;
    pub(in crate::stencil) mod holidays;
    pub(in crate::stencil) mod landscape;
}

use diacraft_doc::Shape;

use crate::draw::actions::{Behaviour, Literal, Local};
use crate::stencil::family::Family;
use crate::stencil::meta::{ActionRow, Catalog, Points, Sizes, UserRow, UserValue, mm};
use crate::stencil::{MasterSpec, More, Outline, StencilSpec, TextBox, Units, names, pt, tree};
use art::Art;

/// The series of the first stencil: the family holds 1030 to 1036 of its band, 1030 to 1059.
const FIRST_SERIES: u16 = 1030;

/// Every master is shown and wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// The four connection points at the middles of the right, left, top and bottom sides, with no direction (S-R4).
static POINTS: [crate::stencil::Point; 4] = [pt(1.0, 0.5, 0.0, 0.0), pt(0.0, 0.5, 0.0, 0.0), pt(0.5, 1.0, 0.0, 0.0), pt(0.5, 0.0, 0.0, 0.0)];

/// The outline of a picture: a group, whose two members the finisher makes.
const PICTURE: Outline = Outline::Group { members: &[], text: TextBox::FULL };

const MM_PER_INCH: f64 = 25.4;

/// The two drawing-mode items (S-R4): a choice of `User.Monoline`, Solid Line checked on drop.
static ACTIONS: [ActionRow; 2] = [
    ActionRow::new("SolidLine", "Solid Line").checked().does(Behaviour::Choose { cell: Local::User("Monoline"), value: Literal::Bool(false) }),
    ActionRow::new("Monoline", "Monoline").does(Behaviour::Choose { cell: Local::User("Monoline"), value: Literal::Bool(true) }),
];

/// The `User` rows (S-R4): the drawing mode, false on drop, and the reference's lock on points of the person's own.
static USER: [UserRow; 2] = [
    UserRow { name: "Monoline", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvDisableCustomConnectionPoints", value: UserValue::Formula("TRUE") },
];

/// What no source says of these masters (S-R4, S-R5).
static UNKNOWN: [&str; 4] = [
    "the US size (no US file is known; the metric size drops in both units)",
    "what the Solid Line and Monoline items do in the reference: DiaCraft fills or leaves open the picture's closed shapes",
    "which two masters of the batch leave the person's own connection points allowed",
    "the least size and what a double-click does",
];

/// The seven stencils, in the order of the specs.
static STENCILS: [StencilSpec; 7] = [
    stencil("icons-accessibility", &masters::ACCESSIBILITY, &masters::ACCESSIBILITY_QUICK),
    stencil("icons-body-parts", &masters::BODY_PARTS, &masters::BODY_PARTS_QUICK),
    stencil("icons-bugs", &masters::BUGS, &masters::BUGS_QUICK),
    stencil("icons-holidays", &masters::HOLIDAYS, &masters::HOLIDAYS_QUICK),
    stencil("icons-landscape", &masters::LANDSCAPE, &masters::LANDSCAPE_QUICK),
    stencil("icons-process", &masters::PROCESS, &masters::PROCESS_QUICK),
    stencil("icons-games", &masters::GAMES, &masters::GAMES_QUICK),
];

/// The registration of the family: its stencils follow the earlier ones in More Shapes, in the Icons category.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &masters::STENCIL_NAMES,
    master_names: &masters::MASTER_NAMES,
    series: &masters::SERIES,
    catalog: &masters::CATALOG,
    aliases: &masters::ALIASES,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// The descriptor of one master: its id, identity and size on drop in millimetres.
const fn icon(id: &'static str, identity: (u16, u16), width_mm: f64, height_mm: f64) -> MasterSpec {
    MasterSpec {
        identity,
        id,
        name: names::in_table(&masters::MASTER_NAMES, id),
        width: width_mm / MM_PER_INCH,
        height: height_mm / MM_PER_INCH,
        outline: PICTURE,
        points: &POINTS,
        more: &PLAIN,
    }
}

/// What the catalogue knows of a master of `width` by `height` millimetres.
const fn catalog(width: f64, height: f64) -> Catalog {
    Catalog {
        sizes: Sizes::Observed { us: None, metric: Some(mm(width, height)) },
        actions: &ACTIONS,
        user: &USER,
        points: Points::Observed(4),
        unknown: &UNKNOWN,
        ..Catalog::NONE
    }
}

const fn stencil(id: &'static str, held: &'static [MasterSpec], quick: &'static [&'static str]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&masters::STENCIL_NAMES, id), &tree::ICONS, held).quick(quick)
}

/// The art of the stencil of `series`, in the order of its ordinals.
fn arts(series: u16) -> Option<&'static [Art]> {
    Some(match series.checked_sub(FIRST_SERIES)? {
        0 => &masters::ACCESSIBILITY_ART,
        1 => &masters::BODY_PARTS_ART,
        2 => &masters::BUGS_ART,
        3 => &masters::HOLIDAYS_ART,
        4 => &masters::LANDSCAPE_ART,
        5 => &masters::PROCESS_ART,
        6 => &masters::GAMES_ART,
        _ => return None,
    })
}

/// The art of a master of this family, by its identity; `None` for any other master.
fn art_of(spec: &MasterSpec) -> Option<&'static Art> {
    let (series, at) = spec.identity;
    let held = STENCILS.get(usize::from(series.checked_sub(FIRST_SERIES)?))?.masters();
    let place = usize::from(at.checked_sub(1)?);
    held.get(place).filter(|m| m.id == spec.id)?;
    arts(series)?.get(place)
}

/// The finisher: the picture, line, locks and caption of a master of this family. Any other family's master is left as it is.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(art) = art_of(spec) {
        build::finish(&art.glyph(), spec.size_in(units), shape);
    }
}

/// The search words of a master of this family (M1, ours), by its id.
fn keywords(id: &str) -> &'static str {
    masters::WORDS.iter().find(|(known, _)| *known == id).map_or("", |(_, words)| words)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_icons/tests.rs"]
mod tests;
