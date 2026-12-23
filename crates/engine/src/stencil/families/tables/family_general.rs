//! The family of the General stencils (`/`): Blocks, Blocks Raised, Blocks With Perspective, Graph and Math Shapes and Venn Diagram Shapes (series 320
//! to 324), and the figures of Basic Shapes and Decorative Shapes, whose stencils are of the first batches (`basic.rs`, `decorative.rs`). Every figure is DiaCraft's own geometry,
//! written in code from the words of its spec and drawn by this family's finisher (`figure.rs`); the observed facts are in each module's `facts.rs`, its descriptors in its `masters.rs`,
//! and what the catalogue knows of each master in `tables.rs`.
//!
//! * Our rule: the 5-Point Star, the 6-Point Star and the Cross, drawn for Decorative Shapes before, are Basic Shapes' now, under their
//!   old ids; Decorative Shapes still finds them by those ids and names. The Ribbon is the Up Ribbon, under its old id, found by its old name too.
//!   The 8-Point Star and the Burst are DiaCraft's own and stay in Decorative Shapes. A master drawn anew writes a new identity, and its old one
//!   names no master (`meta/renewed.rs`).
//! * Our rule: each stencil's default Quick Shapes are the masters the reference shows above its divider, in its order. A choice the drawing saved comes first.

pub(in crate::stencil) mod figure;
pub(in crate::stencil) mod tables;

use std::sync::Arc;

use diacraft_doc::Shape;

