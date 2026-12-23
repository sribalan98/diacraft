//! What each outline is drawn as: an instance of one of DiaCraft's own masters, or a shape with geometry of its own where no master has the outline.

use diacraft_doc::{Section, Shape, Sheet, Value};
use diacraft_mermaid::Outline;

use crate::graphpage::cells::PER_INCH;
use crate::graphpage::lettering::Letters;
use crate::stencil::{ellipse_row, flagged_section, length_formula, row, share};

/// A small circle and a smaller one, in inches.
const SMALL: P = (0.25, 0.25);
const SMALLER: P = (0.15, 0.15);

/// The size a shape of its own outline starts at, in inches.
const OWN_SIZE: P = (1.0, 0.75);

/// How far a side slants or a notch goes in, as a share of the height: that of the data and the manual operation masters.
const SLANT: f64 = 0.25;

/// How far the inner circle of two is inside the outer one, in inches.
const RING: f64 = 0.05;

/// The white space a shape leaves round its label on every side, in inches.
const SPACE: f64 = 0.1;

/// The least share of its box that a text block is taken to have.
const LEAST_SHARE: f64 = 0.1;

/// What an outline is drawn as.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Figure {
    /// An instance of the master with this id, at the size given or at its own.
    Master(&'static str, Option<P>),
    /// A shape with no master.
    Own,
}

/// How an outline narrows what its text block holds: a label stands in the middle of it, and is to stay inside the line.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Narrows {
    /// It does not.
    Not,
    /// Both sides slant by [`SLANT`] of the height.
    Slants,
    /// One side has a notch that deep.
    Notched,
    /// The sides meet in points: the width of the label, so many times, and its height, as shares of the box, are 1 together at the line.
    Points(f64),
    Round,
}

/// What a shape is before its label is measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Base {
    pub(super) size: P,
    /// The shares of the width and the height that its text block has.
    pub(super) block: P,
    /// The size of its letters, in points.
    pub(super) letters: f64,
    /// Whether a layout places it and a route goes round it, as its own cells have it.
    pub(super) is_placeable: bool,
}

type P = (f64, f64);

/// A corner of an own outline: its place across, as a share of the width and a share of the height beside it, and its place up.
type Corner = (f64, f64, f64);

impl Base {
    /// A shape of its own outline.
    pub(super) const OWN: Base = Base { size: OWN_SIZE, block: (1.0, 1.0), letters: Letters::USUAL.size, is_placeable: true };

    /// An instance of the master whose shape is `master`.
    pub(super) fn of(master: &Shape) -> Base {
        let sheet = &master.sheet;
        let size = (number(sheet, "Width").unwrap_or(OWN_SIZE.0), number(sheet, "Height").unwrap_or(OWN_SIZE.1));
        let share = |block: &str, whole: f64| number(sheet, block).map_or(1.0, |block| (block / whole).clamp(LEAST_SHARE, 1.0));
        let characters = sheet.sections.iter().find(|section| section.name.as_str() == "Character");
        let letters = characters.and_then(|section| section.rows.first()?.cells.get("Size")?.value.as_ref()?.number());
        Base {
            size,
            block: (share("TxtWidth", size.0), share("TxtHeight", size.1)),
            letters: letters.map_or(Letters::USUAL.size, |size| size * PER_INCH),
            is_placeable: number(sheet, "ObjType").is_some(),
        }
    }

    /// The size of the shape round a label of `label`: no smaller than it starts, and as large as the label with the white space round it needs. An outline whose line comes in
    /// grows further, by the least that keeps the label inside the line, and never past what would hold any label of that size.
    pub(super) fn round(&self, outline: Outline, label: P) -> P {
        if label.0 <= 0.0 {
            return self.size;
        }
        let spaced = (label.0 + 2.0 * SPACE, label.1 + 2.0 * SPACE);
        let even = |(width, height): P| if is_round(outline) { (width.max(height), width.max(height)) } else { (width, height) };
        let (width, height) = even((self.size.0.max(spaced.0 / self.block.0), self.size.1.max(spaced.1 / self.block.1)));
        let (reach, most) = match narrows(outline) {
            Narrows::Not => return (width, height),
            Narrows::Slants => return (width.max(label.0 + SLANT * (height + label.1)), height),
            Narrows::Notched => return (width.max(label.0 + 2.0 * SLANT * height), height),
            Narrows::Points(times) => (times * label.0 / width + label.1 / height, times + 1.0),
            Narrows::Round => ((label.0 / width).hypot(label.1 / height), std::f64::consts::SQRT_2),
        };
        let grown = (width * reach.max(1.0), height * reach.max(1.0));
        let most = even((width.max(spaced.0 * most), height.max(spaced.1 * most)));
        if grown.0 <= most.0 && grown.1 <= most.1 { grown } else { most }
    }
}

