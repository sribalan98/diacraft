//! The frame cells, connector cells, members and finishing passes of a master's shape.

use diacraft_doc::{Shape, ShapeList, ShapeType, Sheet};

#[cfg(feature = "stencil-tables")]
use super::families::drawn::embellishments;
use super::model::{line_ends, meta};
use super::store::link_frame;
#[cfg(feature = "stencil-tables")]
use super::store::own_frames;
#[cfg(feature = "stencil-tables")]
use super::uml_class;
use super::{MasterSpec, Outline, Units, cap_shape, catalogue, group_master, length, length_formula, number_text, plain, put, scale};

/// The cells of a master's frame: its position, size, local pin, flat flags, text block and connector ends.
pub(super) fn frame_cells(spec: &MasterSpec, units: Units, sheet: &mut Sheet) {
    let (w, h) = spec.size_in(units);
    let cells = &mut sheet.cells;
    // The master's shape sits with its box at the origin of the master (our choice).
    put(cells, "PinX", length_formula("Width*0.5", w * 0.5));
    put(cells, "PinY", length_formula("Height*0.5", h * 0.5));
    // A scaled master's size in drawing units is its size on paper times the denominator of its scale (`scale.rs`): written with all its digits.
    let rescaled = scale::rescales(spec, units);
    let size_cell = |n: f64| if rescaled { meta::exact_length(n) } else { length(n) };
    put(cells, "Width", size_cell(w));
    put(cells, "Height", size_cell(h));
    // The formulas written on creation.
    put(cells, "LocPinX", length_formula("Width*0.5", w * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", h * 0.5));
    // A line end is drawn pointing right with its pin on its tip.
    line_ends::pin_at_tip(spec, cells, w, h);
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    // The text block is the shape, or the part of it the master names.
    let text = spec.text_box();
    let (centre_x, centre_y) = (text.x + text.w / 2.0, text.y + text.h / 2.0);
    put(cells, "TxtPinX", length_formula(&format!("Width*{}", number_text(centre_x)), centre_x * w));
    put(cells, "TxtPinY", length_formula(&format!("Height*{}", number_text(centre_y)), centre_y * h));
    put(cells, "TxtLocPinX", length_formula("TxtWidth*0.5", text.w * w * 0.5));
    put(cells, "TxtLocPinY", length_formula("TxtHeight*0.5", text.h * h * 0.5));
    put(cells, "TxtWidth", length_formula(&format!("Width*{}", number_text(text.w)), text.w * w));
    put(cells, "TxtHeight", length_formula(&format!("Height*{}", number_text(text.h)), text.h * h));
    put(cells, "TxtAngle", plain(0.0));
    if spec.look().is_some() {
        for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", w), ("EndY", 0.0)] {
            put(cells, name, length(value));
        }
    }
}

/// The cells of a connector master's look: its line ends, pattern, route and splitting.
pub(super) fn connector_cells(spec: &MasterSpec, sheet: &mut Sheet) {
    let cells = &mut sheet.cells;
    if let Some(look) = spec.look() {
        // The line ends, the pattern and the route are the master's: an instance inherits them.
        for (name, cell) in look.cells() {
            put(cells, name, cell);
        }
        if spec.is_fixed_1d() {
            // Route style 16 (centre to centre) keeps its geometry: a glued end that moves is followed, and no route is laid over the figure.
            put(cells, "ShapeRouteStyle", plain(16.0));
        }
    }
    // **Splitting** (the reference's masters hold 1): a two-dimensional master may cut a connector it
    // lands on (`ShapeSplit`), and a connector master may be cut (`ShapeSplittable`), so that a drawing saved from DiaCraft splits wherever it is opened; a figure drawn along a line (`Fixed1D`)
    // holds neither (`draw/connect/connector_split.rs`).
    if !spec.is_connector() {
        put(cells, "ShapeSplit", plain(1.0));
    } else if !spec.is_fixed_1d() {
        put(cells, "ShapeSplittable", plain(1.0));
    }
}

/// The shape type and members of a master: a group's members or none.
pub(super) fn members_of(spec: &MasterSpec) -> (ShapeType, ShapeList) {
    match &spec.outline {
        Outline::Group { members, .. } => (ShapeType::Group, ShapeList::from_vec(group_master::build_members(spec, members))),
        _ => (ShapeType::Shape, ShapeList::default()),
    }
}

/// The finishing passes of a master's shape: embellishments, catalogue rows, the family finisher, own frames, unit tags and theme answers.
pub(super) fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let (w, h) = spec.size_in(units);
    let rescaled = scale::rescales(spec, units);
    // The inks, weights and ends of an Embellishments master, on the shape and each member: no table of outlines says them.
    #[cfg(feature = "stencil-tables")]
    embellishments::paint(spec, shape);
    // The rows and the exact size a master of the catalogue holds besides its figure and its dress (`meta`).
    let dressed = meta::catalog_of(spec).is_some_and(|catalog| meta::dress_master(catalog, units, (w, h), shape));
    // A size the scale changed is no whole number of the nine decimals the builder rounds to either: what a formula gives is worked out again.
    let resized = dressed || rescaled;
    // What the family changes of its masters, last, and held to the caps of a master (`family::Family::finish`).
    if let Some(finish) = catalogue::current().finisher_of(spec) {
        finish(spec, units, shape);
        cap_shape(shape);
    }
    // The one-dimensional masters whose size follows a rule of their own take their frame and figure from it (`own_frames.rs`).
    #[cfg(feature = "stencil-tables")]
    own_frames::apply(spec, units, shape);
    // A one-dimensional master whose size cells hold the run of its ends or a thickness of their own.
    let framed = link_frame::apply(spec, shape);
    // A text a cell of the master holds says `STR` (the unit of a string): the master's cells are the ones an instance inherits, and a program that reads the `U`
    // takes a text with none for a number it cannot read. The tables say it where they make a cell, and this is what no table forgot.
    shape.fit_string_units();
    if resized || framed {
        meta::forget_values(shape);
    }
    // After the values to work out again are forgotten: what a theme answers has none to work out in a build.
    #[cfg(feature = "stencil-tables")]
    uml_class::ask_the_theme(spec.id, shape);
}