#[cfg(feature = "stencil-tables")]
use crate::stencil::decorative;
use crate::stencil::family::{Alias, Family};
use crate::stencil::meta::{self, Units};
use crate::stencil::{MasterSpec, StencilSpec, basic, names, tree};
use figure::{Facts, Pen};

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod blocks {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
    pub(in crate::stencil) mod shared;
}

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod blocks_raised {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod blocks_perspective {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod graph_math {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) mod venn {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

const STENCIL_NAMES: [(&str, &str); 5] = [
    ("blocks", "Blocks"),
    ("blocks-raised", "Blocks Raised"),
    ("blocks-perspective", "Blocks With Perspective"),
    ("graph-math", "Graph and Math Shapes"),
    ("venn", "Venn Diagram Shapes"),
];

#[cfg(feature = "stencil-tables")]
static STENCILS: [StencilSpec; 5] = [
    StencilSpec::closed("blocks", names::in_table(&STENCIL_NAMES, "blocks"), &tree::GENERAL, &blocks::masters::MASTERS)
        .quick(&[
            "blocks.circle",
            "blocks.box",
            "blocks.diamond",
            "blocks.arrow-box",
            "blocks.1d-single",
            "blocks.1d-double",
            "blocks.2d-single",
            "blocks.2d-double",
        ])
        .members(&blocks::shared::MEMBERS),
    StencilSpec::closed("blocks-raised", names::in_table(&STENCIL_NAMES, "blocks-raised"), &tree::GENERAL, &blocks_raised::masters::MASTERS).quick(
        &[
            "blocks-raised.square-block",
            "blocks-raised.circle",
            "blocks-raised.horizontal-bar",
            "blocks-raised.vertical-bar",
            "blocks-raised.left-arrow",
            "blocks-raised.right-arrow",
            "blocks-raised.up-arrow",
            "blocks-raised.down-arrow",
            "blocks-raised.left-right-arrow",
            "blocks-raised.up-down-arrow",
        ],
    ),
    StencilSpec::closed(
        "blocks-perspective",
        names::in_table(&STENCIL_NAMES, "blocks-perspective"),
        &tree::GENERAL,
        &blocks_perspective::masters::MASTERS,
    )
    .quick(&[
        "blocks-perspective.block",
        "blocks-perspective.circle",
        "blocks-perspective.arrow-left",
        "blocks-perspective.arrow-right",
        "blocks-perspective.arrow-up",
        "blocks-perspective.arrow-down",
        "blocks-perspective.left-right-arrow",
        "blocks-perspective.up-down-arrow",
        "blocks-perspective.hole",
        "blocks-perspective.shallow-block",
        "blocks-perspective.1d-up-down-arrow",
        "blocks-perspective.1d-left-right-arrow",
    ]),
    StencilSpec::closed("graph-math", names::in_table(&STENCIL_NAMES, "graph-math"), &tree::GENERAL, &graph_math::masters::MASTERS)
        .quick(&["graph-math.venn-diagram-shape", "graph-math.pie-slice"]),
    StencilSpec::closed("venn", names::in_table(&STENCIL_NAMES, "venn"), &tree::GENERAL, &venn::masters::MASTERS).quick(&[
        "venn.venn-diagram-shape",
        "venn.square-venn-diagram",
        "venn.2-sets-square-venn-diagram",
        "venn.2-sets-venn-diagram",
    ]),
];

/// The names a master of Basic or Decorative Shapes is found by besides its own: the ids the specs give the moved stars, the cross and the up ribbon, the ribbon's former name, and, in
/// Decorative Shapes, the ids and names the moved masters had there.
static ALIASES: [Alias; 11] = [
    Alias::id("star_5", "decorative.star-5"),
    Alias::id("star_6", "decorative.star-6"),
    // In Basic Shapes only: with no stencil named, "cross" is found by name, and Pin Marking's Cross is not hidden.
    Alias::id("cross", "decorative.cross").in_stencil("basic"),
    Alias::id("decorative.up-ribbon", "decorative.ribbon"),
    Alias::name("Ribbon", "decorative.ribbon"),
    Alias::id("decorative.star-5", "decorative.star-5").in_stencil("decorative"),
    Alias::name("5-Point Star", "decorative.star-5").in_stencil("decorative"),
    Alias::id("decorative.star-6", "decorative.star-6").in_stencil("decorative"),
    Alias::name("6-Point Star", "decorative.star-6").in_stencil("decorative"),
    Alias::id("decorative.cross", "decorative.cross").in_stencil("decorative"),
    Alias::name("Cross", "decorative.cross").in_stencil("decorative"),
];

/// The observed facts and the drawing function of the figures of Basic Shapes, which every program has.
#[cfg(not(feature = "stencil-tables"))]
static FIGURES: [(&[Facts], Draw); 1] = [(&basic::facts::FACTS, basic::draw::draw)];

/// The observed facts and the drawing function of each set of figures.
#[cfg(feature = "stencil-tables")]
static FIGURES: [(&[Facts], Draw); 7] = [
    (&basic::facts::FACTS, basic::draw::draw),
    (&decorative::facts::FACTS, decorative::draw::draw),
    (&blocks::facts::FACTS, blocks::draw::draw),
    (&blocks_raised::facts::FACTS, blocks_raised::draw::draw),
    (&blocks_perspective::facts::FACTS, blocks_perspective::draw::draw),
    (&graph_math::facts::FACTS, graph_math::draw::draw),
    (&venn::facts::FACTS, venn::draw::draw),
];

/// What every program has of this family: the figures of Basic Shapes and what the catalogue knows of its masters. Names, aliases and search words are the stencil index's.
#[cfg(not(feature = "stencil-tables"))]
pub(in crate::stencil) static FAMILY: Family = Family { catalog: &tables::CATALOG, finish: Some(finish), ..Family::EMPTY };

#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    series: &[("blocks", 320), ("blocks-raised", 321), ("blocks-perspective", 322), ("graph-math", 323), ("venn", 324)],
    catalog: &tables::CATALOG,
    aliases: &ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..Family::EMPTY
};

/// A drawing function of a family's figures.
type Draw = fn(&str, &mut Pen);

/// The facts and the drawing function of the figure `id`; `None` for a master the family does not draw.
fn figure_of(id: &str) -> Option<(&'static Facts, Draw)> {
    FIGURES.iter().find_map(|(facts, draw)| facts.iter().find(|f| f.id == id).map(|f| (f, *draw)))
}

/// Draws the figure of a master the family owns over its descriptor's placeholder, and shows the lengths of a metric variant in millimetres.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((facts, draw)) = figure_of(spec.id) else { return };
    let mut pen = Pen::new(facts);
    draw(facts.id, &mut pen);
    figure::apply(pen, shape);
    figure::frame(facts, units, shape);
    if units == Units::Metric && spec.has_unit_sizes() {
        meta::show_in_millimetres(Arc::make_mut(&mut shape.sheet));
        for at in 0..shape.children.len() {
            if let Some(member) = shape.children.get_mut(at) {
                meta::show_in_millimetres(Arc::make_mut(&mut Arc::make_mut(member).sheet));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_general/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_general/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