pub(super) fn figure(outline: Outline) -> Figure {
    let master = match outline {
        Outline::SmallCircle => return Figure::Master("circle", Some(SMALL)),
        Outline::FilledCircle => return Figure::Master("circle", Some(SMALLER)),
        Outline::Asymmetric | Outline::LeanLeft | Outline::Trapezoid | Outline::DoubleCircle | Outline::FlippedTriangle | Outline::Text => {
            return Figure::Own;
        }
        Outline::Process => "process",
        Outline::Rounded => "rounded_rectangle",
        Outline::Terminator => "terminator",
        Outline::Subroutine => "predefined_process",
        Outline::Cylinder => "database",
        Outline::Circle => "circle",
        Outline::Decision => "decision",
        Outline::Hexagon => "preparation",
        Outline::LeanRight => "data",
        Outline::ManualOperation => "manual_operation",
        Outline::Document => "document",
        Outline::Documents => "multiple_documents",
        Outline::Delay => "delay",
        Outline::Display => "display",
        Outline::InternalStorage => "internal_storage",
        Outline::ManualInput => "manual_input",
        Outline::CrossedCircle => "summing_junction",
        Outline::Triangle => "triangle",
    };
    Figure::Master(master, None)
}

fn corners(outline: Outline) -> &'static [Corner] {
    match outline {
        Outline::Asymmetric => &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 0.0, 1.0), (0.0, 0.0, 1.0), (0.0, SLANT, 0.5), (0.0, 0.0, 0.0)],
        Outline::LeanLeft => &[(0.0, SLANT, 0.0), (1.0, 0.0, 0.0), (1.0, -SLANT, 1.0), (0.0, 0.0, 1.0), (0.0, SLANT, 0.0)],
        Outline::Trapezoid => &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, -SLANT, 1.0), (0.0, SLANT, 1.0), (0.0, 0.0, 0.0)],
        Outline::FlippedTriangle => &[(0.0, 0.0, 1.0), (1.0, 0.0, 1.0), (0.5, 0.0, 0.0), (0.0, 0.0, 1.0)],
        _ => &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 0.0, 1.0), (0.0, 0.0, 1.0), (0.0, 0.0, 0.0)],
    }
}

/// The `Geometry` sections of a shape of its own outline.
pub(super) fn geometry(outline: Outline, (width, height): P) -> Vec<Section> {
    let mut outer = flagged_section(0, true);
    if outline == Outline::DoubleCircle {
        outer.rows.push(ellipse_row(1, width, height));
        return vec![outer, ring((width, height))];
    }
    for (ix, (across, slant, up)) in (1_u32..).zip(corners(outline)) {
        let x = if *slant == 0.0 {
            share("Width", *across, width)
        } else {
            let by = format!("Height*{}", slant.abs());
            let formula = if *across == 0.0 { by } else { format!("Width{}{by}", if *slant < 0.0 { "-" } else { "+" }) };
            length_formula(&formula, across * width + slant * height)
        };
        outer.rows.push(row(ix, Some(if ix == 1 { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", share("Height", *up, height))]));
    }
    vec![outer]
}

/// The inner one of two circles in a box of this size. It has no fill of its own.
fn ring((width, height): P) -> Section {
    let mut section = flagged_section(1, false);
    let inset = crate::stencil::number_text(RING);
    let middle = (share("Width", 0.5, width), share("Height", 0.5, height));
    let cells = vec![
        ("X", middle.0.clone()),
        ("Y", middle.1.clone()),
        ("A", length_formula(&format!("Width-{inset}"), width - RING)),
        ("B", middle.1),
        ("C", middle.0),
        ("D", length_formula(&format!("Height-{inset}"), height - RING)),
    ];
    section.rows.push(row(1, Some("Ellipse"), cells));
    section
}

fn narrows(outline: Outline) -> Narrows {
    match outline {
        Outline::Decision => Narrows::Points(1.0),
        Outline::Triangle | Outline::FlippedTriangle => Narrows::Points(2.0),
        Outline::Circle | Outline::SmallCircle | Outline::DoubleCircle | Outline::CrossedCircle => Narrows::Round,
        Outline::LeanLeft | Outline::Trapezoid => Narrows::Slants,
        Outline::Asymmetric => Narrows::Notched,
        _ => Narrows::Not,
    }
}

/// Whether both sides of the outline's box are the same.
fn is_round(outline: Outline) -> bool {
    matches!(outline, Outline::Circle | Outline::SmallCircle | Outline::FilledCircle | Outline::DoubleCircle | Outline::CrossedCircle)
}

/// The number above 0 that the cell `name` of `sheet` comes to.
fn number(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cell(name)?.value.as_ref().and_then(Value::number).filter(|number| number.is_finite() && *number > 0.0)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/figures/tests.rs"]
mod tests;
