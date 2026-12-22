//! The family of the Extras stencils (`family.rs`): **Connectors** (`connectors`, series 352, 69 masters) and **Callouts** (`callouts`, series 353, 38 masters), filed
//! under Drawing Aids and closed in a new session. The tables are `extras/connectors.rs` and `extras/callouts.rs`, `extras/plan.rs` says what a master is made of and the finisher puts it
//! on the master, and `extras/observed.rs` holds each master's layers and what no source says yet. Every master is DiaCraft's own drawing of the behaviour the clean specs record
//! (`/`). The callout gallery stays beside the Callouts stencil.
//!
//! **A master's identity** is its series and its place in DiaCraft's order (S-R6), which stay whatever else changes. **A link** (ours) drops with its begin and its end
//! the master's own vector apart, centred on the drop, and the instance keeps the master's frame, which reads its ends, and its figure; the routed Dynamic connector is the connector
//! tool's, with a master (`draw/shapes.rs`).

#[macro_use]
mod family_macro {
    /// A stencil's tables: its rows, its name table, its masters and what the catalogue holds of them, in DiaCraft's order.
    macro_rules! family_stencil {
        ($rows:ident, $names:ident, $masters:ident, $actions:ident, $catalogs:ident, $entries:ident, $series:literal, $count:literal, $stencil:literal, $observed:expr,
         [$(($n:literal, $slug:literal, $name:literal, $reference:literal, $place:literal, $words:literal, $size:expr, $plan:expr)),+ $(,)?]) => {
            pub(crate) static $rows: [super::Row; $count] =
                [$(super::Row { id: concat!($stencil, ".", $slug), name: $name, reference: $reference, reference_place: $place, words: $words, size_mm: $size, plan: &{ $plan } }),+];
            pub(crate) const $names: [(&str, &str); $count] = [$((concat!($stencil, ".", $slug), $name)),+];
            pub(crate) static $masters: [super::MasterSpec; $count] =
                [$(super::master($series, $n, concat!($stencil, ".", $slug), $name, $size, &{ $plan })),+];
            static $actions: [[super::ActionRow; super::effects::MAX_ITEMS]; $count] = [$(super::effects::rows({ $plan }.items)),+];
            static $catalogs: [super::Catalog; $count] = [$(super::catalog($series, $n, $size, &{ $plan }, &$actions[$n - 1], $observed[$n - 1])),+];
            pub(crate) const $entries: [((u16, u16), &super::Catalog); $count] = [$((($series, $n), &$catalogs[$n - 1])),+];
        };
    }
}

#[path = "extras/callouts.rs"]
pub(crate) mod callouts;
#[path = "extras/connectors.rs"]
pub(crate) mod connectors;
#[path = "extras/effects.rs"]
mod effects;
#[path = "extras/observed.rs"]
mod observed;
#[path = "extras/plan.rs"]
pub(crate) mod plan;

use diacraft_doc::Shape;

use crate::stencil::dress::{Dress, FieldDef, More};
use crate::stencil::family::{Alias, Family};
use crate::stencil::look::{ConnectorLook, LineEnd};
use crate::stencil::meta::{ActionRow, Catalog, Points, Size, Sizes, Units, mm};
use crate::stencil::{Co, MasterSpec, Outline, Point, StencilSpec, names, tree};

const MM: f64 = 25.4;

/// The place a window's preview draws a connection point of a master, one for each point it has (the master's own are formulas of its cells).
const PREVIEW: &[Point; 8] = &[Point { x: ZERO, y: ZERO, dx: 0.0, dy: 0.0 }; 8];
const ZERO: Co = Co { w: 0.0, h: 0.0, min: 0.0, k: 0.0, rad: 0.0, rs: 0.0 };

/// The Shape Data of the Layout connector, and none.
const LAYOUT_FIELDS: &[FieldDef] = &connectors::LAYOUT_DATA;
const NO_FIELDS: &[FieldDef] = &[];
/// What the Layout connector wears besides its figure (its Shape Data), and what every other master wears: nothing.
const LAYOUT_MORE: &More = &More { dress: Some(&Dress { data: LAYOUT_FIELDS, ..Dress::NONE }), hidden: false, brings: &[] };
const NO_MORE: &More = &More::NONE;

const STENCIL_NAMES: [(&str, &str); 2] = [("connectors", "Connectors"), ("callouts", "Callouts")];

/// The reference shows the first six masters of Connectors in its own order above the stencil's divider (S-R1); it showed none for Callouts.
const CONNECTOR_QUICK: [&str; 6] = [
    "connectors.dynamic-connector",
    "connectors.line-arc-connector",
    "connectors.curve-connect-1",
    "connectors.curve-connect-2",
    "connectors.double-tree-square",
    "connectors.multi-tree-square",
];

static STENCILS: [StencilSpec; 2] = [
    StencilSpec::closed("connectors", names::in_table(&STENCIL_NAMES, "connectors"), &tree::DRAWING_AIDS, &connectors::MASTERS)
        .quick(&CONNECTOR_QUICK),
    StencilSpec::closed("callouts", names::in_table(&STENCIL_NAMES, "callouts"), &tree::DRAWING_AIDS, &callouts::MASTERS).quick(&[]),
];

static MASTER_NAMES: [(&str, &str); 107] = join(&connectors::NAMES, &callouts::NAMES, ("", ""));

static CATALOG: [((u16, u16), &Catalog); 107] = join(&connectors::ENTRIES, &callouts::ENTRIES, connectors::ENTRIES[0]);

/// The reference writes two of its names with two spaces; DiaCraft shows one, and finds a master by either (S-R6).
const ALIASES: [Alias; 2] = [Alias::name("Box  callout", "callouts.box-callout"), Alias::name("Oval  callout", "callouts.oval-callout")];

pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &MASTER_NAMES,
    series: &[("connectors", 352), ("callouts", 353)],
    catalog: &CATALOG,
    aliases: &ALIASES,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// A master of an Extras stencil: its id, the name shown, the reference name (the key a drawing's master is recognised by), the reference's place, search words, the size the spec
/// observed (millimetres: a link's length and 0, a shape's width and height) and its plan.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the reference name, its place and the size are the spec's, which the family's tests hold the tables to")
)]
pub(crate) struct Row {
    pub id: &'static str,
    pub name: &'static str,
    pub reference: &'static str,
    pub reference_place: u8,
    pub words: &'static str,
    pub size_mm: (f64, f64),
    pub plan: &'static plan::Plan,
}

/// The end of a link whose style number is `n`.
const fn end(n: u8) -> LineEnd {
    if n == 0 { LineEnd::None } else { LineEnd::Number(n) }
}

/// The master `ordinal` of the series, as its plan and size say.
const fn master(series: u16, ordinal: u16, id: &'static str, name: &'static str, size_mm: (f64, f64), plan: &'static plan::Plan) -> MasterSpec {
    let look = ConnectorLook::plain(end(plan.look.begin), end(plan.look.end));
    let outline = match plan.frame {
        plan::Frame::Routed => Outline::Connector(look),
        plan::Frame::Box { .. } => Outline::Polygon(&[]),
        _ => Outline::Fixed1D { look, paths: &[] },
    };
    let (points, _) = PREVIEW.split_at(plan.points.len());
    let more = if series == 352 && ordinal == 3 { LAYOUT_MORE } else { NO_MORE };
    MasterSpec { identity: (series, ordinal), id, name, width: size_mm.0 / MM, height: size_mm.1 / MM, outline, points, more }
}

/// What the catalogue holds of the master: the observed size (the one US length is the Dynamic connector's, 1 by -1 inch), its Shape Data, its layers, its count of connection points and
/// what no source says yet. The Star's box is 0 by 0: its own size is the span its handles are dropped over, so that a picture of it has one.
#[expect(clippy::cast_possible_truncation, reason = "a plan holds at most eight connection points, exact in u16")]
const fn catalog(
    series: u16,
    ordinal: u16,
    size_mm: (f64, f64),
    plan: &plan::Plan,
    actions: &'static [ActionRow; effects::MAX_ITEMS],
    (layers, unknown): (&'static [&'static str], &'static [&'static str]),
) -> Catalog {
    let dynamic = series == 352 && ordinal == 1;
    let star = series == 352 && ordinal == 69;
    let us = if dynamic { Some(Size { width: std::f64::consts::SQRT_2, height: 0.0 }) } else { None };
    let metric = if star { mm(0.0, 0.0) } else { mm(size_mm.0, size_mm.1) };
    let data = if series == 352 && ordinal == 3 { LAYOUT_FIELDS } else { NO_FIELDS };
    let items = if plan.items.len() < effects::MAX_ITEMS { plan.items.len() } else { effects::MAX_ITEMS };
    let (actions, _) = actions.split_at(items);
    Catalog {
        sizes: Sizes::Observed { us, metric: Some(metric) },
        actions,
        data,
        layers,
        points: Points::Observed(plan.points.len() as u16),
        unknown,
        ..Catalog::NONE
    }
}

/// Two tables as one (the registry reads one table of each kind).
const fn join<T: Copy, const A: usize, const B: usize, const N: usize>(a: &[T; A], b: &[T; B], blank: T) -> [T; N] {
    let mut out = [blank; N];
    let mut i = 0;
    while i < A {
        out[i] = a[i];
        i += 1;
    }
    let mut j = 0;
    while j < B {
        out[A + j] = b[j];
        j += 1;
    }
    out
}

/// The row of an Extras master, `None` for any other.
pub(crate) fn row_of(spec: &MasterSpec) -> Option<&'static Row> {
    let (series, ordinal) = spec.identity;
    let table: &'static [Row] = match series {
        352 => &connectors::ROWS,
        353 => &callouts::ROWS,
        _ => return None,
    };
    table.get(usize::from(ordinal).checked_sub(1)?).filter(|row| row.id == spec.id)
}

/// The end of a link's own drop on a page of `units`, in inches from its begin: `None` for a master that is no link of this family.
pub(crate) fn drop_vector(spec: &MasterSpec, units: Units) -> Option<(f64, f64)> {
    let row = row_of(spec)?;
    if matches!(row.plan.frame, plan::Frame::Box { .. }) {
        return None;
    }
    // The Dynamic connector is the one link with an observed US vector: 1 by -1 inch.
    if units == Units::Us && row.id == "connectors.dynamic-connector" {
        return Some((1.0, -1.0));
    }
    Some((row.plan.vector.0 / MM, row.plan.vector.1 / MM))
}

/// Whether a fresh drop of `spec` gives the new shape a solid fill of its own: a one-dimensional master of these stencils with a declared closed filled body. The tables here
/// declare it; the cells of a master that a drawing holds do not.
pub(crate) fn drops_filled(spec: &MasterSpec) -> bool {
    row_of(spec).is_some_and(|row| row.plan.filled_body)
}

/// The search words of an Extras master, `""` for any other.
fn keywords(id: &str) -> &'static str {
    connectors::ROWS.iter().chain(callouts::ROWS.iter()).find(|r| r.id == id).map_or("", |r| r.words)
}

/// Puts a master's plan on the shape the build made for it (the family's finisher).
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(row) = row_of(spec) {
        plan::dress(row.plan, units, drop_vector(spec, units), shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_extras/tests.rs"]
mod tests;
