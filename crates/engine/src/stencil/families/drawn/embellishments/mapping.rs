//! The measured, functionally matched slots of the Embellishments stencil. An alias belongs to this stencil alone.
//! The frame aliases live in the same table as the other ornaments, in board order.

use std::sync::Arc;

use super::{ARTWORK, SERIES};
use crate::stencil::{Alias, Catalog, Family, MasterSpec, Points, Size, Sizes, Units, length_formula, mm, number_text, plain, put};
use diacraft_doc::{Cell, Row, Section, Shape};

// A single record provides the descriptor's actual drop size, its measured metadata and its input-only scoped alias.
macro_rules! slots {
    ($(($ordinal:literal, $id:literal, $key:literal, $w:literal, $h:literal, $degrees:literal, $lock:ident)),+ $(,)?) => {
        const fn slot(ordinal: u16) -> Option<Slot> {
            match ordinal {
                $($ordinal => Some(Slot { size: mm($w, $h), angle: $degrees, lock: Lock::$lock }),)+
                _ => None,
            }
        }
        pub(in crate::stencil) static FAMILY: Family = Family {
            aliases: &[$(Alias::name($key, concat!("embellishments.", $id)).in_stencil("embellishments"),)+],
            catalog: &[$((
                (SERIES, $ordinal),
                &Catalog {
                    sizes: Sizes::Observed { us: None, metric: Some(mm($w, $h)) },
                    points: Points::Observed(0),
                    user: super::frames::user_rows($ordinal),
                    unknown: &["US size"],
                    ..Catalog::NONE
                },
            ),)+],
            finish: Some(finish),
            ..Family::EMPTY
        };
    }
}

slots!(
    (1, "tide-spandrel", "Wave corner", 20.0, 20.0, 0.0, Aspect),
    (2, "salt-stitch", "Braid section", 10.0, 20.0, 0.0, Free),
    (3, "reed-rosette", "Op-art tile", 20.0, 20.0, 0.0, Free),
    (4, "ink-weir", "Egyptian section", 10.0, 15.0, 0.0, Aspect),
    (5, "tern-flights", "Triangle section", 20.0, 10.0, 0.0, Free),
    (6, "pebble-stop", "Cross end-cap", 20.0, 10.0, 90.0, Free),
    (7, "kelp-frond", "Celtic ornament", 22.0, 10.0, 0.0, Free),
    (8, "folio-seal", "Art deco circle", 5.0, 5.0, 0.0, Free),
    (9, "quay-knuckle", "Egyptian corner", 15.0, 15.0, 0.0, Aspect),
    (10, "cairn-divider", "Roman section", 10.0, 10.0, 0.0, Free),
    (11, "shell-fan", "Arc ornament", 75.0, 35.0, 0.0, Aspect),
    (12, "ledger-sprout", "Egyptian end-cap", 2.5, 15.0, 0.0, Aspect),
    (13, "drift-knot", "Greek corner", 30.0, 30.0, 0.0, Aspect),
    (14, "copper-wake", "Wave section", 10.0, 10.0, 0.0, Aspect),
    (15, "paper-burr", "Star section", 65.0, 7.0, 180.0, Ungroup),
    (16, "reef-compass", "Diamond tile", 20.0, 20.0, 0.0, Free),
    (17, "firth-hook", "Wave corner 3", 20.0, 10.0, 0.0, Free),
    (18, "silt-chain", "Greek border", 114.5, 17.5, 0.0, HeightUngroup),
    (19, "nacre-clasp", "Cross section", 20.0, 15.0, 90.0, Free),
    (20, "ledge-arcade", "Classic frame", 185.0, 272.0, 0.0, Free),
    (21, "scree-cascade", "Zigzag tile", 20.0, 20.0, 0.0, Free),
    (22, "folio-wick", "Graphic tile", 15.0, 30.0, 0.0, Free),
    (23, "shale-hourglass", "Art deco tile", 20.0, 20.0, 0.0, Free),
    (24, "rush-weave", "Checker section", 10.0, 10.0, 0.0, Free),
    (25, "cove-transit", "Wave section 2", 20.0, 10.0, 0.0, Free),
    (26, "polder-ladder", "Multi line frame", 186.0, 273.0, 0.0, Free),
    (27, "flint-suture", "Braid corner", 20.0, 20.0, 0.0, Free),
    (28, "quill-comma", "Wave corner 2", 10.0, 20.0, 0.0, Free),
    (29, "pebble-sill", "Button ornament", 10.0, 10.0, 0.0, Free),
    (30, "reed-shuttle", "Jewel frame", 186.0, 273.0, 0.0, Free),
    (31, "rill-meander", "Greek section", 15.0, 17.5, 0.0, AspectUngroup),
    (32, "marsh-pod", "Braid end-cap", 20.0, 20.0, 0.0, Free),
    (33, "ink-comb", "Art deco frame", 185.0, 272.0, 0.0, Free),
    (34, "dune-keystone", "Chiseled frame", 185.0, 272.0, 0.0, Free),
    (35, "vellum-turn", "Square frame", 185.0, 272.0, 0.0, Free),
    (36, "lichen-mosaic", "Wave tile", 20.0, 20.0, 0.0, Free),
    (37, "shoal-buoy", "Cross corner", 20.0, 20.0, 0.0, Free),
    (38, "cairn-aperture", "Single line frame", 185.0, 272.0, 0.0, Free),
    (39, "wren-tracks", "Fun frame", 185.0, 272.0, 0.0, Free),
    (40, "harbor-spool", "Weave tile", 20.0, 20.0, 0.0, Free),
    (41, "frost-panes", "Photo frame", 185.0, 272.0, 0.0, Free),
);

