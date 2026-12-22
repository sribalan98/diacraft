//! The Drawing Aids stencils: Annotations, Banners, Custom Line Patterns, Custom Patterns - Scaled and - Unscaled, Dimensioning - Engineering,
//! Drawing Tool Shapes, Icon Sets, Symbols and Title Blocks (306 masters in ten stencils, series 720 to 729), and Dimensioning - Architectural
//! (series 730), which lists the engineering definitions where they match. The masters follow `/`,
//! drawn by DiaCraft from their words (M18), and the family's rules are in.
//! [`FAMILY`] registers the family; [`facts`], [`extra`] and [`masters`]
//! are written by a generator from the specs, and [`build`] is the finisher. The drawings are [`annotations`], [`banners`], [`patterns`], [`dims`]
//! (dimensions that measure themselves), [`tools`] (constructions by their ends), [`icons`], [`symbols`] and [`titles`] (title blocks whose fields
//! fill themselves). A stencil's Quick Shapes are those the reference shows above its divider, in its order (S-R1), else DiaCraft's
//! default. AIDS-1D-1: a one-dimensional master is one shape that draws its whole figure, for an `.odg` holds no one-dimensional group.

mod annotations;
mod banners;
mod build;
mod dims;
mod extra;
mod facts;
mod icons;
mod looks;
mod masters;
mod patterns;
mod spec;
mod symbols;
mod titles;
mod tools;

use diacraft_doc::Shape;

use crate::stencil::family::Family;
use crate::stencil::family_general::figure::Facts;
use crate::stencil::{ConnectorLook, LineEnd, MasterSpec, More, Outline, StencilSpec, Units, names, tree};
use spec::Extra;

/// A master that wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// The placeholder outline of a figure, which the finisher draws over.
const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// A line that draws its own figure, whose ends glue as a connector's do and which is not routed.
const LINE: Outline = Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] };

/// The stencils' display names, in the order of the specs.
const STENCIL_NAMES: [(&str, &str); 11] = [
    ("annotations", "Annotations"),
    ("banners", "Banners"),
    ("line-patterns", "Custom Line Patterns"),
    ("fill-patterns-scaled", "Custom Patterns - Scaled"),
    ("fill-patterns-unscaled", "Custom Patterns - Unscaled"),
    ("dimensioning-engineering", "Dimensioning - Engineering"),
    ("drawing-tools", "Drawing Tool Shapes"),
    ("icon-sets", "Icon Sets"),
    ("symbols", "Symbols"),
    ("title-blocks", "Title Blocks"),
    ("dimensioning-architectural", "Dimensioning - Architectural"),
];

/// The series of the stencils: the band 720 to 749.
const SERIES: [(&str, u16); 11] = [
    ("annotations", 720),
    ("banners", 721),
    ("line-patterns", 722),
    ("fill-patterns-scaled", 723),
    ("fill-patterns-unscaled", 724),
    ("dimensioning-engineering", 725),
    ("drawing-tools", 726),
    ("icon-sets", 727),
    ("symbols", 728),
    ("title-blocks", 729),
    ("dimensioning-architectural", 730),
];

/// The eleven stencils.
static STENCILS: [StencilSpec; 11] = [
    stencil("annotations", &masters::ANNOTATIONS, masters::ANNOTATIONS_QUICK),
    stencil("banners", &masters::BANNERS, masters::BANNERS_QUICK),
    stencil("line-patterns", &masters::LINE_PATTERNS, masters::LINE_PATTERNS_QUICK),
    stencil("fill-patterns-scaled", &masters::FILL_SCALED, masters::FILL_SCALED_QUICK),
    stencil("fill-patterns-unscaled", &masters::FILL_UNSCALED, masters::FILL_UNSCALED_QUICK),
    stencil("dimensioning-engineering", &masters::DIM_ENGINEERING, masters::DIM_ENGINEERING_QUICK),
    stencil("drawing-tools", &masters::DRAWING_TOOLS, masters::DRAWING_TOOLS_QUICK),
    stencil("icon-sets", &masters::ICON_SETS, masters::ICON_SETS_QUICK),
    stencil("symbols", &masters::SYMBOLS, masters::SYMBOLS_QUICK),
    stencil("title-blocks", &masters::TITLE_BLOCKS, masters::TITLE_BLOCKS_QUICK),
    stencil("dimensioning-architectural", &masters::DIM_ARCHITECTURAL, masters::DIM_ENGINEERING_QUICK_ARCHITECTURAL)
        .members(&masters::DIM_ARCHITECTURAL_MEMBERS),
];

/// The facts, the extra fields and the drawing of each stencil, by series.
static TABLES: [(u16, &[Facts], &[Extra], Draw); 11] = [
    (720, &facts::ANNOTATIONS, &extra::ANNOTATIONS, annotations::draw),
    (721, &facts::BANNERS, &extra::BANNERS, banners::draw),
    (722, &facts::LINE_PATTERNS, &extra::LINE_PATTERNS, patterns::draw_line),
    (723, &facts::FILL_SCALED, &extra::FILL_SCALED, patterns::draw_fill),
    (724, &facts::FILL_UNSCALED, &extra::FILL_UNSCALED, patterns::draw_fill),
    (725, &facts::DIM_ENGINEERING, &extra::DIM_ENGINEERING, dims::draw),
    (726, &facts::DRAWING_TOOLS, &extra::DRAWING_TOOLS, tools::draw),
    (727, &facts::ICON_SETS, &extra::ICON_SETS, icons::draw),
    (728, &facts::SYMBOLS, &extra::SYMBOLS, symbols::draw),
    (729, &facts::TITLE_BLOCKS, &extra::TITLE_BLOCKS, titles::draw),
    (730, &facts::DIM_ARCHITECTURAL, &extra::DIM_ARCHITECTURAL, dims::draw),
];

/// The registration of the family: its stencils follow the earlier ones in More Shapes, under Drawing Aids.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &masters::NAMES,
    series: &SERIES,
    catalog: &masters::CATALOG,
    aliases: &masters::ALIASES,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// A drawing function of a stencil: draws the master `facts` names on the figure.
type Draw = fn(&MasterSpec, &'static Facts, &'static Extra, Units, &mut build::Figure);

/// A stencil of the Drawing Aids category, with the Quick Shapes its spec names.
const fn stencil(id: &'static str, held: &'static [MasterSpec], quick: Option<&'static [&'static str]>) -> StencilSpec {
    let spec = StencilSpec::closed(id, names::in_table(&STENCIL_NAMES, id), &tree::DRAWING_AIDS, held);
    match quick {
        Some(list) => spec.quick(list),
        None => spec,
    }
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
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_drawing_aids/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_drawing_aids/fixtures.rs"]
pub(crate) mod fixtures;
