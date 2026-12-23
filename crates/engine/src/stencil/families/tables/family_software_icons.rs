//! The software icon and cursor stencils: Cursors, Common Icons and Web and Media Icons in Software and Database > Software, and Common Icons, Web
//! and Media Icons and Cursors and Gestures in Software and Database > Wireframe: 203 masters in six stencils, series 820 to 825
//!
//! The rules are (each spec's R6 and M18: 188 masters draw a Tabler Icons outline icon, MIT, from
//! `stencil::icon_data`, which `cargo xtask icons` imports from `assets/icons/tabler/`, and 15 DiaCraft's own picture in the set's stroke style,
//! [`own`]; no icon of an operating system, no application art and no brand mark), ([`group`]),
//! (M13), (M6), (M11). [`masters`] is written from the specs,
//! [`art`] says what each master draws and [`build`] is the finisher.

mod art;
mod build;
mod group;
mod masters;
mod own;

use diacraft_doc::Shape;

use crate::stencil::family::Family;
use crate::stencil::meta::{ActionRow, Catalog, Points, Sizes, UserRow, UserValue, mm};
use crate::stencil::{MasterSpec, More, Outline, Point, StencilSpec, Units, names, pt, tree};
use art::Pic;

/// The series of the first stencil: the family holds 820 to 825 of its band, 820 to 839.
const FIRST_SERIES: u16 = 820;

/// Every master is shown and wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// The one connection point of an icon of the Software folder, in its middle, with no direction.
pub(in crate::stencil) static MIDDLE: [Point; 1] = [pt(0.5, 0.5, 0.0, 0.0)];
/// No connection point: the cursors and the Wireframe masters.
pub(in crate::stencil) static NONE: [Point; 0] = [];

/// The placeholder outline of a picture, its box: the finisher writes its geometry in its place.
const PICTURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

const MM_PER_INCH: f64 = 25.4;

/// What no source says of a cursor of the Software folder.
static CURSOR_UNKNOWN: [&str; 4] = [
    "the US size (no US file is known; the metric size drops in both units)",
    "what the Cursor Type items do (they are shown greyed, the master's own kind ticked)",
    "what Reset Cursor Size does in the reference: DiaCraft sets the shape back to its size on drop",
    "the members of the reference's group, which DiaCraft does not copy: its group is of its own parts",
];

/// What no source says of an icon of the Software folder.
static ICON_UNKNOWN: [&str; 3] = [
    "the US size (no US file is known; the metric size drops in both units)",
    "the shape's menu, which the tester's run did not capture",
    "the width of the label: DiaCraft's block is 1 in wide on the master's paper, the observed one a third of the icon",
];

/// What no source says of a Wireframe master.
static WIREFRAME_UNKNOWN: [&str; 5] = [
    "the US size (no US file is known; the metric size drops in both units)",
    "what a drag of the Reposition Text handle does beyond moving the text",
    "the shape's menu, which the tester's run did not capture, and what its observed items do",
    "the stencil's Quick Shapes (no divider was seen): DiaCraft offers its first four masters",
    "the members of the reference's group, which DiaCraft does not copy: its group is of its own parts",
];

/// The `User` row of an icon of the Software folder.
static ICON_USER: [UserRow; 1] = [UserRow { name: "msvShapeCategories", value: UserValue::Text("Icon") }];

/// The six stencils, in the order of the specs.
static STENCILS: [StencilSpec; 6] = [
    StencilSpec::closed("ui-cursors", names::in_table(&masters::STENCIL_NAMES, "ui-cursors"), &tree::SOFTWARE_SOFTWARE, &masters::CURSORS)
        .quick(&masters::CURSORS_QUICK),
    StencilSpec::closed("ui-common-icons", names::in_table(&masters::STENCIL_NAMES, "ui-common-icons"), &tree::SOFTWARE_SOFTWARE, &masters::COMMON)
        .quick(&masters::COMMON_QUICK),
    StencilSpec::closed(
        "ui-web-media-icons",
        names::in_table(&masters::STENCIL_NAMES, "ui-web-media-icons"),
        &tree::SOFTWARE_SOFTWARE,
        &masters::WEB_MEDIA,
    )
    .quick(&masters::WEB_MEDIA_QUICK),
    StencilSpec::closed(
        "wireframe-common-icons",
        names::in_table(&masters::STENCIL_NAMES, "wireframe-common-icons"),
        &tree::WIREFRAME,
        &masters::WIRE_COMMON,
    ),
    StencilSpec::closed(
        "wireframe-web-media-icons",
        names::in_table(&masters::STENCIL_NAMES, "wireframe-web-media-icons"),
        &tree::WIREFRAME,
        &masters::WIRE_WEB_MEDIA,
    ),
    StencilSpec::closed(
        "wireframe-cursors-gestures",
        names::in_table(&masters::STENCIL_NAMES, "wireframe-cursors-gestures"),
        &tree::WIREFRAME,
        &masters::WIRE_CURSORS,
    ),
];

