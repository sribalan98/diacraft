//! **Test-only one-dimensional fixtures**: a line whose end is left of its begin, and a figure with a thickness whose frame is the connector's own, which no shipped master
//! is yet. Compiled only with the `test-support` feature, as all of [`super`] is.

use std::cell::Cell as Held;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use super::{Installed, hold};
use crate::stencil::catalogue::Catalogue;
use crate::stencil::dress::More;
use crate::stencil::family::{FAMILIES, Family};
use crate::stencil::meta::Units;
use crate::stencil::{ConnectorLook, LineEnd, MasterSpec, Outline, StencilSpec, number_text, pt, shipped_stencils, tree};

/// A line 26 mm long whose end is left of its begin.
pub const LEFT: &str = "spans.left";
/// A figure 1 inch long and 10 mm thick, whose frame the connector path makes.
pub const THICK: &str = "spans.thick";
/// A routed link with a connection point 5 mm from its begin and one a quarter of its width along.
pub const ROUTED: &str = "spans.routed";

const SERIES: u16 = 901;
const LEFT_INCHES: f64 = 26.0 / 25.4;
const THICK_INCHES: f64 = 10.0 / 25.4;

static MASTERS: [MasterSpec; 3] = [
    line(1, LEFT, "Leftward Line", LEFT_INCHES, 0.0),
    line(2, THICK, "Thick Line", 1.0, THICK_INCHES),
    MasterSpec {
        identity: (SERIES, 3),
        more: &More::NONE,
        id: ROUTED,
        name: "Routed Link With a Point",
        width: 1.0,
        height: 0.0,
        outline: Outline::Connector(ConnectorLook::plain(LineEnd::None, LineEnd::None)),
        points: &[pt(0.2, 0.0, 0.0, -1.0), pt(0.25, 0.0, 0.0, -1.0)],
    },
];

const POINT_INCHES: f64 = 5.0 / 25.4;

static STENCILS: [StencilSpec; 1] = [StencilSpec::closed("span-fixtures", "Span Test Shapes", &tree::GENERAL, &MASTERS)];

static FAMILY: Family = Family { stencils: &STENCILS, finish: Some(finish), ..Family::EMPTY };

const fn line(at: u16, id: &'static str, name: &'static str, width: f64, height: f64) -> MasterSpec {
    MasterSpec {
        identity: (SERIES, at),
        more: &More::NONE,
        id,
        name,
        width,
        height,
        outline: Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] },
        points: &[],
    }
}

/// The ends of the master and, for the thick one, its height, which follows the drop scale.
fn finish(spec: &MasterSpec, _: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let end = if spec.id == LEFT { -LEFT_INCHES } else { spec.width };
    for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", end), ("EndY", 0.0)] {
        let written = sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(&number_text(value))).with_unit("IN"));
        debug_assert!(written.is_ok(), "{written:?}");
    }
    if spec.id == ROUTED {
        let place = format!("{}*IF(DropOnPageScale>0,DropOnPageScale,1)", number_text(POINT_INCHES));
        let written = sheet.set_cell(&CellAddr::in_row("Connection", None, RowKey::Ix(0), "X"), Cell::with_formula(&place, None).with_unit("IN"));
        debug_assert!(written.is_ok(), "{written:?}");
        let share = sheet.set_cell(&CellAddr::in_row("Connection", None, RowKey::Ix(1), "X"), Cell::with_formula("Width*0.25", None).with_unit("IN"));
        debug_assert!(share.is_ok(), "{share:?}");
    }
    if spec.id == THICK {
        let height = format!("{}*IF(DropOnPageScale>0,DropOnPageScale,1)", number_text(THICK_INCHES));
        let written = sheet.set_cell(&CellAddr::direct("Height"), Cell::with_formula(&height, None).with_unit("IN"));
        debug_assert!(written.is_ok(), "{written:?}");
    }
}

fn build() -> &'static Catalogue {
    let mut all: Vec<StencilSpec> = shipped_stencils().to_vec();
    all.extend_from_slice(&STENCILS);
    let mut families: Vec<&'static Family> = FAMILIES.to_vec();
    families.push(&FAMILY);
    Box::leak(Box::new(Catalogue::with_families(Box::leak(all.into_boxed_slice()), Box::leak(families.into_boxed_slice()))))
}

/// For as long as it lives, the engine of the calling thread also reads the span fixtures.
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: Held<Option<&'static Catalogue>> = const { Held::new(None) };
    }
    hold(&BUILT, build)
}

#[cfg(test)]
mod tests;