pub(in crate::stencil) const QUICK: &[&str] = &["embellishments.copper-wake", "embellishments.tide-spandrel"];

#[derive(Clone, Copy, PartialEq)]
enum Lock {
    Free,
    Aspect,
    Ungroup,
    AspectUngroup,
    HeightUngroup,
}

#[derive(Clone, Copy)]
struct Slot {
    size: Size,
    angle: f64,
    lock: Lock,
}

pub(super) const fn descriptor(mut glyph: MasterSpec) -> MasterSpec {
    if let Some(slot) = slot(glyph.identity.1) {
        glyph.width = slot.size.width;
        glyph.height = slot.size.height;
        glyph.points = &[];
        if glyph.identity.1 == 18 {
            glyph.outline = super::grouped(&super::strip::MEMBERS);
        }
    }
    glyph
}

fn finish(spec: &MasterSpec, _units: Units, shape: &mut Shape) {
    let at = spec.identity.1;
    let Some(slot) = slot(at) else { return };
    let Some(glyph) = at.checked_sub(1).and_then(|i| ARTWORK.get(usize::from(i))) else { return };
    if at == 18 {
        super::strip::paint(spec, shape);
    } else if super::frames::is_frame(at) {
        super::frames::build(spec, shape);
    } else {
        super::composition::fit(spec, glyph, shape);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let cells = &mut sheet.cells;
    put(cells, "ObjType", plain(12.0));
    put(cells, "GlueType", plain(0.0));
    if !super::frames::is_frame(at) && !matches!(at, 11 | 22 | 29) {
        put(cells, "LockTextEdit", plain(1.0));
    }
    if slot.angle != 0.0 {
        put(cells, "Angle", plain(slot.angle.to_radians()).with_unit("RAD"));
    }
    if matches!(slot.lock, Lock::Aspect | Lock::AspectUngroup) {
        put(cells, "LockAspect", plain(1.0));
    }
    if matches!(slot.lock, Lock::HeightUngroup) {
        put(cells, "LockHeight", plain(1.0));
        let factor = crate::stencil::drop_factor(crate::stencil::Factor::Shape);
        put(cells, "Height", length_formula(&format!("GUARD({}*{factor})", spec.height), spec.height));
    }
    if matches!(slot.lock, Lock::HeightUngroup | Lock::AspectUngroup | Lock::Ungroup) {
        put(cells, "LockGroup", plain(1.0));
    }
    let (label, prompt, fraction, y_con) = match at {
        13 => ("Corner", "Corner size", 0.5, 6.0),
        18 => ("Length", "Border length", 0.131, 1.0),
        29 => ("Depth", "Plinth depth", 0.1, 1.0),
        _ => match super::frames::control(at) {
            Some(fraction) => ("Thickness", "Frame thickness", fraction, 1.0),
            None => return,
        },
    };
    let mut r = Row { name: Some(Arc::from(label)), ix: Some(0), ..Row::default() };
    put(&mut r.cells, "X", length_formula(&format!("Width*{}", number_text(fraction)), spec.width * fraction));
    put(&mut r.cells, "Y", super::length(0.0));
    put(&mut r.cells, "XDyn", length_formula(&format!("Controls.{label}.X"), spec.width * fraction));
    put(&mut r.cells, "YDyn", length_formula(&format!("Controls.{label}.Y"), 0.0));
    put(&mut r.cells, "XCon", plain(2.0));
    put(&mut r.cells, "YCon", plain(y_con));
    put(&mut r.cells, "CanGlue", plain(1.0));
    put(&mut r.cells, "Prompt", Cell::constant(diacraft_doc::Value::from_text(prompt)).with_unit("STR"));
    let mut control = Section::new("Control", None);
    control.append_row(Arc::new(r));
    sheet.insert_section(sheet.sections.len(), Arc::new(control));
}