/// What the finisher needs of each stencil, in the order of [`STENCILS`].
static HELD: [Held; 6] = [
    Held { kind: Kind::Cursor, grouped: true, art: &masters::CURSORS_ART, below: &[], obj_types: &masters::CURSORS_OBJ_TYPE },
    Held { kind: Kind::Icon, grouped: false, art: &masters::COMMON_ART, below: &[], obj_types: &[] },
    Held { kind: Kind::Icon, grouped: false, art: &masters::WEB_MEDIA_ART, below: &[], obj_types: &[] },
    Held { kind: Kind::Wireframe, grouped: true, art: &masters::WIRE_COMMON_ART, below: &masters::WIRE_COMMON_BELOW, obj_types: &[] },
    Held { kind: Kind::Wireframe, grouped: true, art: &masters::WIRE_WEB_MEDIA_ART, below: &masters::WIRE_WEB_MEDIA_BELOW, obj_types: &[] },
    Held { kind: Kind::Wireframe, grouped: true, art: &masters::WIRE_CURSORS_ART, below: &masters::WIRE_CURSORS_BELOW, obj_types: &[] },
];

/// The registration of the family: its stencils follow the earlier ones in More Shapes, in Software and Database's folders Software and Wireframe.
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

/// How the finisher dresses the masters of a stencil.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::stencil) enum Kind {
    /// A cursor of the Software folder.
    Cursor,
    /// An icon of the Software folder.
    Icon,
    /// A master of the Wireframe folder.
    Wireframe,
}

/// A stencil of the family: its descriptor, the art of its masters and how they are dressed.
struct Held {
    kind: Kind,
    /// Whether its masters are groups of their own parts: the cursors and the Wireframe folder's masters.
    grouped: bool,
    art: &'static [Pic],
    /// Where a Wireframe master's text and its handle sit below it, as a share of its height, by master; empty for the Software folder.
    below: &'static [f64],
    /// `ObjType` by master, 0 where none is written; empty where no master of the stencil states one.
    obj_types: &'static [u8],
}

/// The descriptor of one master: its id, identity, size on drop in millimetres and points.
const fn icon(id: &'static str, identity: (u16, u16), width_mm: f64, height_mm: f64, points: &'static [Point]) -> MasterSpec {
    MasterSpec {
        identity,
        id,
        name: names::in_table(&masters::MASTER_NAMES, id),
        width: width_mm / MM_PER_INCH,
        height: height_mm / MM_PER_INCH,
        outline: PICTURE,
        points,
        more: &PLAIN,
    }
}

/// What the catalogue knows of a cursor of `width` by `height` millimetres, with its menu and `User` rows.
const fn cursor(width: f64, height: f64, actions: &'static [ActionRow], user: &'static [UserRow]) -> Catalog {
    Catalog {
        sizes: Sizes::Observed { us: None, metric: Some(mm(width, height)) },
        actions,
        user,
        points: Points::Observed(0),
        unknown: &CURSOR_UNKNOWN,
        ..Catalog::NONE
    }
}

/// What the catalogue knows of an icon of the Software folder of `width` by `height` millimetres.
const fn icon_catalog(width: f64, height: f64) -> Catalog {
    Catalog {
        sizes: Sizes::Observed { us: None, metric: Some(mm(width, height)) },
        user: &ICON_USER,
        points: Points::Observed(1),
        unknown: &ICON_UNKNOWN,
        ..Catalog::NONE
    }
}

/// What the catalogue knows of a Wireframe master of `width` by `height` millimetres, which a drop puts on `layers` (M14).
const fn wireframe(width: f64, height: f64, layers: &'static [&'static str]) -> Catalog {
    Catalog {
        sizes: Sizes::Observed { us: None, metric: Some(mm(width, height)) },
        layers,
        points: Points::Observed(0),
        unknown: &WIREFRAME_UNKNOWN,
        ..Catalog::NONE
    }
}

/// A Wireframe master with a menu of its own and the `User` row it stands for (M11, M12).
const fn wireframe_with(
    width: f64,
    height: f64,
    layers: &'static [&'static str],
    actions: &'static [ActionRow],
    user: &'static [UserRow],
) -> Catalog {
    Catalog { actions, user, ..wireframe(width, height, layers) }
}

/// A master of this family by its identity: its stencil's [`Held`] and its place there; `None` for any other master.
fn held_of(spec: &MasterSpec) -> Option<(&'static Held, usize)> {
    let (series, at) = spec.identity;
    let n = usize::from(series.checked_sub(FIRST_SERIES)?);
    let place = usize::from(at.checked_sub(1)?);
    STENCILS.get(n)?.masters().get(place).filter(|m| m.id == spec.id)?;
    Some((HELD.get(n)?, place))
}

/// The finisher: the picture, line, locks, text and handle of a master of this family. Any other family's master is left as it is.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((held, place)) = held_of(spec) else { return };
    let Some(pic) = held.art.get(place) else { return };
    let below = held.below.get(place).copied();
    build::finish(&pic.glyph(), held.kind, below, held.grouped, spec.size_in(units), shape);
    if let Some(&value) = held.obj_types.get(place).filter(|o| **o != 0) {
        build::object_type(shape, value);
    }
}

/// The search words of a master of this family (M1, the specs' own), by its id.
fn keywords(id: &str) -> &'static str {
    masters::WORDS.iter().find(|(known, _)| *known == id).map_or("", |(_, words)| words)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_software_icons/tests.rs"]
mod tests;
