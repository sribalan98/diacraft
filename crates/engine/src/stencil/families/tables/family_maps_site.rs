//! The site, landscape and map stencils: Parking and Roads, Vehicles, Site Accessories, Planting, Garden Accessories, Sport Fields and Recreation,
//! Irrigation and Points of Interest under Building Plan, and Road Shapes, Metro Shapes, Landmark Shapes, Recreation Shapes, Transportation Shapes
//! and Directional Map Shapes 3D under Map: 402 masters and 12 fill patterns in 14 stencils, series 840 to 853, and the seven older files as
//! "(Classic)" stencils of their own (192 masters, series 854 to 860).
//!
//! What `/*.md` observed of each master (M1 to M14) is data in [`tables`], written from the specs, and every drawing is DiaCraft's
//! own ([`looks`], M18). The building plan stencils are drawn to scale and the map pieces are not (`stencil/model/scale/table.rs`, MAPSCALE).
//! The rules are
//! (`Catalog::pattern`); road widths (`hooks::road_width`), smart roads (`hooks::smart_roads`) and
//! parking (`hooks::parking`) are hooks.

mod bands;
mod finish;
mod looks;
mod spec;
mod tables;

use diacraft_doc::Shape;

use crate::stencil::family::Family;
use crate::stencil::{MasterSpec, Units};

/// The registration of the family.
pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &tables::STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    stencil_aliases: &tables::STENCIL_TITLES,
    master_names: &tables::NAMES,
    series: &tables::SERIES,
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish_master),
    ..Family::EMPTY
};

/// The finisher's facts of a master of this family, by its identity (the table is in the order of the identities).
fn extra_of(spec: &MasterSpec) -> Option<&'static spec::Extra> {
    let table = &tables::EXTRAS;
    table.binary_search_by_key(&spec.identity, |e| e.identity).ok().and_then(|at| table.get(at))
}

/// The Shape Data rows a drop of `spec` puts on the page when it has none of that name: a road's and a metro line's base width; none for any other master.
pub(in crate::stencil) fn page_data(spec: &MasterSpec) -> &'static [crate::stencil::FieldDef] {
    extra_of(spec).map_or(&[], |extra| extra.page)
}

/// Whether a drop of the one-dimensional master `spec` holds a solid fill (the rule): a body its spec records filled, which its look draws (a smart road's band, a transfer
/// station's rings, a junction number's square).
pub(in crate::stencil) fn drops_filled(spec: &MasterSpec) -> bool {
    extra_of(spec).is_some_and(|extra| extra.writes.iter().any(|w| w.section.is_empty() && w.cell == "FillPattern" && w.formula == "1"))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`finish`]). Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(extra) = extra_of(spec) {
        finish::finish(spec, extra, units, shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_maps_site/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_maps_site/fixtures.rs"]
pub(in crate::stencil) mod fixtures;
