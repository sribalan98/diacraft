//! The family of the system, program and website stencils (`/`): COM and OLE, Enterprise Application, Language Level Shapes,
//! Memory Objects, Conceptual Web Site Shapes and Web Site Map Shapes, series 620 to 625, 159 masters.
//!
//! Every figure is DiaCraft's own geometry, written in code from its spec's words (M18) and drawn by the family's finisher (`look.rs`); each
//! stencil's module holds its observed facts (`facts.rs`), its descriptors (`masters.rs`) and what the catalogue knows of each master (`tables.rs`).
//! The rules are ([`ALIASES`]) and (a site map node is a group of five
//! members, and its 38 link forms are hidden masters that drop by id, [`site_map_master`]).

pub(in crate::stencil) mod kit;
pub(in crate::stencil) mod look;
pub(in crate::stencil) mod tables;

use diacraft_doc::Shape;

use crate::stencil::family::{Alias, Family};
use crate::stencil::meta::Units;
use crate::stencil::{MasterSpec, StencilSpec, names, tree};
use look::{Draw, Sys};

pub(in crate::stencil) mod com_ole {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod enterprise {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod language_level {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod memory {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod web_concept {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}

pub(in crate::stencil) mod site_map {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod kinds;
    pub(in crate::stencil) mod masters;
}

#[cfg_attr(not(test), expect(unused_imports, reason = "the site map wizard reads it; it lands after the family"))]
pub(crate) use site_map::kinds::site_map_master;

static STENCILS: [StencilSpec; 6] = [
    StencilSpec::closed("com-ole", names::in_table(&tables::STENCIL_NAMES, "com-ole"), &tree::SOFTWARE_SOFTWARE, &com_ole::masters::MASTERS).quick(
        &["com-ole.com-object", "com-ole.reference", "com-ole.weak-reference", "com-ole.vtable", "com-ole.interface", "com-ole.process-boundary"],
    ),
    StencilSpec::closed(
        "enterprise-application",
        names::in_table(&tables::STENCIL_NAMES, "enterprise-application"),
        &tree::SOFTWARE_SOFTWARE,
        &enterprise::masters::MASTERS,
    )
    .quick(&[
        "enterprise-application.server",
        "enterprise-application.mainframe",
        "enterprise-application.workstation",
        "enterprise-application.user",
    ]),
    StencilSpec::closed(
        "language-level",
        names::in_table(&tables::STENCIL_NAMES, "language-level"),
        &tree::SOFTWARE_SOFTWARE,
        &language_level::masters::MASTERS,
    )
    .quick(&["language-level.function-subroutine", "language-level.function-with-invocation"]),
    StencilSpec::closed(
        "memory-objects",
        names::in_table(&tables::STENCIL_NAMES, "memory-objects"),
        &tree::SOFTWARE_SOFTWARE,
        &memory::masters::MASTERS,
    )
    .quick(&["memory-objects.3d-stack-top", "memory-objects.3d-stack-middle", "memory-objects.array", "memory-objects.pointer"]),
    StencilSpec::closed(
        "conceptual-web-site",
        names::in_table(&tables::STENCIL_NAMES, "conceptual-web-site"),
        &tree::WEB_DIAGRAM,
        &web_concept::masters::MASTERS,
    )
    .quick(&["conceptual-web-site.home-page", "conceptual-web-site.web-page", "conceptual-web-site.page-element"]),
    StencilSpec::closed("web-site-map", names::in_table(&tables::STENCIL_NAMES, "web-site-map"), &tree::WEB_DIAGRAM, &site_map::masters::MASTERS)
        .quick(&[
            "web-site-map.html",
            "web-site-map.graphic-bitmap",
            "web-site-map.text",
            "web-site-map.style-sheet",
            "web-site-map.script-client-side",
            "web-site-map.script-server-side",
        ]),
];

/// The reference's names of the two renamed masters, found as import keys and search words.
static ALIASES: [Alias; 2] = [Alias::name("Java", "web-site-map.applet"), Alias::name("Java Links", "web-site-map.applet-links")];

/// The observed facts and the drawing function of each stencil.
static FIGURES: [(&[Sys], Draw); 6] = [
    (&com_ole::facts::FACTS, com_ole::draw::draw),
    (&enterprise::facts::FACTS, enterprise::draw::draw),
    (&language_level::facts::FACTS, language_level::draw::draw),
    (&memory::facts::FACTS, memory::draw::draw),
    (&web_concept::facts::FACTS, web_concept::draw::draw),
    (&site_map::facts::FACTS, site_map::draw::draw),
];

pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    series: &[
        ("com-ole", 620),
        ("enterprise-application", 621),
        ("language-level", 622),
        ("memory-objects", 623),
        ("conceptual-web-site", 624),
        ("web-site-map", 625),
    ],
    catalog: &tables::CATALOG,
    aliases: &ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..Family::EMPTY
};

/// The facts and the drawing function of master `id`; `None` for a master of another family.
fn figure_of(id: &str) -> Option<(&'static Sys, Draw)> {
    FIGURES.iter().find_map(|(facts, draw)| facts.iter().find(|s| s.facts.id == id).map(|s| (s, *draw)))
}

/// Draws the figure of a master the family owns over its descriptor's placeholder.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((sys, draw)) = figure_of(spec.id) {
        look::finish(sys, draw, units, shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_software_systems/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_software_systems/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
