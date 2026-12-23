//! The Business visual stencils: Brainstorming Shapes, Legend Shapes, Business Frameworks and Sticky Notes under Business > Brainstorming, and
//! Charting Shapes, Marketing Diagrams, Cycle Diagram Shapes, Matrix Diagram Shapes and Pyramid Shapes under Business > Charts and Graphs: 167
//! masters in nine stencils, series 416 to 424, closed in a new session. The masters follow their pages in `/` and the rules,
//!drawn by DiaCraft from the words of the descriptions (M18); the
//! Business Model Canvas is left out.
//!
//! [`FAMILY`] registers the family; [`facts`], [`extra`] and [`masters`] are written by a generator from the specs. [`build`] is the finisher: it
//! draws a master with the General batch's pen (`family_general::figure`) and its stencil's drawing ([`brainstorming`], [`legend`], [`frameworks`],
//! [`sticky`], [`charting`], [`marketing`], [`cycle`], [`matrix`] or [`pyramid`], on [`kit`]), and gives it its words, text format, style, kind cells
//! and hidden Shape Data. `hooks::topics` holds the brainstorming topics' commands.

mod brainstorming;
mod build;
pub(in crate::stencil) mod charting;
mod cycle;
mod extra;
mod facts;
mod frameworks;
pub(in crate::stencil) mod kit;
mod legend;
mod marketing;
mod masters;
mod matrix;
mod pyramid;
mod spec;
mod sticky;

use diacraft_doc::Shape;

use crate::stencil::family::Family;
use crate::stencil::family_general::figure::Facts;
use crate::stencil::{ConnectorLook, LineEnd, MasterSpec, More, Outline, Route, StencilSpec, Units, names, tree};
use spec::Extra;

/// A master that wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// The placeholder outline of a figure, which the finisher draws over.
const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// A line that draws its own figure, whose ends glue as a connector's do and which is not routed.
const LINE: Outline = Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] };

/// The Dynamic connector of Brainstorming Shapes and of Marketing Diagrams: DiaCraft's routed connector, with no arrowhead (M13, M18).
const CONNECTOR: Outline = Outline::Connector(ConnectorLook { weight_pt: Some(0.75), ..ConnectorLook::plain(LineEnd::None, LineEnd::None) });

/// The Association line: a thin dashed line joining two topics outside the tree, straight between its ends (M13, M18).
const ASSOCIATION: Outline = Outline::Connector(ConnectorLook {
    pattern: 2,
    route: Route::Straight,
    weight_pt: Some(0.24),
    ..ConnectorLook::plain(LineEnd::None, LineEnd::None)
});

/// The stencils' display names, in the order of the specs.
const STENCIL_NAMES: [(&str, &str); 9] = [
    ("brainstorming", "Brainstorming Shapes"),
    ("legend", "Legend Shapes"),
    ("business-frameworks", "Business Frameworks"),
    ("sticky-notes", "Sticky Notes"),
    ("charting", "Charting Shapes"),
    ("marketing", "Marketing Diagrams"),
    ("cycle", "Cycle Diagram Shapes"),
    ("matrix", "Matrix Diagram Shapes"),
    ("pyramid", "Pyramid Shapes"),
];

/// The series of the nine stencils: the first of the band 416 to 447.
const SERIES: [(&str, u16); 9] = [
    ("brainstorming", 416),
    ("legend", 417),
    ("business-frameworks", 418),
    ("sticky-notes", 419),
    ("charting", 420),
    ("marketing", 421),
    ("cycle", 422),
    ("matrix", 423),
    ("pyramid", 424),
];

/// The nine stencils, each with the Quick Shapes its spec names.
static STENCILS: [StencilSpec; 9] = [
    stencil("brainstorming", &tree::BRAINSTORMING, &masters::BRAINSTORMING),
    stencil("legend", &tree::BRAINSTORMING, &masters::LEGEND),
    stencil("business-frameworks", &tree::BRAINSTORMING, &masters::FRAMEWORKS).quick(&masters::FRAMEWORKS_QUICK),
    stencil("sticky-notes", &tree::BRAINSTORMING, &masters::STICKY_NOTES).quick(&masters::STICKY_NOTES_QUICK),
    stencil("charting", &tree::CHARTS_GRAPHS, &masters::CHARTING).quick(&masters::CHARTING_QUICK),
    stencil("marketing", &tree::CHARTS_GRAPHS, &masters::MARKETING).quick(&masters::MARKETING_QUICK),
    stencil("cycle", &tree::CHARTS_GRAPHS, &masters::CYCLE).quick(&masters::CYCLE_QUICK),
    stencil("matrix", &tree::CHARTS_GRAPHS, &masters::MATRIX).quick(&masters::MATRIX_QUICK),
    stencil("pyramid", &tree::CHARTS_GRAPHS, &masters::PYRAMID).quick(&masters::PYRAMID_QUICK),
];

/// The facts, the extra fields and the drawing of each stencil, by series.
static TABLES: [(u16, &[Facts], &[Extra], Draw); 9] = [
    (416, &facts::BRAINSTORMING, &extra::BRAINSTORMING, brainstorming::draw),
    (417, &facts::LEGEND, &extra::LEGEND, legend::draw),
    (418, &facts::FRAMEWORKS, &extra::FRAMEWORKS, frameworks::draw),
    (419, &facts::STICKY_NOTES, &extra::STICKY_NOTES, sticky::draw),
    (420, &facts::CHARTING, &extra::CHARTING, charting::draw),
    (421, &facts::MARKETING, &extra::MARKETING, marketing::draw),
    (422, &facts::CYCLE, &extra::CYCLE, cycle::draw),
    (423, &facts::MATRIX, &extra::MATRIX, matrix::draw),
    (424, &facts::PYRAMID, &extra::PYRAMID, pyramid::draw),
];

/// The registration of the family: its stencils follow the earlier ones in More Shapes, under Business.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &masters::NAMES,
    series: &SERIES,
    catalog: &masters::CATALOG,
    aliases: &masters::IMPORT_KEYS,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// A drawing function of a stencil: draws the master `facts` names on the pen.
type Draw = fn(&'static Facts, &'static Extra, &mut build::Figure);

const fn stencil(id: &'static str, folder: &'static tree::Folder, held: &'static [MasterSpec]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&STENCIL_NAMES, id), folder, held)
}

/// What the specs record of the master `spec` describes, and the drawing of its stencil; `None` for any other family's master.
fn entry_of(spec: &MasterSpec) -> Option<(&'static Facts, &'static Extra, Draw)> {
    let (series, at) = spec.identity;
    let (_, facts, extra, draw) = TABLES.iter().find(|(s, ..)| *s == series)?;
    let place = usize::from(at.checked_sub(1)?);
    let found = facts.get(place).filter(|f| f.id == spec.id)?;
    Some((found, extra.get(place)?, *draw))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`build`]).
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((facts, extra, draw)) = entry_of(spec) {
        build::finish(spec, facts, extra, draw, units, shape);
    }
}

/// The search words DiaCraft adds to a master of this family (field M1), by its id.
fn keywords(id: &str) -> &'static str {
    masters::WORDS.iter().find(|(known, _)| *known == id).map_or("", |(_, words)| words)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_business_visual/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_business_visual/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
